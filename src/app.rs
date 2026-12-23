use crate::config::manager::ConfigManager;
use crate::core::context::ContextManager;
use crate::core::orchestrator::Orchestrator;
use crate::core::provider::Provider;
use crate::core::provider::ProviderConfig;
use crate::core::tool_registry::ToolRegistry;
use crate::plugin_manager::registry::PluginRegistry;
use std::sync::Arc;
use crate::plugin_manager::{PluginContext, Plugin};
use crate::modules::*;
use crate::tui::chat::ChatLog;
use crate::tui::input::InputState;
use crate::tui::layout;
use crate::tui::menu;
use crate::tui::theme::Theme;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Terminal;
use std::io::stdout;

pub enum Mode { Ai, Direct(String) }

pub struct ModelPicker {
    pub models: Vec<String>,
    pub selected: usize,
}

pub struct NeonSchemaPicker {
    pub schemas: Vec<String>,
    pub selected: usize,
}

pub enum PendingResult {
    Ai(Result<String, String>),
    Models(Result<Vec<String>, String>),
    NeonSchemas(Result<Vec<String>, String>),
}

impl std::fmt::Debug for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Mode::Ai => write!(f, "AI"),
            Mode::Direct(p) => write!(f, "Direct({})", p),
        }
    }
}

pub struct App {
    pub config: ConfigManager,
    pub chat: ChatLog,
    pub input: InputState,
    pub registry: Arc<PluginRegistry>,
    pub tools: ToolRegistry,
    pub ctx: PluginContext,
    pub orchestrator: Option<std::sync::Arc<tokio::sync::Mutex<Orchestrator>>>,
    pub approval_pending: bool,
    pub approval_request: Option<crate::core::approval::ApprovalRequest>,
    pub approval_shared: std::sync::Arc<tokio::sync::Mutex<Option<crate::core::approval::ApprovalRequest>>>,
    pub approval_sender_shared: std::sync::Arc<tokio::sync::Mutex<Option<tokio::sync::oneshot::Sender<bool>>>>,
    pub mode: Mode,
    pub should_quit: bool,
    pub palette: Vec<&'static str>,
    pub model_picker: Option<ModelPicker>,
    pub neon_schema_picker: Option<NeonSchemaPicker>,
    pub neon_schema: Option<String>,
    pub api_key_prompt: Option<String>,
    pub busy: bool,
    pub spinner: usize,
    pub pending: Option<tokio::sync::mpsc::UnboundedReceiver<PendingResult>>,
    pub chat_vscroll: usize,
    pub chat_hscroll: usize,
    pub chat_auto_scroll: bool,
    pub current_tool: Option<String>,
    pub tool_status: std::sync::Arc<tokio::sync::Mutex<Option<String>>>,
}

fn highlight_code(lang: &str, line: &str) -> Line<'static> {
    let keywords: &[&str] = match lang {
        "sql" | "postgresql" | "postgres" | "psql" => &[
            "CREATE", "TABLE", "IF", "NOT", "EXISTS", "PRIMARY", "KEY", "INTEGER", "TEXT",
            "VARCHAR", "BOOLEAN", "DEFAULT", "NULL", "REFERENCES", "UNIQUE", "INDEX", "SELECT",
            "FROM", "WHERE", "ORDER", "BY", "LIMIT", "INSERT", "INTO", "VALUES", "UPDATE", "SET",
            "DELETE", "JOIN", "ON", "GROUP", "HAVING", "AND", "OR",
        ],
        "python" | "py" => &[
            "def", "class", "import", "from", "if", "else", "elif", "for", "while", "return",
            "print", "with", "as", "try", "except", "raise", "pass", "None", "True", "False",
            "and", "or", "not", "in", "is",
        ],
        "rust" | "rs" => &[
            "fn", "let", "mut", "struct", "impl", "use", "pub", "mod", "match", "if", "else",
            "for", "while", "return", "true", "false", "Some", "None", "Ok", "Err",
        ],
        "javascript" | "js" | "node" => &[
            "function", "const", "let", "var", "if", "else", "for", "while", "return", "true",
            "false", "null", "undefined", "import", "export", "class", "new",
        ],
        "go" => &[
            "func", "package", "import", "var", "const", "if", "else", "for", "return", "struct",
            "type", "range", "true", "false", "nil",
        ],
        _ => &[],
    };

    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut i = 0;
    let mut spans: Vec<Span<'static>> = Vec::new();

    while i < n {
        // line comments
        if i + 1 < n && chars[i] == '-' && chars[i + 1] == '-' {
            let rest: String = chars[i..].iter().collect();
            spans.push(Span::styled(rest, Style::default().fg(Color::DarkGray)));
            break;
        }
        if chars[i] == '#' {
            let rest: String = chars[i..].iter().collect();
            spans.push(Span::styled(rest, Style::default().fg(Color::DarkGray)));
            break;
        }
        if i + 1 < n && chars[i] == '/' && chars[i + 1] == '/' {
            let rest: String = chars[i..].iter().collect();
            spans.push(Span::styled(rest, Style::default().fg(Color::DarkGray)));
            break;
        }

        // strings
        if chars[i] == '\'' || chars[i] == '"' {
            let quote = chars[i];
            let start = i;
            i += 1;
            while i < n && chars[i] != quote {
                i += 1;
            }
            if i < n {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            spans.push(Span::styled(s, Style::default().fg(Color::Green)));
            continue;
        }

        // words / identifiers
        if chars[i].is_alphanumeric() || chars[i] == '_' {
            let start = i;
            while i < n && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let style = if keywords.iter().any(|k| k.eq_ignore_ascii_case(&word)) {
                Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)
            } else if word.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::Cyan)
            };
            spans.push(Span::styled(word, style));
            continue;
        }

        // other characters
        spans.push(Span::styled(chars[i].to_string(), Style::default().fg(Color::Gray)));
        i += 1;
    }

    if spans.is_empty() {
        spans.push(Span::raw("".to_string()));
    }
    Line::from(spans)
}

