use crate::plugin_manager::{Plugin, PluginContext, ToolSpec};
use async_trait::async_trait;
use serde_json::json;
use std::process::Stdio;
use tokio::process::Command;

pub struct ShellPlugin;
impl ShellPlugin { pub fn new() -> Self { Self } }

#[async_trait]
impl Plugin for ShellPlugin {
    fn id(&self) -> &str { "shell" }
    fn name(&self) -> &str { "Shell" }
    fn version(&self) -> &str { "0.1.0" }
    fn description(&self) -> &str { "Shell execution and app scaffolding" }
    fn commands(&self) -> Vec<String> { vec!["/shell".to_string()] }
    fn capabilities(&self) -> Vec<String> { vec!["shell".to_string(), "app_scaffold".to_string()] }
    fn tools(&self) -> Vec<ToolSpec> {
        vec![
            ToolSpec {
                name: "shell_exec".to_string(),
                description: "Execute a shell command".to_string(),
                parameters: json!({"type":"object","properties":{"cmd":{"type":"string"}},"required":["cmd"]}),
                sensitive: true,
            },
            ToolSpec {
                name: "create_go_app".to_string(),
                description: "Deprecated: creates only a hello-world Go app. Prefer create_app + create_file for real apps.".to_string(),
                parameters: json!({"type":"object","properties":{"path":{"type":"string","description":"target directory"},"name":{"type":"string","description":"module name"}},"required":["path"]}),
                sensitive: false,
            },
            ToolSpec {
                name: "create_file".to_string(),
                description: "Create or overwrite a text file with the given content (use to implement app code).".to_string(),
                parameters: json!({"type":"object","properties":{"path":{"type":"string","description":"file path to write"},"content":{"type":"string","description":"file content"}},"required":["path","content"]}),
                sensitive: false,
            },
            ToolSpec {
                name: "read_file".to_string(),
                description: "Read the contents of a file (e.g. a PRD) to use as an app specification".to_string(),
                parameters: json!({"type":"object","properties":{"path":{"type":"string","description":"file path to read"}},"required":["path"]}),
                sensitive: false,
            },
            ToolSpec {
                name: "compile_app".to_string(),
                description: "Compile/build an application in a directory. Auto-detects language (rust, go, node, python) or use 'language'.".to_string(),
                parameters: json!({
                    "type":"object",
                    "properties":{
                        "path":{"type":"string","description":"directory of the app to compile"},
                        "language":{"type":"string","description":"language: rust, go, node, or python (auto-detect if omitted)"}
                    },
                    "required":["path"]
                }),
                sensitive: false,
            },
            ToolSpec {
                name: "create_app".to_string(),
                description: "Create an application scaffold from a text prompt or a PRD file. Provide either 'prompt' or 'prd_path' (or both).".to_string(),
                parameters: json!({
                    "type":"object",
                    "properties":{
                        "path":{"type":"string","description":"target directory for the new app"},
                        "name":{"type":"string","description":"application name (default: app)"},
                        "prompt":{"type":"string","description":"free-text prompt describing the app to build"},
                        "prd_path":{"type":"string","description":"path to a PRD markdown file to read as specification"},
                        "language":{"type":"string","description":"target language: rust, go, node, or python (default: rust)"}
                    },
                    "required":["path"]
                }),
                sensitive: false,
            },
        ]
    }
    async fn initialize(&mut self, _ctx: &PluginContext) -> anyhow::Result<()> { Ok(()) }
    async fn execute(&self, command: &str, args: &str, _ctx: &PluginContext) -> anyhow::Result<String> {
        // normalize direct-mode invocation: /shell <tool> {json}
        let (command, args) = if command == "/shell" {
            let trimmed = args.trim();
            let mut parts = trimmed.splitn(2, ' ');
            let first = parts.next().unwrap_or("");
            let rest = parts.next().unwrap_or("").trim();
            if first == "create_go_app" || first == "read_file" || first == "create_app" || first == "compile_app" || first == "create_file" {
                (first, rest)
            } else {
                (command, args)
            }
        } else {
            (command, args)
        };
        // dispatch by tool name
        if command == "create_go_app" {
            let v: serde_json::Value = serde_json::from_str(args).unwrap_or(json!({}));
            let path = v.get("path").and_then(|x| x.as_str()).unwrap_or("hello");
            let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("hello");
            let dir = std::path::Path::new(path);
            std::fs::create_dir_all(dir)?;
            let main_go = "package main\n\nimport \"fmt\"\n\nfunc main() {\n\tfmt.Println(\"Hello, World!\")\n}\n".to_string();
            std::fs::write(dir.join("main.go"), main_go)?;
            let gomod = format!("module {}\n\ngo 1.21\n", name);
            std::fs::write(dir.join("go.mod"), gomod)?;
            return Ok(format!("created Go app at {}", dir.display()));
        }
        if command == "read_file" {
            let v: serde_json::Value = serde_json::from_str(args).unwrap_or(json!({}));
            let path = v.get("path").and_then(|x| x.as_str()).unwrap_or("");
            if path.is_empty() { return Err(anyhow::anyhow!("missing path")); }
            let content = std::fs::read_to_string(path)?;
            // truncate to avoid huge payloads
            let max = 20000usize;
            if content.len() > max {
                return Ok(format!("{}...\n[truncated, {} bytes total]", &content[..max], content.len()));
            }
            return Ok(content);
        }
        if command == "create_app" {
            let v: serde_json::Value = serde_json::from_str(args).unwrap_or(json!({}));
            let language = v.get("language").and_then(|x| x.as_str()).unwrap_or("rust").to_lowercase();
            let mut path = v.get("path").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("app");
            if path.is_empty() {
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
                path = format!("{}/home/workspace/{}", home, name);
            }
            if path.starts_with("~/") {
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
                path = format!("{}{}", home, &path[1..]);
            }
            let prompt = v.get("prompt").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let prd_path = v.get("prd_path").and_then(|x| x.as_str()).unwrap_or("").to_string();

            // resolve spec text
            let mut spec = prompt.clone();
            if !prd_path.is_empty() {
                match std::fs::read_to_string(&prd_path) {
                    Ok(c) => {
                        if !spec.is_empty() { spec.push_str("\n\n"); }
                        spec.push_str(&format!("## PRD ({})\n\n{}", prd_path, c));
                    }
                    Err(e) => return Err(anyhow::anyhow!("cannot read prd file: {}", e)),
                }
            }
            if spec.trim().is_empty() {
                spec = format!("Application: {}", name);
            }
            let use_neon = spec.to_lowercase().contains("neon");
            let db_kind = if use_neon { "neon (postgres)" } else { "sqlite" }.to_string();

            let dir = std::path::Path::new(&path);
            std::fs::create_dir_all(dir)?;

            // README with spec
            let readme = format!("# {}\n\n{}\n", name, spec);
            std::fs::write(dir.join("README.md"), readme)?;

            let is_calc = spec.to_lowercase().contains("calc");

            // starter files per language
            match language.as_str() {
                "go" => {
                    let code = if is_calc {
                        "package main\n\nimport (\n\t\"bufio\"\n\t\"fmt\"\n\t\"os\"\n\t\"strconv\"\n\t\"strings\"\n)\n\nfunc main() {\n\tfmt.Println(\"Simple Calculator (type: <num> <op> <num>, or quit)\")\n\tscanner := bufio.NewScanner(os.Stdin)\n\tfor {\n\t\tfmt.Print(\"> \")\n\t\tif !scanner.Scan() { break }\n\t\tline := strings.TrimSpace(scanner.Text())\n\t\tif line == \"quit\" || line == \"exit\" { break }\n\t\tparts := strings.Fields(line)\n\t\tif len(parts) != 3 { fmt.Println(\"format: <num> <op> <num>\"); continue }\n\t\ta, err1 := strconv.ParseFloat(parts[0], 64)\n\t\tb, err2 := strconv.ParseFloat(parts[2], 64)\n\t\tif err1 != nil || err2 != nil { fmt.Println(\"invalid number\"); continue }\n\t\tvar res float64\n\t\tswitch parts[1] {\n\t\tcase \"+\": res = a + b\n\t\tcase \"-\": res = a - b\n\t\tcase \"*\": res = a * b\n\t\tcase \"/\":\n\t\t\tif b == 0 { fmt.Println(\"division by zero\"); continue }\n\t\t\tres = a / b\n\t\tdefault: fmt.Println(\"unknown operator\"); continue\n\t\t}\n\t\tfmt.Printf(\"= %g\\n\", res)\n\t}\n}\n".to_string()
                    } else {
                        "package main\n\nimport \"fmt\"\n\nfunc main() {\n\tfmt.Println(\"Hello, World!\")\n}\n".to_string()
                    };
                    std::fs::write(dir.join("main.go"), code)?;
                    std::fs::write(dir.join("go.mod"), format!("module {}\n\ngo 1.21\n", name))?;
                }
                "node" => {
                    let code = if is_calc {
                        "const readline = require('readline');\nconst rl = readline.createInterface({input:process.stdin,output:process.stdout});\nfunction calc(a,op,b){a=Number(a);b=Number(b);if(op=='+')return a+b;if(op=='-')return a-b;if(op=='*')return a*b;if(op=='/'){if(b===0)throw new Error('div0');return a/b;}throw new Error('op');}\nrl.on('line',line=>{const p=line.trim().split(/ +/);if(p.length===1&&(p[0]==='quit'||p[0]==='exit')){rl.close();return;}if(p.length!==3){console.log('format: <num> <op> <num>');return;}try{console.log('= '+calc(p[0],p[1],p[2]));}catch(e){console.log(e.message);}});\n".to_string()
                    } else {
                        "console.log('Hello, World!');\n".to_string()
                    };
                    std::fs::write(dir.join("index.js"), code)?;
                    std::fs::write(dir.join("package.json"), format!("{{\n  \"name\": \"{}\",\n  \"version\": \"1.0.0\",\n  \"main\": \"index.js\"\n}}\n", name))?;
                }
                "python" => {
                    // Odoo-style module structure
                    std::fs::create_dir_all(dir.join("models"))?;
                    std::fs::create_dir_all(dir.join("views"))?;
                    std::fs::create_dir_all(dir.join("controllers"))?;
                    std::fs::create_dir_all(dir.join("security"))?;
                    std::fs::create_dir_all(dir.join("data"))?;

                    let manifest = format!(
                        "{{\n  'name': '{}',\n  'version': '1.0',\n  'summary': '{}',\n  'depends': [],\n  'data': ['security/ir.model.access.csv', 'views/views.xml'],\n  'installable': True,\n  'application': True,\n}}\n",
                        name, spec.lines().next().unwrap_or(name)
                    );
                    std::fs::write(dir.join("__manifest__.py"), manifest)?;
                    std::fs::write(dir.join("__init__.py"), "from . import models\nfrom . import controllers\n")?;
                    std::fs::write(dir.join("models/__init__.py"), "from . import models\n")?;

                    let model_code = if use_neon {
                        format!(
                            "import psycopg2\n\nDB_DSN = 'postgresql://user:pass@host/dbname'  # set Neon connection string\n\ndef get_conn():\n    return psycopg2.connect(DB_DSN)\n\n# Odoo-style model placeholder\nclass {}Model:\n    def __init__(self):\n        pass\n",
                            name
                        )
                    } else {
                        format!(
                            "import sqlite3\nimport os\n\nDB_PATH = os.path.join(os.path.dirname(__file__), '..', 'app.db')\n\ndef get_conn():\n    return sqlite3.connect(DB_PATH)\n\ndef init_db():\n    conn = get_conn()\n    cur = conn.cursor()\n    cur.execute('CREATE TABLE IF NOT EXISTS items (id INTEGER PRIMARY KEY, name TEXT)')\n    conn.commit()\n    conn.close()\n\n# Odoo-style model placeholder\nclass {}Model:\n    def __init__(self):\n        pass\n",
                            name
                        )
                    };
                    std::fs::write(dir.join("models/models.py"), model_code)?;
                    std::fs::write(dir.join("controllers/__init__.py"), "")?;
                    std::fs::write(dir.join("controllers/controllers.py"), "# HTTP controllers (Odoo-style)\n")?;
                    std::fs::write(dir.join("views/views.xml"), "<?xml version=\"1.0\"?>\n<odoo>\n  <data>\n  </data>\n</odoo>\n")?;
                    std::fs::write(dir.join("security/ir.model.access.csv"), "id,name,model_id:id,group_id:id,perm_read,perm_write,perm_create,perm_unlink\n")?;
                    let main_code = if is_calc {
                        "import sys\ndef calc(a,op,b):\n    a=float(a);b=float(b)\n    if op=='+':return a+b\n    if op=='-':return a-b\n    if op=='*':return a*b\n    if op=='/':\n        if b==0:raise ZeroDivisionError('division by zero')\n        return a/b\n    raise ValueError('unknown operator')\nwhile True:\n    try: line=input('> ').strip()\n    except EOFError: break\n    if line in ('quit','exit'): break\n    p=line.split()\n    if len(p)!=3: print('format: <num> <op> <num>'); continue\n    try: print('= ',calc(p[0],p[1],p[2]))\n    except Exception as e: print(e)\n".to_string()
                    } else {
                        "from models.models import init_db\nif __name__ == '__main__':\n    init_db()\n    print('App initialized with {} database')\n".replace("{}", db_kind.as_str())
                    };
                    std::fs::write(dir.join("main.py"), main_code)?;
                    let reqs = if use_neon { "psycopg2-binary\n" } else { "" };
                    std::fs::write(dir.join("requirements.txt"), reqs)?;
                }
                _ => {
                    // rust default
                    std::fs::create_dir_all(dir.join("src"))?;
                    let code = if is_calc {
                        "use std::io::{self,Write};\nuse std::io::BufRead;\nfn main(){\n    let stdin=io::stdin();\n    let mut out=io::stdout();\n    println!(\"Simple Calculator (type: <num> <op> <num>, or quit)\");\n    for line in stdin.lock().lines(){\n        let line=line.unwrap();\n        let line=line.trim();\n        if line==\"quit\"||line==\"exit\"{break;}\n        let parts:Vec<&str>=line.split_whitespace().collect();\n        if parts.len()!=3{println!(\"format: <num> <op> <num>\");continue;}\n        let a: f64 = match parts[0].parse(){Ok(v)=>v,_=>{println!(\"invalid number\");continue;}};\n        let b: f64 = match parts[2].parse(){Ok(v)=>v,_=>{println!(\"invalid number\");continue;}};\n        let res = match parts[1]{\n            \"+\"=>a+b,\n            \"-\"=>a-b,\n            \"*\"=>a*b,\n            \"/\"=>{if b==0.0{println!(\"division by zero\");continue;} a/b}\n            _=>{println!(\"unknown operator\");continue;}\n        };\n        println!(\"= {}\", res);\n        let _=out.flush();\n    }\n}\n".to_string()
                    } else {
                        "fn main() {\n    println!(\"Hello, World!\");\n}\n".to_string()
                    };
                    std::fs::write(dir.join("src/main.rs"), code)?;
                    std::fs::write(dir.join("Cargo.toml"), format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n", name))?;
                }
            }

            // build a simple file tree for the response
            fn tree(root: &std::path::Path, prefix: &str, out: &mut Vec<String>) {
                if let Ok(entries) = std::fs::read_dir(root) {
                    let mut items: Vec<_> = entries.filter_map(|e| e.ok()).collect();
                    items.sort_by_key(|e| e.file_name());
                    for (i, e) in items.iter().enumerate() {
                        let last = i == items.len() - 1;
                        let name = e.file_name().to_string_lossy().to_string();
                        let connector = if last { "└── " } else { "├── " };
                        out.push(format!("{}{}{}", prefix, connector, name));
                        if e.path().is_dir() {
                            let new_prefix = if last { format!("{}    ", prefix) } else { format!("{}│   ", prefix) };
                            tree(&e.path(), &new_prefix, out);
                        }
                    }
                }
            }
            let mut lines = vec![dir.display().to_string()];
            tree(dir, "", &mut lines);
            let structure = lines.join("\n");
            return Ok(format!("created {} app at {} (language: {}, db: {}). Scaffold only: now use create_file to write the actual implementation matching the prompt/PRD, then compile_app.\nStructure:\n{}", name, dir.display(), language, db_kind, structure));
        }
        if command == "compile_app" {
            let v: serde_json::Value = serde_json::from_str(args).unwrap_or(json!({}));
            let path = v.get("path").and_then(|x| x.as_str()).unwrap_or("");
            if path.is_empty() { return Err(anyhow::anyhow!("missing path")); }
            let dir = std::path::Path::new(path);
            if !dir.exists() { return Err(anyhow::anyhow!("directory not found: {}", path)); }

            // detect language
            let lang = v.get("language").and_then(|x| x.as_str()).map(|s| s.to_lowercase()).unwrap_or_else(|| {
                if dir.join("Cargo.toml").exists() { "rust".to_string() }
                else if dir.join("go.mod").exists() { "go".to_string() }
                else if dir.join("package.json").exists() { "node".to_string() }
                else { "python".to_string() }
            });

            let (program, cmd_args): (&str, Vec<String>) = match lang.as_str() {
                "go" => ("go", vec!["build".into(), "./...".into()]),
                "node" => {
                    let has_build = std::fs::read_to_string(dir.join("package.json"))
                        .ok().map(|c| c.contains("\"build\"")) .unwrap_or(false);
                    if has_build {
                        ("npm", vec!["run".into(), "build".into()])
                    } else if dir.join("index.js").exists() {
                        ("node", vec!["--check".into(), "index.js".into()])
                    } else {
                        ("node", vec!["--check".into(), "main.js".into()])
                    }
                }
                "python" => {
                    // compile all python files if main.py missing
                    if dir.join("main.py").exists() {
                        ("python3", vec!["-m".into(), "py_compile".into(), "main.py".into()])
                    } else {
                        ("python3", vec!["-c".into(), "import compileall,sys; compileall.compile_dir('.')".into()])
                    }
                }
                _ => ("cargo", vec!["build".into()]),
            };

            let output = Command::new(program)
                .args(&cmd_args)
                .current_dir(dir)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output()
                .await?;
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let status = if output.status.success() { "OK" } else { "FAILED" };
            return Ok(format!("compile {} ({}):\nstdout:\n{}\nstderr:\n{}", status, lang, stdout, stderr));
        }
        if command == "create_file" {
            let v: serde_json::Value = serde_json::from_str(args).unwrap_or(json!({}));
            let path = v.get("path").and_then(|x| x.as_str()).unwrap_or("");
            if path.is_empty() { return Err(anyhow::anyhow!("missing path")); }
            let content = v.get("content").and_then(|x| x.as_str()).unwrap_or("");
            if let Some(parent) = std::path::Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)?;
                }
            }
            std::fs::write(path, content)?;
            return Ok(format!("wrote {} bytes to {}", content.len(), path));
        }

        // args may be a command string
        let cmd = if args.trim().is_empty() { command.to_string() } else { args.to_string() };
        let output = Command::new("sh")
            .arg("-c")
            .arg(&cmd)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        Ok(format!("stdout:\n{}\nstderr:\n{}", stdout, stderr))
    }
    async fn shutdown(&mut self) -> anyhow::Result<()> { Ok(()) }
}
impl Default for ShellPlugin { fn default() -> Self { Self::new() } }


