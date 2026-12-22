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
use ratatui::style::Style;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Terminal;
use std::io::stdout;

pub enum Mode { Ai, Direct(String) }

pub struct ModelPicker {
    pub models: Vec<String>,
    pub selected: usize,
}

pub enum PendingResult {
    Ai(Result<String, String>),
    Models(Result<Vec<String>, String>),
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
    pub api_key_prompt: Option<String>,
    pub busy: bool,
    pub spinner: usize,
    pub pending: Option<tokio::sync::mpsc::UnboundedReceiver<PendingResult>>,
    pub current_tool: Option<String>,
    pub tool_status: std::sync::Arc<tokio::sync::Mutex<Option<String>>>,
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
        let context = ContextManager::new("You are FELINO, a helpful terminal AI assistant. Use tools when needed. You can create an application from a user prompt or a PRD file using create_app (and read_file to read a PRD), implement or change files with create_file, and compile with compile_app. Prefer: create_app to scaffold, create_file to write the actual code for the requested app, then compile_app to build. Do not leave the default hello-world code when the user asks for a specific app. Database rule: if the user prompt does not mention Neon, use SQLite and an Odoo-style module structure; if it mentions Neon, use Neon/Postgres. create_app returns the project structure; show that structure in your response. Place generated apps under ~/home/workspace unless the user gives another path.");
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

        Ok(Self {
            config,
            chat,
            input: InputState::new(),
            registry,
            tools,
            ctx,
            orchestrator,
            mode: Mode::Ai,
            should_quit: false,
            palette: menu::filter(""),
            model_picker: None,
            api_key_prompt: None,
            busy: false,
            spinner: 0,
            pending: None,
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

            terminal.draw(|f| {
                let (main_area, input_area, status_area) = layout::main_layout(f.size());
                // chat
                let text = Text::from(
                    self.chat.lines.iter().map(|l| Line::from(l.clone())).collect::<Vec<_>>()
                );
                let chat_widget = Paragraph::new(text)
                    .block(Block::default().borders(Borders::ALL).title("FELINO"))
                    .wrap(Wrap { trim: false })
                    .scroll((self.chat.lines.len().saturating_sub(main_area.height as usize) as u16, 0));
                f.render_widget(chat_widget, main_area);

                // palette / footer status
                {
                    let mut parts: Vec<String> = Vec::new();
                    parts.push(format!("Mode: {:?}", self.mode));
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

                let spinner_frames = ["|", "/", "-", "\\"];
                let spin = if self.busy { format!(" {}", spinner_frames[self.spinner % spinner_frames.len()]) } else { String::new() };
                let busy_text = if self.busy { "  [AI sedang bekerja...]" } else { "" };
                // palette may have been rendered to status_area; append busy indicator to title instead
                let input_title = format!("Input{}{}", spin, busy_text);
                let input_widget = Paragraph::new(self.input.buffer.as_str())
                    .block(Block::default().borders(Borders::ALL).title(input_title));
                f.render_widget(input_widget, input_area);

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
                        KeyCode::Char(c) => self.input.push(c),
                        KeyCode::Backspace => self.input.backspace(),
                        KeyCode::Delete => self.input.delete(),
                        KeyCode::Left => self.input.move_left(),
                        KeyCode::Right => self.input.move_right(),
                        KeyCode::Home => self.input.move_home(),
                        KeyCode::End => self.input.move_end(),
                        KeyCode::Enter => {
                            let line = self.input.buffer.clone();
                            self.input.clear();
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
                        Ok(r) => self.chat.push(r),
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
                if args.is_empty() {
                    let name = cmd.trim_start_matches('/');
                    self.mode = Mode::Direct(name.to_string());
                    self.chat.push(format!("Switched to {} direct mode", name));
                } else {
                    // dispatch
                    match crate::plugin_manager::dispatcher::Dispatcher::dispatch_command(&self.registry, &self.ctx, cmd, args).await {
                        Ok(r) => self.chat.push(r),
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