impl App {
    pub async fn new() -> anyhow::Result<Self> {
        crate::config::env::load_dotenv();
        let config = ConfigManager::new();
        let config_dir = dirs_config();
        let ctx = PluginContext { config_dir: config_dir.clone() };

        let registry = Arc::new(PluginRegistry::new());

        // register plugins
        let mut neon = NeonPlugin::new(); let _ = neon.initialize(&ctx).await;
        let mut firestore = FirestorePlugin::new(); let _ = firestore.initialize(&ctx).await;
        let mut rtdb = RtdbPlugin::new(); let _ = rtdb.initialize(&ctx).await;
        let mut shell = ShellPlugin::new(); let _ = shell.initialize(&ctx).await;
        let mut arduino = ArduinoPlugin::new(); let _ = arduino.initialize(&ctx).await;
        let mut mcp = McpPlugin::new(); let _ = mcp.initialize(&ctx).await;

        registry.register(Arc::new(neon)).await;
        registry.register(Arc::new(firestore)).await;
        registry.register(Arc::new(rtdb)).await;
        registry.register(Arc::new(shell)).await;
        registry.register(Arc::new(arduino)).await;
        registry.register(Arc::new(mcp)).await;

        // enable all by default after marking validated
        for id in ["neon","firestore","rtdb","shell","arduino","mcp"] {
            let _ = registry.mark_configured(id, true).await;
            let _ = registry.mark_validated(id, true).await;
            let _ = registry.enable(id).await;
        }

        // tools
        let tools = ToolRegistry::new();
        tools.refresh_from_plugins(&registry).await;
        let provider = Provider::new(ProviderConfig::from_env());
        let context = ContextManager::new("You are FELINO, a helpful terminal AI assistant. Use tools when needed. You can create an application from a user prompt or a PRD file using create_app (and read_file to read a PRD), implement or change files with create_file, and compile with compile_app. Prefer: create_app to scaffold, create_file to write the actual code for the requested app, then compile_app to build. Do not leave the default hello-world code when the user asks for a specific app. Database rule: if the user prompt does not mention Neon, use SQLite; if it mentions Neon, use Neon/Postgres. Table naming follows Odoo style (e.g. res_partner, sale_order), but do not create an Odoo module structure. When creating a database, display the DDL in a fenced code block. Schema rule: when asked to create a schema, do not execute it directly on a database; generate it in code/files (SQLite by default unless Neon is mentioned), and show the DDL. create_app returns the project structure; show that structure in your response. Place generated apps under ~/home/workspace unless the user gives another path. HTML style rule: when generating HTML, use a mobile-first minimal modern style; tables follow Odoo style (clean grid, header emphasis, zebra rows, compact spacing); use vanilla CSS only (no frameworks).");
        let orchestrator_tools = tools;
        let tool_status = std::sync::Arc::new(tokio::sync::Mutex::new(None));
        let approval_shared = std::sync::Arc::new(tokio::sync::Mutex::new(None));
        let approval_sender_shared = std::sync::Arc::new(tokio::sync::Mutex::new(None));
        let orchestrator = Some(std::sync::Arc::new(tokio::sync::Mutex::new(Orchestrator {
            provider,
            context,
            tools: orchestrator_tools,
            plugins: registry.clone(),
            plugin_ctx: ctx.clone(),
            approval_request: approval_shared.clone(),
            approval_sender: approval_sender_shared.clone(),
            tool_status: tool_status.clone(),
        })));
        let tools = ToolRegistry::new();
        tools.refresh_from_plugins(&registry).await;
        // load model preference from ~/.config/felino/model.txt or state.json
        let model_pref = std::fs::read_to_string(dirs_config().join("model.txt")).ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if let Some(m) = model_pref {
            // store in env for this session
            std::env::set_var("FELINO_AI_MODEL", m);
        }

        let mut chat = ChatLog::new();
        chat.push("FELINO AI TERMINAL ready. Type /help".to_string());

        let mut input = InputState::new();
        let hist_path = dirs_config().join("history.txt");
        if let Ok(content) = std::fs::read_to_string(&hist_path) {
            for l in content.lines() {
                if !l.trim().is_empty() {
                    input.add_history(l.to_string());
                }
            }
        }

        Ok(Self {
            config,
            chat,
            input,
            registry,
            tools,
            ctx,
            orchestrator,
            mode: Mode::Ai,
            should_quit: false,
            palette: menu::filter(""),
            model_picker: None,
            neon_schema_picker: None,
            neon_schema: None,
            api_key_prompt: None,
            busy: false,
            spinner: 0,
            pending: None,
            chat_vscroll: 0,
            chat_hscroll: 0,
            chat_auto_scroll: true,
            approval_pending: false,
            approval_request: None,
            current_tool: None,
            tool_status: tool_status.clone(),
            approval_shared: approval_shared.clone(),
            approval_sender_shared: approval_sender_shared.clone(),
        })
    }

