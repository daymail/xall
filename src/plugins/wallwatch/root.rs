mod settings; mod data; mod editor;
use crossterm::event::KeyEvent;
use settings::*; use data::*; use editor::*;
use crate::{
    core::{XAllContext, id::PluginMetadata, notify::{NotifScope, StatusLevel}, xconf::{ast::{PluginDef, XmKeybind}, deserializer::CfgDeserializer}, theme::ColorExt},
    traits::{AutocompleteItem, DiagnosticPair, KeybindMeta, XAllPlugin},
};
use ratatui::{ Frame, layout::{Alignment, Constraint, Direction, Layout, Rect}, prelude::Span, style::{Color, Style, Stylize}, text::Line, widgets::{Block, BorderType, Borders, Clear, Paragraph, Widget}};
use std::{sync::{Arc, Mutex}, collections::{HashMap, HashSet}, path::{Path, PathBuf}};

#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
pub enum WallwatchNotice{
    BinIntegration,
    DaemonHandshake,
}

#[derive(Debug)]
pub struct WallwatchState{
    pub manager: WallwatchMgr,
    pub has_fetched: bool
}

#[derive(Debug)]
pub struct WallwatchPlugin{
    pub settings: WallwatchSettings,
    pub notices: HashSet<WallwatchNotice>,
    pub keybindings: Vec<XmKeybind>,
    pub state: Option<WallwatchState>,
    pub editor: PaletteEditor,
    pub key_map: HashMap<String, String>,
    pub toplevel_dirs: Arc<Mutex<Vec<PathBuf>>>
}

impl WallwatchPlugin{
    pub fn new() -> Self{
        Self{
            settings: WallwatchSettings::default(),
            notices: HashSet::new(),
            keybindings: Vec::new(),
            state: None,
            editor: PaletteEditor::new(),
            key_map: HashMap::new(),
            toplevel_dirs: Arc::new(Mutex::new(Vec::new()))
        }
    }
    fn trigger_once(&mut self, notice: WallwatchNotice, ctx: &mut XAllContext, level: StatusLevel, status: &str, msg: &str, ms: u64){
        if self.notices.insert(notice){
            ctx.notify.send(level, status, msg, NotifScope::Exclusive(ctx.active_plugin_id), ms);
        }
    }
    pub fn config_refresh(&mut self, ctx: &mut XAllContext){
        self.notices.clear();
        ctx.notify.send(StatusLevel::Success, &format!("WW-CORE:{}", ctx.active_plugin_id), "Reverification", NotifScope::Entire, 1500);
    }
}

macro_rules! keys{
    ($(($k:expr, $d:expr)),* $(,)?) => {
        vec![$(KeybindMeta { key: $k.to_string(), desc: $d.to_string() }),*]
    };
}

impl XAllPlugin for WallwatchPlugin {
    fn identity(&self) -> PluginMetadata {
        PluginMetadata {
            name: "wallwatch",
            desc: "Theme lab - an interactive theme and color palette editor.",
            class: "VisualManager",
        }
    }

    fn config(&mut self, config: &PluginDef) -> Result<(), String> {
        let de = CfgDeserializer::new(&config.options);
        let defaults = WallwatchSettings::default();
        self.settings = WallwatchSettings{
            theme: de.get_optional::<ThemeSettings>("theme")?.unwrap_or(defaults.theme),
            border_type: de.get_optional::<String>("border_type")?.unwrap_or(defaults.border_type)
        };
        self.keybindings = config.keybindings.clone();
        let home = std::env::var("HOME").unwrap_or_default();
        let cache_dir = Self::home_expand("~/.cache/wallwatch/wallcache");
        let registry = cache_dir.join("registry.json");

        let manager = WallwatchMgr::new(cache_dir.to_str().unwrap_or_default());
        if let Ok(content) = std::fs::read_to_string(&registry){
            manager.load_cache_state(&content);
        }else{
            eprintln!("[WW ERR] Couldn't find registry at: {:?}", registry);
        }
        self.state = Some(WallwatchState{manager, has_fetched: false});
        self.key_map = config.keybindings.iter().map(|kb| (kb.key.clone(), kb.action.clone())).collect();
        Ok(())
    }

