use std::{collections::HashMap, io, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use tokio::sync::mpsc;
use ratatui::{ Terminal, backend::CrosstermBackend, layout::{Alignment, Constraint, Direction, Layout, Rect}, style::{Modifier, Style, Stylize, Color}, text::{Line, Span}, widgets::{Block, Clear, Paragraph, Wrap, BorderType}}; use crossterm::{event::{self, Event, KeyCode}};
use crate::{ config::CONFIG, core::{header::Header, context::XAllContext, effect::EffectLifespan, event::XEvent, generated_plugins, notify::{NotifScope, StatusLevel}, xconf::cache::XAllMainConfig}, traits::{InputMode, PluginAction, XAllPlugin} };

pub enum Intent{
    Modal(ActiveModal, String),
    CliAction(String),
    Quit,
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveModal{
    Health,
    CheckHealth,
    Keybinds,
    Help,
    None
}

pub struct ModalState{
    pub active: ActiveModal,
    pub title: String,
    pub lines: Vec<Line<'static>>,
    pub selected_idx: usize,
    pub max_scroll: usize
}

impl ModalState{
    pub fn new() ->Self{
        Self{
            active: ActiveModal::None,
            title: String::new(),
            lines: Vec::new(),
            selected_idx: 0,
            max_scroll: 0
        }
    }

    pub fn clear(&mut self){
        self.active = ActiveModal::None;
        self.title.clear();
        self.lines.clear();
        self.selected_idx = 0;
        self.max_scroll = 0;
    }
}

pub struct XAll{
    pub ctx: XAllContext,
    pub loaded_plugins: HashMap<u16, Box<dyn XAllPlugin>>,
    pub modal: ModalState
}

impl XAll{
    pub fn new(target_plugin: Option<&str>, active_config: XAllMainConfig)-> Self{
        let mut ctx = XAllContext::new();
        let mut raw_plugins = HashMap::new(); //first plugin set
        let mut final_plugins = HashMap::new(); //second

        ctx.key.bind_add("Tab", "Active Workspace Modules", 0, |c|{
            c.notify.send(StatusLevel::Info, "Xall", "Swapping active plugin scope...", NotifScope::Entire, 1000);
        });
        ctx.key.bind_add("f", "Fullscreen", 0, |c|{
            c.is_fullscreen = !c.is_fullscreen;
        });
        generated_plugins::load_all_plugins(&mut raw_plugins);

        let mut seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;

        for (_, mut plug) in raw_plugins{
            let mut id = ((seed % 9000) + 1000) as u16;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);

            while final_plugins.contains_key(&id){
                id = (((id as u64 + seed) % 9000) + 1000) as u16;
            }
            let meta = plug.identity();
            let p_name = meta.name.to_string();
            let lookup_name = p_name.to_lowercase();
            ctx.plugin_reg_names.insert(lookup_name.clone(), id);
            ctx.id.registry.insert(id, meta);

            if let Some(user_def) = active_config.active_plugins.get(&lookup_name){
                if let Err(cfg_err) = plug.config(user_def){
                    eprintln!("\x1b[1;31m[CFG ERR]\x1b[0m Failed to load plugin config '{}': {}", p_name, cfg_err);
                    std::process::exit(1);
                }
                for bind in &user_def.keybindings{
                    let action_trigger = bind.action.clone();
                    let desc_str = bind.desc.clone().unwrap_or_else(|| "Custom action mapping".to_string());
                }
            }
            plug.register_commands(&mut ctx);
            if final_plugins.is_empty(){
                ctx.active_plugin_id = id;
            }
            final_plugins.insert(id, plug);
        }

        if let Some(target) = target_plugin{
            if let Some(random_id) = ctx.plugin_reg_names.get(&target.to_lowercase()){
                ctx.active_plugin_id = *random_id;
            }else{
                ctx.active_plugin_id = 0;
            }
        }else{
            ctx.active_plugin_id = 0;
        }

        Self{
            ctx, loaded_plugins: final_plugins, modal: ModalState::new()
        }
    }

    fn dispatch_intent(&mut self, intent: Intent){
        match intent{
            Intent::Modal(modal_type, title) =>{
                let theme = self.ctx.theme.current();
                self.modal.selected_idx = 0;
                self.modal.lines.clear();
                self.modal.title = title;
                self.modal.active = modal_type.clone();
                if let Some(plugin) = self.loaded_plugins.get(&self.ctx.active_plugin_id){
                    match modal_type{
                        ActiveModal::Health =>{
                            let pairs = plugin.health();
                            if pairs.is_empty(){
                                self.modal.lines.push(Line::from(vec![Span::styled("✔ Core operations clear.", Style::default().fg(theme.success))]));
                            }else{
                                for p in pairs{
                                    let c = if p.is_error{theme.error}else{theme.secondary};
                                    let prefix = if p.is_error{"  ✘ CRITICAL: "} else {"  ⚠ WARN: "};
                                    self.modal.lines.push(Line::from(vec![Span::styled(format!("{}{}", prefix, p.issue), Style::default().fg(c))]));
                                    self.modal.lines.push(Line::from(vec![Span::styled(format!("🔧 FIX: {}", p.fix), Style::default().fg(theme.dim).add_modifier(Modifier::ITALIC))]));
                                    self.modal.lines.push(Line::from(""));
                                }
                            }
                        }
                        ActiveModal::CheckHealth =>{
                            for(id, plugin) in &self.loaded_plugins{
                                let meta = plugin.identity();
                                self.modal.lines.push(Line::from(vec![Span::styled(format!("📦 Registry Node: {} [ID: #{:04}]", meta.name.to_uppercase(), id), Style::default().fg(theme.primary))]));
                                let pairs = plugin.health();
                                if pairs.is_empty(){
                                    self.modal.lines.push(Line::from(vec![Span::styled("  ✔ Integrity Validated :)", Style::default().fg(theme.success))]));
                                }else{
                                    for p in pairs{
                                        let c = if p.is_error {theme.error} else {theme.secondary};
                                        self.modal.lines.push(Line::from(vec![Span::styled(format!("     • Found: {}", p.issue), Style::default().fg(c))]));
                                    }
                                }
                                self.modal.lines.push(Line::from(Span::styled(" ──────────────────────────────────────────────────────────", Style::default().fg(Color::DarkGray))));
                            }
                        }
                        ActiveModal::Keybinds =>{
                            if let Some(plugin) = self.loaded_plugins.get(&self.ctx.active_plugin_id){
                                for b in plugin.keybinds(){
                                    self.modal.lines.push(Line::from(vec![
                                        Span::styled(format!("  󰧺{:<14}", b.key), Style::default().fg(theme.secondary).add_modifier(Modifier::BOLD)),
                                        Span::styled(format!("   {}", b.desc), Style::default().fg(theme.text))
                                    ]));
                                }
                            }
                        }
                        ActiveModal::Help =>{
                            if let Some(plugin) = self.loaded_plugins.get(&self.ctx.active_plugin_id){
                                for line in plugin.help(){
                                    self.modal.lines.push(Line::from(vec![Span::styled(format!(" {}", line), Style::default().fg(theme.text))]));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            },
            Intent::CliAction(cmd) => self.ctx.dispach_cli_action(&cmd),
            Intent::Quit => {},
            Intent::None => {}
        }
    }

    fn centered_rect(&self, percent_x: u16, percent_y: u16, r: Rect) -> Rect{
        let popup_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]).split(r);
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]).split(popup_layout[1])[1]
    }

    pub fn run(&mut self) -> io::Result<()>{
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
        runtime.block_on(async{
            let (tx, mut rx) = mpsc::channel::<XEvent>(100);
            self.ctx.event_tx = tx.clone();

            let input_poll_tx = tx.clone();
            tokio::spawn(async move{
                loop{
                    if let Ok(true) = event::poll(Duration::from_millis(10)){
                        match event::read(){
                            Ok(Event::Key(key)) =>{
                                if input_poll_tx.send(XEvent::Key(key)).await.is_err(){break;}
                            }
                            Ok(Event::Resize(w, h)) =>{
                                if input_poll_tx.send(XEvent::Resize(w, h)).await.is_err(){break;}
                            }
                            _ => {}
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            });

            let socket_tx = tx.clone();
            let socket_path = CONFIG.daemon_socket.clone();
            tokio::spawn(async move{
                loop{
                    match tokio::net::UnixStream::connect(&socket_path).await{
                        Ok(stream) => {
                            use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
                            let (raw_reader, mut writer) = tokio::io::split(stream);
                            let mut reader = BufReader::new(raw_reader).lines();
                            if writer.write_all(b"XALL_ONLINE\n").await.is_err(){
                                let _ = socket_tx.send(XEvent::Sock("ERR: Socket handshake failed".to_string())).await;
                                tokio::time::sleep(Duration::from_secs(2)).await;
                                continue;
                            }
                            while let Ok(Some(line)) = reader.next_line().await{
                                let proc_line = line.trim().to_string();
                                if !proc_line.is_empty(){
                                    if socket_tx.send(XEvent::Sock(proc_line)).await.is_err(){break;}
                                }
                            }
                            let _ = socket_tx.send(XEvent::Sock("DISCONNECTED".to_string())).await;
                        }
                        Err(e) =>{
                            let _ = socket_tx.send(XEvent::Sock(format!("ERR: Socket offline ({})", e.kind()))).await;
                        }
                    }
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
            });

            let ticker_tx = tx.clone();
            tokio::spawn(async move{
                loop{
                    if ticker_tx.send(XEvent::Tick).await.is_err(){break;}
                    tokio::time::sleep(Duration::from_millis(16)).await;
                }
            });

            crossterm::terminal::enable_raw_mode()?;
            let mut stdout = io::stdout();
            crossterm::execute!(stdout, crossterm::terminal::EnterAlternateScreen, crossterm::cursor::Hide)?;
            let backend = CrosstermBackend::new(stdout);
            let mut terminal = Terminal::new(backend)?;
            let mut force_render_trigger = true;

            while let Some(event) = rx.recv().await{
                let mut redraw = false;
                let now = Instant::now();

                if let InputMode::Normal = self.ctx.input_mode{
                    if !self.ctx.input_buffer.is_empty(){
                        let intercept_cmd = self.ctx.input_buffer.clone();
                        self.ctx.input_buffer.clear();
                        match intercept_cmd.trim_start_matches(':'){
                            "health" =>{
                                self.dispatch_intent(Intent::Modal(ActiveModal::Health, "Current Health".to_string()));
                                redraw = true;
                            }
                            "checkhealth" =>{
                                self.dispatch_intent(Intent::Modal(ActiveModal::CheckHealth, "System-wide Health Check".to_string()));
                                redraw = true;
                            }
                            "keybinds" => {
                                self.dispatch_intent(Intent::Modal(ActiveModal::Keybinds, "Keybind Map".to_string()));
                                redraw = true;
                            }
                            "help" =>{
                                self.dispatch_intent(Intent::Modal(ActiveModal::Help, "Help Docs".to_string()));
                                redraw = true;
                            }
                            "loglist" =>{
                                if let Some(plugin) = self.loaded_plugins.get(&self.ctx.active_plugin_id){
                                    let h = plugin.health();
                                    let errs = h.iter().filter(|x| x.is_error).count();
                                    let warns = h.iter().filter(|x| !x.is_error).count();
                                    if errs == 0 && warns == 0{
                                        self.ctx.notify.send(StatusLevel::Success, "HEALTH", "Verified clean runtime diagnostics.", NotifScope::Exclusive(self.ctx.active_plugin_id), 2000);
                                    }else{
                                        self.ctx.notify.send(StatusLevel::Warning, "HEALTH", &format!("Found: {}E/{}W active.", errs, warns), NotifScope::Exclusive(self.ctx.active_plugin_id), 3000);
                                    }
                                }
                                redraw = true;
                            }
                            _ => {self.dispatch_intent(Intent::CliAction(intercept_cmd));}
                        }
                    }
                }

                match event{
                    XEvent::Key(key_event) =>{
                        self.ctx.theme.theme_manager.refresh();
                        if key_event.kind == crossterm::event::KeyEventKind::Press{
                            redraw = true;
                            if self.modal.active != ActiveModal::None{
                                match key_event.code{
                                    KeyCode::Esc | KeyCode::Char('q') =>{
                                        self.modal.clear();
                                    }
                                    KeyCode::Up | KeyCode::Char('k') =>{
                                        if self.modal.selected_idx > 0 {self.modal.selected_idx -= 1;}
                                    }
                                    KeyCode::Down | KeyCode::Char('j') =>{
                                        if self.modal.selected_idx < self.modal.max_scroll {self.modal.selected_idx += 1;}
                                    }
                                    _ => {}
                                }
                            }else{
                                let mut plugin_intercepted = false;
                                if self.ctx.active_plugin_id != 0{
                                    if let Some(plugin) = self.loaded_plugins.get_mut(&self.ctx.active_plugin_id){
                                        plugin_intercepted = plugin.handle_keys(key_event, &mut self.ctx);
                                    }
                                }
                                if !plugin_intercepted{
                                    let active_plugin_ref = self.loaded_plugins.get(&self.ctx.active_plugin_id);
                                    if let PluginAction::Quit = self.ctx.handle_key_input(key_event, active_plugin_ref){
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    XEvent::Resize(w, h) =>{
                        terminal.resize(Rect::new(0,0,w,h))?;
                        redraw = true;
                    }
                    XEvent::Sock(payload) =>{
                        redraw = true;
                        if payload.trim() =="update"{
                            self.ctx.theme.theme_manager.refresh();
                            self.ctx.notify.send(StatusLevel::Success, "SYSTEM", "Theme updated" , NotifScope::Entire, 2500);
                        }else if payload.starts_with("ERR:"){
                            let notified = self.ctx.state.get("core:daemon", "is_offline") == 1;
                            if !notified{
                                self.ctx.notify.send(StatusLevel::Error, "DAEMON", &payload, NotifScope::Entire, 3000);
                                self.ctx.state.set("core:daemon", "is_offline", 1);
                            }
                        }else if payload == "DISCONNECTED"{
                            self.ctx.notify.send(StatusLevel::Warning, "DAEMON", "UDS connection dropped", NotifScope::Entire, 2000);
                            self.ctx.state.set("core:daemon", "is_offline", 1);
                        }else if payload == "XALL_ONLINE"{
                            let was_offline = self.ctx.state.get("core:daemon", "is_offline") == 1;
                            if was_offline{
                                self.ctx.notify.send(StatusLevel::Success, "DAEMON", "UDS Socket Connected", NotifScope::Entire, 2500);
                                self.ctx.state.set("core:daemon", "is_offline", 0);
                            }
                        }
                    }
                    XEvent::Tick =>{
                        if !self.ctx.effects.is_empty() && CONFIG.effects_on{
                            let mut working_fx = std::mem::take(&mut self.ctx.effects);
                            working_fx.retain_mut(|effect|{
                                if let EffectLifespan::Duration(limit) = effect.lifespan{
                                    if now.duration_since(effect.started_at) >= limit {return false;}
                                }
                                (effect.callback)(&mut self.ctx);
                                true
                            });
                            self.ctx.effects.extend(working_fx);
                            redraw = true;
                        }
                        if self.ctx.notify.prune_expired(now){
                            redraw = true;
                        }
                    }
                    XEvent::Notif => {}
                    XEvent::IpcMessage{..} =>{}
                }

                if redraw || force_render_trigger || self.ctx.notify.force{
                    self.ctx.notify.force = false;
                    force_render_trigger = false;
                    terminal.draw(|frame|{
                        let fullscreen = frame.area();
                        let current_theme = self.ctx.theme.current();
                        let header_height = if self.ctx.is_fullscreen{0}else{1};
                        let bg = Block::new().bg(current_theme.surface);
                        frame.render_widget(bg, fullscreen);
                        let structural_chunks = Layout::default()
                            .direction(Direction::Vertical)
                            .constraints([Constraint::Length(header_height), Constraint::Min(0), Constraint::Length(1)]).split(fullscreen);
                        let header = structural_chunks[0];
                        let workspace = structural_chunks[1];
                        let footer = structural_chunks[2];

                        if !self.ctx.is_fullscreen{
                            Header::render(frame, header, &self.ctx);
                        }

                        if self.ctx.active_plugin_id != 0{
                            if let Some(plugin) = self.loaded_plugins.get_mut(&self.ctx.active_plugin_id){
                                plugin.render(frame, workspace, &mut self.ctx);
                            }
                        }else{
                            frame.render_widget(Paragraph::new("This is from core/xall.rs. CHANGE THIS!!! but not now, chill out"), workspace);
                        }

                        let current_theme = self.ctx.theme.current();
                        if let InputMode::Interface = self.ctx.input_mode{
                            if !self.ctx.input_buffer.is_empty(){
                                if self.ctx.autocomplete.is_active && !self.ctx.autocomplete.matches.is_empty(){
                                        let total_matches = self.ctx.autocomplete.matches.len();
                                        let max_height = std::cmp::min(total_matches, 8) as u16; //max items in fzf list
                                        let frame_height = max_height + 2;
                                        let popup_area = Rect{
                                            x: workspace.x + 1,
                                            y: workspace.y + workspace.height.saturating_sub(frame_height),
                                            width: std::cmp::min(workspace.width.saturating_sub(2), 65),
                                            height: frame_height
                                        };
                                        frame.render_widget(Clear, popup_area);

                                        let start_idx = self.ctx.autocomplete.selected_idx.saturating_sub(2);
                                        let visible_slice = self.ctx.autocomplete.matches.iter().skip(start_idx).take(max_height as usize);

                                        let mut lines = Vec::new();
                                        for(i, item) in visible_slice.enumerate(){
                                            let current_idx = start_idx + i;
                                            let is_selected = current_idx == self.ctx.autocomplete.selected_idx;
                                            let style = if is_selected{
                                                Style::default().bg(current_theme.secondary).fg(current_theme.bg)
                                            }else{
                                                Style::default().fg(current_theme.text)
                                            };

                                            let search = if self.ctx.input_buffer.is_empty() {""}else{&self.ctx.input_buffer[1..]};
                                            let display_str = item.display.to_lowercase();
                                            let mut spans = vec![Span::styled(format!(" {} ", item.icon), style)];

                                            let pattern = search.split('/').last().unwrap_or(search).to_lowercase();

                                            if !pattern.is_empty() && display_str.contains(&pattern){
                                                let pos = display_str.find(&pattern).unwrap();
                                                spans.push(Span::styled(&item.display[..pos], style));
                                                spans.push(Span::styled(&item.display[pos..pos + pattern.len()], style.fg(current_theme.primary).add_modifier(Modifier::BOLD)));
                                                spans.push(Span::styled(&item.display[pos + pattern.len()..], style));
                                            }else{
                                                spans.push(Span::styled(&item.display, style));
                                            };
                                            lines.push(Line::from(spans));
                                        }
                                            let block = Block::bordered().border_type(BorderType::Rounded).border_style(Style::default().fg(current_theme.secondary)).bg(current_theme.surface);
                                            frame.render_widget(Paragraph::new(lines).block(block), popup_area);
                                    }
                                    let icon = if self.ctx.input_buffer.starts_with('/') { " 󰍉 " } else { "  " };
                                    let input_row = Line::from(vec![
                                        Span::styled(icon, Style::default().fg(current_theme.secondary).add_modifier(Modifier::BOLD)),
                                        Span::styled(self.ctx.input_buffer.clone(), Style::default().fg(current_theme.text))
                                    ]);
                                    frame.render_widget(Paragraph::new(input_row).bg(current_theme.surface), footer);
                                }
                            }
                        if self.modal.active != ActiveModal::None{
                            let popup_area = self.centered_rect(75, 60, workspace);
                            frame.render_widget(Clear, popup_area);

                            let body_inner_height = popup_area.height.saturating_sub(2) as usize;
                            if self.modal.lines.len() > body_inner_height{
                                self.modal.max_scroll = self.modal.lines.len() - body_inner_height;
                            }else{
                                self.modal.max_scroll = 0;
                            }

                            let visible_slice: Vec<Line> = self.modal.lines.iter().skip(self.modal.selected_idx).take(body_inner_height).cloned().collect();
                            let scroll_pct = if self.modal.max_scroll > 0{
                                (self.modal.selected_idx * 100) / self.modal.max_scroll
                            }else{100};

                            let block = Block::bordered()
                                .title(Line::from(Span::styled(&self.modal.title, Style::default().fg(current_theme.primary).add_modifier(Modifier::ITALIC))))
                                .title_bottom(Line::from(Span::styled(format!("Scroll: {}% • [Esc/q] Close View", scroll_pct), Style::default().fg(current_theme.dim))).alignment(Alignment::Right))
                                .border_type(ratatui::widgets::BorderType::Rounded)
                                .border_style(Style::default().fg(current_theme.primary))
                                .bg(current_theme.surface);

                            let popup_parag = Paragraph::new(visible_slice).block(block).wrap(Wrap{trim: false});
                            frame.render_widget(popup_parag, popup_area);
                        }

                        self.ctx.notify.draw(frame, workspace, current_theme, self.ctx.active_plugin_id);
                    })?;
                }

            }
            crossterm::terminal::disable_raw_mode()?;
            crossterm::execute!(terminal.backend_mut(), crossterm::terminal::LeaveAlternateScreen, crossterm::cursor::Show)?;
            Ok(())
        })
    }
}