    pub async fn run(&mut self) -> anyhow::Result<()> {
        enable_raw_mode()?;
        stdout().execute(EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout());
        let mut terminal = Terminal::new(backend)?;

        while !self.should_quit {
            // refresh palette
            if self.input.buffer.starts_with('/') {
                let prefix = self.input.buffer.split_whitespace().next().unwrap_or(&self.input.buffer);
                self.palette = menu::filter(prefix);
            } else {
                self.palette = Vec::new();
            }

            // poll approval request from orchestrator (without locking orchestrator mutex)
            if let Ok(guard) = self.approval_shared.try_lock() {
                let req = guard.clone();
                if req.is_some() && !self.approval_pending {
                    self.approval_pending = true;
                    self.approval_request = req;
                }
            }

            // poll background task result
            if let Some(rx) = &mut self.pending {
                if let Ok(res) = rx.try_recv() {
                    match res {
                        PendingResult::Ai(Ok(text)) => self.chat.push(format!("AI: {}", text)),
                        PendingResult::Ai(Err(e)) => self.chat.push(format!("Error: {}", e)),
                        PendingResult::Models(Ok(mut models)) => {
                            models.sort();
                            if models.is_empty() {
                                self.chat.push("No free models found".to_string());
                            } else {
                                self.model_picker = Some(ModelPicker { models, selected: 0 });
                                self.chat.push("Model picker opened. Use Up/Down, Enter to select, Esc to cancel.".to_string());
                            }
                        }
                        PendingResult::Models(Err(e)) => self.chat.push(format!("Error listing models: {}", e)),
                        PendingResult::NeonSchemas(Ok(mut schemas)) => {
                            schemas.sort();
                            if schemas.is_empty() {
                                self.chat.push("No Neon schemas found".to_string());
                            } else {
                                self.neon_schema_picker = Some(NeonSchemaPicker { schemas, selected: 0 });
                                self.chat.push("Neon schema picker opened. Use Up/Down, Enter to select, Esc to cancel.".to_string());
                            }
                        }
                        PendingResult::NeonSchemas(Err(e)) => self.chat.push(format!("Error listing Neon schemas: {}", e)),
                    }
                    self.pending = None;
                    self.busy = false;
                }
            }
            if self.busy {
                self.spinner = (self.spinner + 1) % 4;
                if let Ok(g) = self.tool_status.try_lock() {
                    self.current_tool = g.clone();
                }
            } else {
                self.current_tool = None;
            }

            if self.chat_auto_scroll {
                let size = terminal.size().unwrap_or_default();
                let (main_area, _, _) = layout::main_layout(size);
                let height = main_area.height as usize;
                let total = self.chat.lines.len();
                self.chat_vscroll = total.saturating_sub(height);
            }

            terminal.draw(|f| {
                let (main_area, input_area, status_area) = layout::main_layout(f.size());
                // chat
                // Highlight fenced code blocks (DDL/code) for readability.
                let mut in_code = false;
                let mut code_lang = String::new();
                let mut display_lines: Vec<Line<'static>> = Vec::new();
                let width = main_area.width.saturating_sub(2) as usize;
                for line in self.chat.lines.clone() {
                    let content: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
                    let trimmed = content.trim_start();
                    if trimmed.starts_with("```") {
                        if in_code {
                            in_code = false;
                            code_lang.clear();
                        } else {
                            in_code = true;
                            code_lang = trimmed.trim_start_matches('`').trim().to_lowercase();
                        }
                        let _alignment = line.alignment;
                        let fence_spans: Vec<_> = line.spans.into_iter().map(|mut s| {
                            s.style = s.style.patch(Style::default().fg(Color::DarkGray).bg(Color::Rgb(24, 24, 32)));
                            s
                        }).collect();
                        let fence_spans = if fence_spans.is_empty() {
                            vec![Span::styled("".to_string(), Style::default().fg(Color::DarkGray).bg(Color::Rgb(24, 24, 32)))]
                        } else {
                            fence_spans
                        };
                        let mut fence_line = Line::from(fence_spans);
                        fence_line.alignment = _alignment;
                        display_lines.push(fence_line);
                        continue;
                    }
                    if in_code {
                        let mut hl = highlight_code(&code_lang, &content);
                        let mut hl_spans: Vec<_> = hl.spans.into_iter().map(|mut s| {
                            s.style = s.style.patch(Style::default().bg(Color::Rgb(24, 24, 32)));
                            s
                        }).collect();
                        let mut spans = vec![Span::styled("  ".to_string(), Style::default().bg(Color::Rgb(24, 24, 32)))];
                        spans.append(&mut hl_spans);
                        let new_line = Line::from(spans);
                        display_lines.push(new_line);
                        continue;
                    }

                    // Keep table-like or wide structured lines unsplit for column style.
                    let is_table_like = content.contains("  ") && content.chars().count() > width;
                    if line.spans.len() == 1 && !is_table_like && width > 0 && content.chars().count() > width {
                        let base_style = line.spans.first().map(|s| s.style).unwrap_or_default();
                        let mut current = String::new();
                        let mut wrapped: Vec<String> = Vec::new();
                        for word in content.split_whitespace() {
                            if current.is_empty() {
                                current = word.to_string();
                            } else if current.chars().count() + 1 + word.chars().count() <= width {
                                current.push(' ');
                                current.push_str(word);
                            } else {
                                wrapped.push(current);
                                current = word.to_string();
                            }
                        }
                        if !current.is_empty() {
                            wrapped.push(current);
                        }
                        if wrapped.is_empty() {
                            wrapped.push(content.clone());
                        }
                        for w in wrapped {
                            display_lines.push(Line::from(Span::styled(w, base_style)));
                        }
                    } else {
                        display_lines.push(line);
                    }
                }
                let text = Text::from(display_lines);
                let chat_widget = Paragraph::new(text)
                    .block(Block::default().borders(Borders::ALL).title("FELINO"))
                    .scroll((self.chat_vscroll as u16, self.chat_hscroll as u16));
                f.render_widget(chat_widget, main_area);

                // palette / footer status
                {
                    let mut parts: Vec<String> = Vec::new();
                    parts.push(format!("Mode: {:?}", self.mode));
                    if let Some(s) = &self.neon_schema {
                        parts.push(format!("Neon schema: {}", s));
                    }
                    if self.busy {
                        let spinner_frames = ["|", "/", "-", "\\"];
                        let spin = spinner_frames[self.spinner % spinner_frames.len()];
                        parts.push(format!("[{}] AI working...", spin));
                        if let Some(t) = &self.current_tool {
                            parts.push(format!("tool: {}", t));
                        }
                    } else if !self.palette.is_empty() {
                        parts.push(self.palette.join("  "));
                    }
                    let footer = Paragraph::new(parts.join("  |  ")).style(Theme::info());
                    f.render_widget(footer, status_area);
                }

                // approval dialog overlay
                if self.approval_pending {
                    let area = f.size();
                    let width = 60.min(area.width);
                    let height = 7;
                    let x = (area.width.saturating_sub(width)) / 2;
                    let y = (area.height.saturating_sub(height)) / 2;
                    let rect = Rect::new(x, y, width, height);
                    f.render_widget(ratatui::widgets::Clear, rect);
                    let mut lines = Vec::new();
                    if let Some(req) = &self.approval_request {
                        lines.push(Line::from(format!("Approve tool: {}", req.tool)));
                        lines.push(Line::from(format!("Reason: {}", req.reason)));
                        lines.push(Line::from(format!("Args: {}", req.args)));
                    }
                    lines.push(Line::from("y = approve, n = deny"));
                    let block = Block::default().borders(Borders::ALL).title("Approval");
                    let para = Paragraph::new(Text::from(lines)).block(block);
                    f.render_widget(para, rect);
                }

                // api key dialog overlay
                if let Some(buf) = &self.api_key_prompt {
                    let area = f.size();
                    let width = 60.min(area.width);
                    let height = 5;
                    let x = (area.width.saturating_sub(width)) / 2;
                    let y = (area.height.saturating_sub(height)) / 2;
                    let rect = Rect::new(x, y, width, height);
                    f.render_widget(ratatui::widgets::Clear, rect);
                    let masked: String = "*".repeat(buf.len());
                    let lines = vec![
                        Line::from("Enter OpenRouter API key"),
                        Line::from(masked),
                        Line::from("Enter to save, Esc to cancel"),
                    ];
                    let block = Block::default().borders(Borders::ALL).title("API Key");
                    let para = Paragraph::new(Text::from(lines)).block(block);
                    f.render_widget(para, rect);
                }

                // model picker overlay
                if let Some(picker) = &self.model_picker {
                    let area = f.size();
                    let width = (area.width * 3 / 4).max(40).min(area.width);
                    let height = (area.height * 3 / 4).max(10).min(area.height);
                    let x = (area.width.saturating_sub(width)) / 2;
                    let y = (area.height.saturating_sub(height)) / 2;
                    let rect = Rect::new(x, y, width, height);
                    f.render_widget(ratatui::widgets::Clear, rect);
                    let visible = height.saturating_sub(2) as usize;
                    let start = picker.selected.saturating_sub(visible / 2);
                    let end = (start + visible).min(picker.models.len());
                    let mut lines = Vec::new();
                    lines.push(Line::from("Select model: Up/Down, Enter, Esc"));
                    for (i, m) in picker.models[start..end].iter().enumerate() {
                        let idx = start + i;
                        if idx == picker.selected {
                            lines.push(Line::from(ratatui::text::Span::styled(format!("> {}", m), Style::default().fg(ratatui::style::Color::Black).bg(ratatui::style::Color::Cyan))));
                        } else {
                            lines.push(Line::from(format!("  {}", m)));
                        }
                    }
                    let block = Block::default().borders(Borders::ALL).title("Models");
                    let para = Paragraph::new(Text::from(lines)).block(block);
                    f.render_widget(para, rect);
                }

                // neon schema picker overlay
                if let Some(picker) = &self.neon_schema_picker {
                    let area = f.size();
                    let width = (area.width * 3 / 4).max(40).min(area.width);
                    let height = (area.height * 3 / 4).max(10).min(area.height);
                    let x = (area.width.saturating_sub(width)) / 2;
                    let y = (area.height.saturating_sub(height)) / 2;
                    let rect = Rect::new(x, y, width, height);
                    f.render_widget(ratatui::widgets::Clear, rect);
                    let visible = height.saturating_sub(2) as usize;
                    let start = picker.selected.saturating_sub(visible / 2);
                    let end = (start + visible).min(picker.schemas.len());
                    let mut lines = Vec::new();
                    lines.push(Line::from("Select Neon schema: Up/Down, Enter, Esc"));
                    for (i, s) in picker.schemas[start..end].iter().enumerate() {
                        let idx = start + i;
                        if idx == picker.selected {
                            lines.push(Line::from(ratatui::text::Span::styled(format!("> {}", s), Style::default().fg(ratatui::style::Color::Black).bg(ratatui::style::Color::Cyan))));
                        } else {
                            lines.push(Line::from(format!("  {}", s)));
                        }
                    }
                    let block = Block::default().borders(Borders::ALL).title("Neon Schemas");
                    let para = Paragraph::new(Text::from(lines)).block(block);
                    f.render_widget(para, rect);
                }

                let spinner_frames = ["|", "/", "-", "\\"];
                let spin = if self.busy { format!(" {}", spinner_frames[self.spinner % spinner_frames.len()]) } else { String::new() };
                let busy_text = if self.busy { "  [AI sedang bekerja...]" } else { "" };
                // palette may have been rendered to status_area; append busy indicator to title instead
                let input_title = format!("Input{}{}", spin, busy_text);
                let input_widget = Paragraph::new(self.input.buffer.as_str())
                    .block(Block::default().borders(Borders::ALL).title(input_title));
                f.render_widget(input_widget, input_area);
                // show text cursor
                let cursor_chars = self.input.buffer[..self.input.cursor].chars().count() as u16;
                let cursor_x = input_area.x + 1 + cursor_chars;
                let cursor_y = input_area.y + 1;
                if cursor_x < input_area.x + input_area.width && cursor_y < input_area.y + input_area.height {
                    f.set_cursor(cursor_x, cursor_y);
                }

                let status = Paragraph::new(format!("Mode: {:?}", self.mode)).style(Theme::info());
                let _ = status;
            })?;

            if event::poll(std::time::Duration::from_millis(50))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press { continue; }
                    if self.approval_pending {
                        match key.code {
                            KeyCode::Char('y') | KeyCode::Char('Y') => {
                                let tx = self.approval_sender_shared.lock().await.take();
                                if let Some(tx) = tx {
                                    let _ = tx.send(true);
                                }
                                self.approval_pending = false;
                                self.approval_request = None;
                            }
                            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                                let tx = self.approval_sender_shared.lock().await.take();
                                if let Some(tx) = tx {
                                    let _ = tx.send(false);
                                }
                                self.approval_pending = false;
                                self.approval_request = None;
                            }
                            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => { self.should_quit = true; }
                            _ => {}
                        }
                        continue;
                    }
                    if let Some(buf) = &mut self.api_key_prompt {
                        match key.code {
                            KeyCode::Char(c) if !(c == 'c' && key.modifiers.contains(KeyModifiers::CONTROL)) => buf.push(c),
                            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => { self.should_quit = true; }
                            KeyCode::Backspace => { buf.pop(); }
                            KeyCode::Enter => {
                                let keyval = self.api_key_prompt.take().unwrap_or_default();
                                if !keyval.trim().is_empty() {
                                    // persist
                                    let dir = dirs_config();
                                    let _ = std::fs::create_dir_all(&dir);
                                    let path = dir.join(".env");
                                    let content = std::fs::read_to_string(&path).unwrap_or_default();
                                    let filtered: Vec<&str> = content.lines().filter(|l| !l.trim_start().starts_with("OPENROUTER_API_KEY=")).collect();
                                    let mut new = filtered.join("\n");
                                    if !new.is_empty() && !new.ends_with('\n') { new.push('\n'); }
                                    new.push_str(&format!("OPENROUTER_API_KEY={}\n", keyval.trim()));
                                    let _ = std::fs::write(&path, new);
                                    std::env::set_var("OPENROUTER_API_KEY", keyval.trim());
                                    self.mode = Mode::Ai;
                                    self.chat.push("API key saved. Switched to AI mode.".to_string());
                                    // fetch models
                                    if !self.busy {
                                        let cfg = crate::core::provider::ProviderConfig::from_env();
                                        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
                                        self.pending = Some(rx);
                                        self.busy = true;
                                        tokio::spawn(async move {
                                            let res = crate::core::provider::Provider::list_models(&cfg.base_url, &cfg.api_key).await
                                                .map(|models| crate::core::provider::Provider::free_models(&models))
                                                .map_err(|e| e.to_string());
                                            let _ = tx.send(PendingResult::Models(res));
                                        });
                                    }
                                } else {
                                    self.chat.push("API key empty, cancelled.".to_string());
                                }
                            }
                            KeyCode::Esc => { self.api_key_prompt = None; self.chat.push("API key entry cancelled.".to_string()); }
                            _ => {}
                        }
                        continue;
                    }
                    if self.model_picker.is_some() {
                        match key.code {
                            KeyCode::Up => {
                                if let Some(p) = &mut self.model_picker {
                                    if p.selected > 0 { p.selected -= 1; }
                                }
                            }
                            KeyCode::Down => {
                                if let Some(p) = &mut self.model_picker {
                                    if p.selected + 1 < p.models.len() { p.selected += 1; }
                                }
                            }
                            KeyCode::Enter => {
                                if let Some(p) = self.model_picker.take() {
                                    if let Some(m) = p.models.get(p.selected) {
                                        let m = m.clone();
                                        std::env::set_var("FELINO_AI_MODEL", &m);
                                        let _ = std::fs::write(dirs_config().join("model.txt"), &m);
                                        self.chat.push(format!("Model set to: {}", m));
                                        if let Some(o) = &self.orchestrator {
                                            let mut o = o.lock().await;
                                            o.provider = crate::core::provider::Provider::new(crate::core::provider::ProviderConfig::from_env());
                                        }
                                    }
                                }
                            }
                            KeyCode::Esc => { self.model_picker = None; self.chat.push("Model picker closed.".to_string()); }
                            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => { self.should_quit = true; }
                            _ => {}
                        }
                        continue;
                    }
                    if self.neon_schema_picker.is_some() {
                        match key.code {
                            KeyCode::Up => {
                                if let Some(p) = &mut self.neon_schema_picker {
                                    if p.selected > 0 { p.selected -= 1; }
                                }
                            }
                            KeyCode::Down => {
                                if let Some(p) = &mut self.neon_schema_picker {
                                    if p.selected + 1 < p.schemas.len() { p.selected += 1; }
                                }
                            }
                            KeyCode::Enter => {
                                if let Some(p) = self.neon_schema_picker.take() {
                                    if let Some(s) = p.schemas.get(p.selected) {
                                        let s = s.clone();
                                        std::env::set_var("FELINO_NEON_SCHEMA", &s);
                                        self.neon_schema = Some(s.clone());
                                        self.mode = Mode::Direct("neon".to_string());
                                        self.chat.push(format!("Neon schema set to: {}", s));
                                        self.chat.push("Switched to neon direct mode".to_string());
                                    }
                                }
                            }
                            KeyCode::Esc => { self.neon_schema_picker = None; self.chat.push("Neon schema picker closed.".to_string()); }
                            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => { self.should_quit = true; }
                            _ => {}
                        }
                        continue;
                    }
                    if self.busy {
                        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                            self.should_quit = true;
                        }
                        continue;
                    }
                    match key.code {
                        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            self.should_quit = true;
                        }
                        KeyCode::Up => self.input.history_up(),
                        KeyCode::Down => self.input.history_down(),
                        KeyCode::Char(c) => self.input.push(c),
                        KeyCode::Backspace => self.input.backspace(),
                        KeyCode::Delete => self.input.delete(),
                        KeyCode::PageUp => {
                            self.chat_auto_scroll = false;
                            self.chat_vscroll = self.chat_vscroll.saturating_sub(10);
                        }
                        KeyCode::PageDown => {
                            self.chat_vscroll = self.chat_vscroll.saturating_add(10);
                            let total = self.chat.lines.len();
                            let max_scroll = total.saturating_sub(1);
                            if self.chat_vscroll >= max_scroll {
                                self.chat_vscroll = max_scroll;
                                self.chat_auto_scroll = true;
                            }
                        }
                        KeyCode::Left if key.modifiers.contains(KeyModifiers::SHIFT) => {
                            self.chat_hscroll = self.chat_hscroll.saturating_sub(4);
                        }
                        KeyCode::Right if key.modifiers.contains(KeyModifiers::SHIFT) => {
                            self.chat_hscroll += 4;
                        }
                        KeyCode::Left => self.input.move_left(),
                        KeyCode::Right => self.input.move_right(),
                        KeyCode::Home => self.input.move_home(),
                        KeyCode::End => self.input.move_end(),
                        KeyCode::Enter => {
                            let line = self.input.buffer.clone();
                            self.input.add_history(line.clone());
                            let dir = dirs_config();
                            let _ = std::fs::create_dir_all(&dir);
                            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("history.txt")) {
                                use std::io::Write;
                                let _ = writeln!(f, "{}", line.trim());
                            }
                            self.input.clear();
                            self.chat_auto_scroll = true;
                            self.chat_hscroll = 0;
                            self.handle_input(&line).await;
                        }
                        KeyCode::Esc => self.input.clear(),
                        _ => {}
                    }
                }
            }
        }

        disable_raw_mode()?;
        stdout().execute(LeaveAlternateScreen)?;
        Ok(())
    }

    fn push_neon_result(&mut self, result: &str) {
        let colors = [
            ratatui::style::Color::Cyan,
            ratatui::style::Color::Green,
            ratatui::style::Color::Yellow,
            ratatui::style::Color::Magenta,
            ratatui::style::Color::Blue,
        ];
        for (i, line) in result.lines().enumerate() {
            if line.trim().is_empty() {
                self.chat.push(ratatui::text::Line::from(""));
                continue;
            }
            if !line.contains('|') {
                self.chat.push(ratatui::text::Line::from(ratatui::text::Span::styled(
                    line.to_string(),
                    ratatui::style::Style::default().fg(ratatui::style::Color::Cyan),
                )));
                continue;
            }
            let is_header = i == 0;
            let mut spans: Vec<ratatui::text::Span> = Vec::new();
            for (ci, col) in line.split(" | ").enumerate() {
                // keep padding for alignment
                let (fg, bg) = if is_header {
                    (ratatui::style::Color::White, Some(ratatui::style::Color::Blue))
                } else {
                    (colors[ci % colors.len()], None)
                };
                let mut style = ratatui::style::Style::default().fg(fg);
                if let Some(bg) = bg {
                    style = style.bg(bg);
                }
                if is_header {
                    style = style.add_modifier(ratatui::style::Modifier::BOLD);
                }
                if ci > 0 {
                    spans.push(ratatui::text::Span::raw(" | "));
                }
                spans.push(ratatui::text::Span::styled(col.to_string(), style));
            }
            self.chat.push(ratatui::text::Line::from(spans));
        }
    }

    async fn handle_input(&mut self, line: &str) {
        let line = line.trim();
        if line.is_empty() { return; }
        self.chat.push(format!("> {}", line));

        if !line.starts_with('/') {
            // AI mode or direct
            match &self.mode {
                Mode::Ai => {
                    if self.busy {
                        self.chat.push("Busy, please wait...".to_string());
                        return;
                    }
                    if let Some(o) = &self.orchestrator {
                        let orch = o.clone();
                        let registry = self.registry.clone();
                        let line = line.to_string();
                        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
                        self.pending = Some(rx);
                        self.busy = true;
                        tokio::spawn(async move {
                            let mut o = orch.lock().await;
                            o.tools.refresh_from_plugins(&registry).await;
                            let res = o.run_turn(&line).await.map_err(|e| e.to_string());
                            let _ = tx.send(PendingResult::Ai(res));
                        });
                    } else {
                        self.chat.push("AI not configured".to_string());
                    }
                }
                Mode::Direct(plugin) => {
                    let p = plugin.clone();
                    match crate::plugin_manager::dispatcher::Dispatcher::dispatch_command(&self.registry, &self.ctx, &format!("/{}", p), line).await {
                        Ok(r) => {
                            if p == "neon" {
                                self.push_neon_result(&r);
                            } else if p == "shell" {
                                if r.trim().is_empty() {
                                    self.chat.push(String::new());
                                } else {
                                    for line in r.lines() {
                                        self.chat.push(line.to_string());
                                    }
                                }
                            } else {
                                self.chat.push(r);
                            }
                        }
                        Err(e) => self.chat.push(format!("Error: {}", e)),
                    }
                }
            }
            return;
        }

        let mut parts = line.splitn(2, ' ');
        let cmd = parts.next().unwrap_or("");
        let args = parts.next().unwrap_or("").trim();

        match cmd {
            "/exit" => { self.should_quit = true; }
            "/clear" => { self.chat.lines.clear(); }
            "/help" => { self.chat.push("Commands: /ai /neon /firestore /rtdb /shell /arduino /mcp /help /clear /exit /install /configure /enable /disable /remove".to_string()); }
            "/models" => {
                if self.busy { self.chat.push("Busy, please wait...".to_string()); return; }
                let cfg = crate::core::provider::ProviderConfig::from_env();
                let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
                self.pending = Some(rx);
                self.busy = true;
                tokio::spawn(async move {
                    let res = crate::core::provider::Provider::list_models(&cfg.base_url, &cfg.api_key).await
                        .map(|models| crate::core::provider::Provider::free_models(&models))
                        .map_err(|e| e.to_string());
                    let _ = tx.send(PendingResult::Models(res));
                });
            }
            "/model" => {
                if args.is_empty() {
                    self.chat.push(format!("Current model: {}", std::env::var("FELINO_AI_MODEL").unwrap_or_default()));
                } else {
                    std::env::set_var("FELINO_AI_MODEL", args);
                    // persist
                    let _ = std::fs::write(dirs_config().join("model.txt"), args);
                    self.chat.push(format!("Model set to: {}", args));
                    // rebuild orchestrator provider
                    if let Some(o) = &self.orchestrator {
                        let mut o = o.lock().await;
                        o.provider = crate::core::provider::Provider::new(crate::core::provider::ProviderConfig::from_env());
                    }
                }
            }
            "/ai" => {
                let key = std::env::var("OPENROUTER_API_KEY").unwrap_or_default();
                if key.trim().is_empty() {
                    self.api_key_prompt = Some(String::new());
                    self.chat.push("Enter OpenRouter API key in the dialog.".to_string());
                } else {
                    self.mode = Mode::Ai;
                    self.chat.push("Switched to AI mode".to_string());
                    // open model picker directly
                    if !self.busy {
                        let cfg = crate::core::provider::ProviderConfig::from_env();
                        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
                        self.pending = Some(rx);
                        self.busy = true;
                        tokio::spawn(async move {
                            let res = crate::core::provider::Provider::list_models(&cfg.base_url, &cfg.api_key).await
                                .map(|models| crate::core::provider::Provider::free_models(&models))
                                .map_err(|e| e.to_string());
                            let _ = tx.send(PendingResult::Models(res));
                        });
                    }
                }
            }
            "/neon" | "/firestore" | "/rtdb" | "/shell" | "/arduino" | "/mcp" => {
                if cmd == "/neon" && args.is_empty() {
                    // open schema picker
                    if self.busy {
                        self.chat.push("Busy, please wait...".to_string());
                        return;
                    }
                    let conn = crate::modules::neon::neon_connection_string();
                    match conn {
                        Some(c) => {
                            let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
                            self.pending = Some(rx);
                            self.busy = true;
                            tokio::spawn(async move {
                                let res = crate::modules::neon::fetch_schemas(&c).await.map_err(|e| e.to_string());
                                let _ = tx.send(PendingResult::NeonSchemas(res));
                            });
                            self.chat.push("Fetching Neon schemas...".to_string());
                        }
                        None => self.chat.push("Neon connection not configured. Set DATABASE_URL or FELINO_NEON_DATABASE_URL.".to_string()),
                    }
                } else if args.is_empty() {
                    let name = cmd.trim_start_matches('/');
                    self.mode = Mode::Direct(name.to_string());
                    self.chat.push(format!("Switched to {} direct mode", name));
                } else {
                    // dispatch
                    match crate::plugin_manager::dispatcher::Dispatcher::dispatch_command(&self.registry, &self.ctx, cmd, args).await {
                        Ok(r) => {
                            if cmd == "/neon" {
                                self.push_neon_result(&r);
                            } else if cmd == "/shell" {
                                if r.trim().is_empty() {
                                    self.chat.push(String::new());
                                } else {
                                    for line in r.lines() {
                                        self.chat.push(line.to_string());
                                    }
                                }
                            } else {
                                self.chat.push(r);
                            }
                        }
                        Err(e) => self.chat.push(format!("Error: {}", e)),
                    }
                }
            }
            _ => {
                // install/configure/enable/disable/remove/mcp subcommands -> dispatch to plugin if applicable
                // try mcp plugin for /mcp already handled above? /mcp with args dispatch
                if cmd == "/install" || cmd == "/configure" || cmd == "/enable" || cmd == "/disable" || cmd == "/remove" {
                    // map to plugin by next token? simple: dispatch to all? Try mcp? 
                    self.chat.push("Lifecycle command received (minimal)".to_string());
                } else {
                    match crate::plugin_manager::dispatcher::Dispatcher::dispatch_command(&self.registry, &self.ctx, cmd, args).await {
                        Ok(r) => self.chat.push(r),
                        Err(e) => self.chat.push(format!("Error: {}", e)),
                    }
                }
            }
        }
    }
}

fn dirs_config() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(home).join(".config/felino")
}