    fn render(&mut self, frame: &mut Frame, working_area: Rect, ctx: &mut XAllContext){
        let [main_area, palette_area] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Percentage(20)
            ]).areas(working_area);

        if let Some(ref mut st) = self.state{
            if !st.has_fetched{
                st.manager.name_fetch();
                st.has_fetched = true;
            }
        }

        self.render_palette(frame, palette_area, ctx);
        self.render_main(frame, main_area, ctx);

        self.editor.is_open = ctx.state.get("wallwatch", "editor_open") == 1;
        if self.editor.is_open{
            let area = centered_rect(75,75,working_area);
            if let Some(ref st) = self.state{
                self.editor.render_editor(frame, area, ctx, &st.manager);
            }
        }
    }

    fn health(&self) ->Vec<DiagnosticPair> {
        let mut diagnostics = Vec::new();
        if !Path::new("/usr/bin/wallwatch").exists(){
            diagnostics.push(DiagnosticPair{
                is_error: false,
                issue: "Wallwatch utility binary `/usr/bin/wallwatch` absent.".to_string(),
                fix: "Consider installing the wallwatch package dependency using github (/daymail/wallwatch) via cloning. Or ignore.".to_string()
            });
        }
        if !Self::home_expand("~/.cache/wallwatch/wallcache/registry.json").exists(){
            diagnostics.push(DiagnosticPair{
                is_error: true,
                issue: "registry.json file absent. API color name-calls wont work.".to_string(),
                fix: "Consider processing atleast one wallpaper if this is the only error here. Otherwise, install wallwatch for this to work".to_string()
            });
        }
        if !Self::home_expand("~/.local/state/scheme.json").exists(){
            diagnostics.push(DiagnosticPair{
                is_error: false,
                issue: "Scheme.json file does not exist or Write to file failed.".to_string(),
                fix: "Create and populate ~/.local/state/scheme.json.".to_string()
            });
        }
        diagnostics
    }

    fn help(&self) -> Vec<String> {
        let content = include_str!("docs.md");
        content.lines().map(String::from).collect()
    }

    fn keybinds(&self) -> Vec<KeybindMeta> {
        self.keybindings.iter().map(|bind|{
            let context_desc = bind.desc.clone().unwrap_or_else(|| format!("Triggers raw engine action: {}", bind.action));
            KeybindMeta{
                key: bind.key.clone(),
                desc: format!("[Mode: {}] {}", bind.mode, context_desc)
            }
        }).collect()
    }
    fn query_autocomp(&self, input: &str) -> Vec<AutocompleteItem>{
        let mut items = Vec::new();
        let state = self.state.as_ref().map(|s| s.manager.get_state());
        if input.is_empty() || input == "w" || input == "t"{
            if input.is_empty(){
                items.push(AutocompleteItem{
                    display:"w/ Search wallpaper-registry".to_string(),
                    insert_text: "/w/".to_string(),
                    icon: "󰋩"
                });
                items.push(AutocompleteItem{
                    display: "t/ Search through kitty conf theme files".to_string(),
                    insert_text: "/t/".to_string(),
                    icon: "󰏘"
                });
            }
            return items;
        }

        if input.starts_with("w/"){
            let pattern = input.strip_prefix("w/").unwrap_or("");
            if let Some(st) = state{
                for(key, wall) in st.items{
                    let display = format!("w/{} ({})", wall.relative_path, wall.color_name.unwrap_or_else(|| "none".to_string()));
                    if display.to_lowercase().contains(&pattern){
                        items.push(AutocompleteItem{
                            display,
                            insert_text: format!("/w/{}", wall.relative_path),
                            icon: "󰸉"
                        });
                    }
                }
            }
        }else if input.starts_with("t/"){
            let pattern = input.strip_prefix("t/").unwrap_or("");
            let themes = vec!["vibrant", "gruvbox_dark", "dracula", "tokyo_night", "solarized"];
            for theme in themes{
                if theme.to_lowercase().contains(&pattern.to_lowercase()){
                    items.push(AutocompleteItem{
                        display: format!("t/{} (thm)", theme),
                        insert_text: format!("/t/{}", theme),
                        icon: "󰏘"
                    });
                }
            }
        }
        items
    }

    fn register_commands(&mut self, ctx: &mut XAllContext){
        let p_id = ctx.plugin_reg_names.get("wallwatch").cloned().unwrap_or(0);
        let toplevel_dirs = Arc::clone(&self.toplevel_dirs);
        let mgr_opt = self.state.as_ref().map(|s| s.manager.clone());
        ctx.cli.command_add("new", "Process a new image. :new <path>", p_id, move |c, args|{
            let path = match args.get(0){
                Some(p) => p.to_string(),
                None =>{
                    c.notify.send(StatusLevel::Error, "WW", "Missing path argument", NotifScope::Exclusive(p_id), 2500);
                    return;
                }
            };
            let expanded = Self::home_expand(&path);
            if !expanded.is_dir(){
                c.notify.send(StatusLevel::Error, "WW", "Provided path is not a valid directory", NotifScope::Exclusive(p_id), 2500);
                return;
            }
            {
                let mut dirs = toplevel_dirs.lock().unwrap();
                if !dirs.contains(&expanded){
                    dirs.push(expanded.clone());
                }
            }

            if let Some(ref mgr) = mgr_opt{
                mgr.register_toplevel_dir(expanded);
                c.notify.send(StatusLevel::Success, "WW", "Directory index processing started", NotifScope::Exclusive(p_id), 1500);
            }else{
                c.notify.send(StatusLevel::Error, "WW", "Manager runtime state missing", NotifScope::Exclusive(p_id), 2500);
            }
        });
        ctx.cli.command_add("editor", "Open palette editor", p_id, move |c, _|{
            toggle_editor_state(c);
        });
        if let Some(bind) = self.keybindings.iter().find(|kb| kb.action == "edit"){
            ctx.key.bind_add(&bind.key, "Toggle Editor", p_id, |c|{
                toggle_editor_state(c);
            });
        }else{
            ctx.key.bind_add("e", "Toggle Editor(fallback)", p_id, |c|{
                toggle_editor_state(c);
            });
        }
    }

    fn handle_keys(&mut self, key: KeyEvent, ctx: &mut XAllContext) -> bool{
        if self.editor.is_open{
            if self.editor.handle_editor_key_events(key, ctx){
                return true;
            }
        }
        false
    }
}

