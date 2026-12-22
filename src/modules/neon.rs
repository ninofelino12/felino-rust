use crate::plugin_manager::{Plugin, PluginContext, ToolSpec};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::env;

pub struct NeonPlugin { enabled: bool }

impl NeonPlugin { pub fn new() -> Self { Self { enabled: false } } }

pub fn neon_connection_string() -> Option<String> {
    for var in ["FELINO_NEON_DATABASE_URL", "NEON_DATABASE_URL", "DATABASE_URL"] {
        if let Ok(v) = env::var(var) {
            let v = v.trim().to_string();
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    None
}

fn host_from_conn(conn: &str) -> Option<String> {
    let after_at = conn.split('@').nth(1)?;
    let host_part = after_at.split('/').next()?;
    let host = host_part.split(':').next()?;
    Some(host.to_string())
}

async fn request(conn: &str, body: Value) -> anyhow::Result<Value> {
    let host = host_from_conn(conn).ok_or_else(|| anyhow::anyhow!("invalid Neon connection string"))?;
    let mut parts = host.splitn(2, '.');
    let _first = parts.next();
    let rest = parts.next().unwrap_or("");
    let api_host = if rest.is_empty() {
        format!("api.{}", host)
    } else {
        format!("api.{}", rest)
    };
    let url = format!("https://{}/sql", api_host);

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .header("Content-Type", "application/json")
        .header("Neon-Connection-String", conn)
        .json(&body)
        .send()
        .await?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({"raw": text}));

    if !status.is_success() {
        if let Some(m) = v.get("message").and_then(|x| x.as_str()) {
            return Err(anyhow::anyhow!("Neon error: {}", m));
        }
        return Err(anyhow::anyhow!("Neon HTTP {}: {}", status, text));
    }
    // Some responses include an error message even with 200
    if let Some(m) = v.get("message").and_then(|x| x.as_str()) {
        if v.get("code").is_some() && !m.is_empty() {
            return Err(anyhow::anyhow!("Neon error: {}", m));
        }
    }
    Ok(v)
}

fn value_to_string(v: &Value) -> String {
    match v {
        Value::Null => "NULL".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.replace("\r\n", " ").replace('\n', " ").replace('\t', " "),
        _ => v.to_string(),
    }
}

fn format_result(v: &Value) -> String {
    let command = v.get("command").and_then(|x| x.as_str()).unwrap_or("");
    let row_count = v.get("rowCount").and_then(|x| x.as_i64()).unwrap_or(0);

    if let Some(rows) = v.get("rows").and_then(|x| x.as_array()) {
        if rows.is_empty() {
            return format!("{}: {} row(s) affected", command, row_count);
        }
        let headers: Vec<String> = v
            .get("fields")
            .and_then(|x| x.as_array())
            .map(|f| {
                f.iter()
                    .filter_map(|x| x.get("name").and_then(|n| n.as_str()).map(str::to_string))
                    .collect()
            })
            .unwrap_or_else(|| {
                rows[0]
                    .as_object()
                    .map(|o| o.keys().cloned().collect())
                    .unwrap_or_default()
            });

        // collect row values
        let mut row_values: Vec<Vec<String>> = Vec::new();
        for r in rows {
            let vals: Vec<String> = headers
                .iter()
                .map(|h| r.get(h).map(value_to_string).unwrap_or_default())
                .collect();
            row_values.push(vals);
        }

        // compute column widths
        let mut widths: Vec<usize> = headers.iter().map(|h| h.chars().count()).collect();
        for vals in &row_values {
            for (i, val) in vals.iter().enumerate() {
                if i < widths.len() {
                    widths[i] = widths[i].max(val.chars().count());
                }
            }
        }

        let mut out = Vec::new();
        if !headers.is_empty() {
            let header_line: Vec<String> = headers
                .iter()
                .enumerate()
                .map(|(i, h)| format!("{:<width$}", h, width = widths.get(i).copied().unwrap_or(h.len())))
                .collect();
            out.push(header_line.join(" | "));
        }
        for vals in &row_values {
            let row_line: Vec<String> = vals
                .iter()
                .enumerate()
                .map(|(i, val)| format!("{:<width$}", val, width = widths.get(i).copied().unwrap_or(val.len())))
                .collect();
            out.push(row_line.join(" | "));
        }
        out.push(format!("({} row{})", rows.len(), if rows.len() == 1 { "" } else { "s" }));
        return out.join("\n");
    }

    if let Some(raw) = v.get("raw").and_then(|x| x.as_str()) {
        return raw.to_string();
    }
    v.to_string()
}

pub async fn fetch_schemas(conn: &str) -> anyhow::Result<Vec<String>> {
    let v = request(conn, json!({"query": "SELECT schema_name FROM information_schema.schemata ORDER BY schema_name"})).await?;
    let mut out = Vec::new();
    if let Some(rows) = v.get("rows").and_then(|x| x.as_array()) {
        for r in rows {
            if let Some(s) = r.get("schema_name").and_then(|x| x.as_str()) {
                out.push(s.to_string());
            }
        }
    }
    Ok(out)
}

pub async fn run_sql(conn: &str, sql: &str, schema: Option<&str>) -> anyhow::Result<String> {
    let body = if let Some(s) = schema.filter(|x| is_ident(x)) {
        // Use a transaction to SET LOCAL search_path so unqualified table names resolve in selected schema.
        json!({
            "queries": [
                {"query": format!("SET LOCAL search_path TO \"{}\", public", s)},
                {"query": sql}
            ]
        })
    } else {
        json!({"query": sql})
    };
    let v = request(conn, body).await?;
    // If batched transaction response, use the last result.
    let result_value = if let Some(results) = v.get("results").and_then(|x| x.as_array()) {
        results.last().cloned().unwrap_or(v.clone())
    } else {
        v
    };
    Ok(format_result(&result_value))
}

fn is_read_only(sql: &str) -> bool {
    let trimmed = sql.trim();
    if trimmed.is_empty() {
        return true;
    }
    // strip one trailing semicolon
    let trimmed = trimmed.trim_end_matches(';').trim();
    // reject multiple statements
    if trimmed.contains(';') {
        return false;
    }
    // strip leading comments
    let mut s = trimmed;
    loop {
        let s2 = s.trim_start();
        if s2.starts_with("--") {
            if let Some(i) = s2.find('\n') { s = &s2[i+1..]; continue; } else { s = ""; break; }
        }
        if s2.starts_with("/*") {
            if let Some(i) = s2.find("*/") { s = &s2[i+2..]; continue; } else { s = ""; break; }
        }
        s = s2;
        break;
    }
    let lower = s.to_lowercase();
    let first = lower.split_whitespace().next().unwrap_or("");
    let allowed_first = matches!(first, "select" | "with" | "explain" | "show" | "table" | "values");
    if !allowed_first {
        return false;
    }
    let forbidden = [
        "insert", "update", "delete", "drop", "alter", "create", "truncate",
        "grant", "revoke", "commit", "rollback", "set", "copy", "merge",
        "upsert", "call", "do", "execute", "refresh", "reindex", "vacuum",
    ];
    for tok in lower.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        if forbidden.contains(&tok) {
            return false;
        }
    }
    true
}

fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

enum MetaAction {
    Sql(String),
    Done(String),
}

fn parse_table_ref(arg: &str, default_schema: Option<&str>) -> (Option<String>, String) {
    let arg = arg.trim().trim_matches('"');
    if let Some((s, t)) = arg.split_once('.') {
        (Some(s.to_string()), t.trim_matches('"').to_string())
    } else {
        (default_schema.map(str::to_string), arg.to_string())
    }
}

fn list_tables_sql(pattern: Option<&str>, schema_selected: Option<&str>) -> String {
    let mut where_clauses = vec!["table_type = 'BASE TABLE'".to_string()];
    if let Some(s) = schema_selected.filter(|x| is_ident(x)) {
        where_clauses.push(format!("table_schema = '{}'", s.replace('\'', "''")));
    } else {
        where_clauses.push("table_schema NOT IN ('pg_catalog','information_schema')".to_string());
    }
    if let Some(p) = pattern {
        let mut like = p.replace('*', "%");
        if !like.contains('%') && !like.contains('_') {
            like = format!("%{}%", like);
        }
        where_clauses.push(format!("table_name LIKE '{}'", like.replace('\'', "''")));
    }
    format!(
        "SELECT table_schema, table_name FROM information_schema.tables WHERE {} ORDER BY table_schema, table_name",
        where_clauses.join(" AND ")
    )
}

fn describe_table_sql(schema: Option<&str>, table: &str) -> String {
    let mut where_clauses = vec![format!("table_name = '{}'", table.replace('\'', "''"))];
    if let Some(s) = schema.filter(|x| is_ident(x)) {
        where_clauses.push(format!("table_schema = '{}'", s.replace('\'', "''")));
    }
    format!(
        "SELECT column_name, data_type, is_nullable, column_default FROM information_schema.columns WHERE {} ORDER BY ordinal_position",
        where_clauses.join(" AND ")
    )
}

fn meta_command(input: &str, schema: Option<&str>) -> Result<MetaAction, String> {
    let mut parts = input.split_whitespace();
    let cmd = parts.next().unwrap_or("");
    let arg = parts.collect::<Vec<_>>().join(" ");
    match cmd {
        "\\?" | "\\help" => Ok(MetaAction::Done(
            "psql meta commands:\n  \\l            list databases\n  \\dn           list schemas\n  \\dt [pattern]  list tables\n  \\d [name]     describe table (or list tables)\n  \\d+ [name]    same as \\d".to_string(),
        )),
        "\\l" => Ok(MetaAction::Sql(
            "SELECT datname FROM pg_database WHERE datistemplate = false ORDER BY datname".to_string(),
        )),
        "\\dn" => Ok(MetaAction::Sql(
            "SELECT schema_name FROM information_schema.schemata ORDER BY schema_name".to_string(),
        )),
        "\\dt" => Ok(MetaAction::Sql(list_tables_sql(
            if arg.is_empty() { None } else { Some(&arg) },
            schema,
        ))),
        "\\d" | "\\d+" => {
            if arg.is_empty() {
                Ok(MetaAction::Sql(list_tables_sql(None, schema)))
            } else {
                let (sch, tbl) = parse_table_ref(&arg, schema);
                Ok(MetaAction::Sql(describe_table_sql(sch.as_deref(), &tbl)))
            }
        }
        _ => Err(format!("Unknown meta command: {}", cmd)),
    }
}

fn extract_sql(command: &str, args: &str) -> String {
    let args = args.trim();
    if command == "neon_query" {
        if let Ok(v) = serde_json::from_str::<Value>(args) {
            if let Some(s) = v.get("sql").and_then(|x| x.as_str()) {
                return s.to_string();
            }
        }
    }
    args.to_string()
}

#[async_trait]
impl Plugin for NeonPlugin {
    fn id(&self) -> &str { "neon" }
    fn name(&self) -> &str { "Neon" }
    fn version(&self) -> &str { "0.1.0" }
    fn description(&self) -> &str { "PostgreSQL on Neon" }
    fn commands(&self) -> Vec<String> { vec!["/neon".to_string()] }
    fn capabilities(&self) -> Vec<String> { vec!["db".to_string()] }
    fn tools(&self) -> Vec<ToolSpec> {
        vec![ToolSpec {
            name: "neon_query".to_string(),
            description: "Run a SQL query on Neon".to_string(),
            parameters: json!({"type":"object","properties":{"sql":{"type":"string"}},"required":["sql"]}),
            sensitive: true,
        }]
    }
    async fn initialize(&mut self, _ctx: &PluginContext) -> anyhow::Result<()> { self.enabled = true; Ok(()) }
    async fn execute(&self, command: &str, args: &str, _ctx: &PluginContext) -> anyhow::Result<String> {
        let trimmed = args.trim();
        let schema_env = env::var("FELINO_NEON_SCHEMA").ok();
        let sql = if trimmed.starts_with('\\') {
            match meta_command(trimmed, schema_env.as_deref()) {
                Ok(MetaAction::Sql(s)) => s,
                Ok(MetaAction::Done(s)) => return Ok(s),
                Err(e) => return Err(anyhow::anyhow!(e)),
            }
        } else if trimmed.eq_ignore_ascii_case("ls") {
            let schema = env::var("FELINO_NEON_SCHEMA").ok();
            match schema {
                Some(s) if is_ident(&s) => {
                    format!("SELECT table_name FROM information_schema.tables WHERE table_schema = '{}' ORDER BY table_name", s)
                }
                _ => "SELECT table_schema, table_name FROM information_schema.tables WHERE table_schema NOT IN ('pg_catalog','information_schema') ORDER BY table_schema, table_name".to_string(),
            }
        } else {
            extract_sql(command, args)
        };
        if !is_read_only(&sql) {
            return Err(anyhow::anyhow!("Neon read-only mode: only SELECT/SHOW/EXPLAIN queries are allowed"));
        }
        if sql.is_empty() {
            return Ok("neon: usage /neon <SQL> (or select a schema with /neon)".to_string());
        }
        let conn = neon_connection_string().ok_or_else(|| anyhow::anyhow!("Neon connection not configured (set DATABASE_URL or FELINO_NEON_DATABASE_URL)"))?;
        let schema = env::var("FELINO_NEON_SCHEMA").ok();
        run_sql(&conn, &sql, schema.as_deref()).await
    }
    async fn shutdown(&mut self) -> anyhow::Result<()> { Ok(()) }
}
impl Default for NeonPlugin { fn default() -> Self { Self::new() } }