fn toggle_editor_state(c: &mut XAllContext){
    let current = c.state.get("wallwatch", "editor_open");
    let next = if current == 1 {0}else{1};
    c.state.set("wallwatch", "editor_open", next);
}


//NOTE: Drawers
impl WallwatchPlugin{
    fn render_palette(&mut self, frame: &mut Frame, area: Rect, ctx: &mut XAllContext){
        let p_id = ctx.active_plugin_id;
        let theme = ctx.theme.current();
        let [name, info, scheme]= Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(5),
                Constraint::Fill(1)
            ]).areas(area);
        frame.render_widget(Block::bordered().border_type(self.settings.border_type()), name);
        frame.render_widget(Block::bordered(), info);
        frame.render_widget(Block::bordered(), scheme);
    }
    fn render_main(&mut self, frame: &mut Frame, area: Rect, ctx: &mut XAllContext){
        frame.render_widget(Block::bordered().border_type(self.settings.border_type()), area);
    }
}

//NOTE: Helpers
impl WallwatchPlugin{
    fn home_expand<P: AsRef<Path>>(path: P) -> PathBuf{
        let path_str = path.as_ref().to_string_lossy();
        if path_str.starts_with('~'){
            let home = std::env::var("HOME").unwrap_or_else(|_| "home/user".to_string());
            PathBuf::from(path_str.replacen('~', &home, 1))
        }else{
            path.as_ref().to_path_buf()
        }
    }
    pub fn wallwatch(&self, args: Vec<&str>){
        let bin = "/usr/bin/wallwatch";
        let args_owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        tokio::spawn(async move{
            let _ = tokio::process::Command::new(bin).args(args_owned).status().await;
        });
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
