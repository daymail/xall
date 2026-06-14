use crate::{
    core::{cli::CliApi, effect::PluginEffect, event::XEvent, id::{PluginMetadata, XId}, key::KeyApi, notify::{NotifScope, NotifyApi}, state::StateApi, theme::ThemeApi},
    traits::{AutocompleteItem, InputMode, PluginAction, XAllPlugin},
};
use crossterm::event::{KeyEvent, KeyCode, KeyModifiers};

pub struct AutocmpState{
    pub matches: Vec<AutocompleteItem>,
    pub selected_idx: usize,
    pub is_active: bool
}

pub struct XAllContext{
    pub id: XId,
    pub cli: CliApi,
    pub key: KeyApi,
    pub effects: Vec<PluginEffect>,
    pub event_tx: tokio::sync::mpsc::Sender<crate::core::event::XEvent>,
    pub state: StateApi,
    pub notify: NotifyApi,
    pub theme: ThemeApi,
    pub input_mode: InputMode,
    pub active_plugin_id: u16,
    pub input_buffer: String,
    pub plugin_reg_names: std::collections::HashMap<String, u16>,
    pub autocomplete: AutocmpState,
    pub is_fullscreen: bool
}

impl XAllContext{
      pub fn new() -> Self{
        let mut id_api = XId::new();
        id_api.registry.insert(0, PluginMetadata{
            name: "Xall",
            desc: "XAll main System-Core",
            class: "SystemCore"
        });
        let(dummy, _) = tokio::sync::mpsc::channel(1);
        Self{
            id: id_api,
            key: KeyApi::new(),
            state: StateApi::new(),
            cli: CliApi::new(),
            event_tx: dummy,
            effects: Vec::new(),
            notify: NotifyApi::new(),
            theme: ThemeApi::new(),
            input_mode: InputMode::Normal,
            active_plugin_id: 0,
            input_buffer: String::new(),
            plugin_reg_names: std::collections::HashMap::new(),
            autocomplete: AutocmpState{
                matches: Vec::new(),
                selected_idx: 0,
                is_active: false
            },
            is_fullscreen: false
        }
    }

    pub fn handle_key_input(&mut self, key: KeyEvent, active_plugin: Option<&Box<dyn XAllPlugin>>)->PluginAction{
        match self.input_mode{
            InputMode::Normal => self.route_normal_keys(key),
            InputMode::Interface => self.route_interface_keys(key, active_plugin)
        }
    }

    fn route_normal_keys(&mut self, key: KeyEvent) -> PluginAction{
        match key.code{
            KeyCode::Char('q') => PluginAction::Quit,
            KeyCode::Char(':')=>{
                self.input_mode = InputMode::Interface;
                self.input_buffer.push(':');
                self.update_autocomplete(None);
                PluginAction::None
            }
            KeyCode::Char('/') =>{
                self.input_mode = InputMode::Interface;
                self.input_buffer.push('/');
                self.update_autocomplete(None);
                PluginAction::None
            }
            _ =>{
                let shrt = self.serialize_keyevent(key);
                if let Some(mut binding) = self.key.bindings.remove(&shrt){
                    if binding.plugin_id == 0 || binding.plugin_id == self.active_plugin_id{
                        (binding.callback)(self);
                    }
                    self.key.bindings.insert(shrt, binding);
                }
                PluginAction::None
            }
        }
    }

    fn route_interface_keys(&mut self, key: KeyEvent, active_plugin: Option<&Box<dyn XAllPlugin>>) -> PluginAction{
        match key.code{
            KeyCode::Esc =>{
                self.input_buffer.clear();
                self.input_mode = InputMode::Normal;
                self.autocomplete.is_active = false;
                self.autocomplete.matches.clear();
                self.autocomplete.selected_idx = 0;
            }
            KeyCode::Char(c) =>{
                self.input_buffer.push(c);
                self.update_autocomplete(active_plugin);
            }
            KeyCode::Backspace =>{
                self.input_buffer.pop();
                if self.input_buffer.is_empty(){
                    self.input_mode = InputMode::Normal;
                }else{
                    self.update_autocomplete(active_plugin);
                }
            }
            KeyCode::Tab =>{
                if self.autocomplete.is_active && !self.autocomplete.matches.is_empty(){
                    let selected = &self.autocomplete.matches[self.autocomplete.selected_idx];
                    self.input_buffer = selected.insert_text.clone();
                    self.update_autocomplete(active_plugin);
                }
            }
            KeyCode::Up =>{
                if self.autocomplete.is_active && !self.autocomplete.matches.is_empty(){
                    self.autocomplete.selected_idx = self.autocomplete.selected_idx.checked_sub(1).unwrap_or(self.autocomplete.matches.len() -1);
                }
            }
            KeyCode::Down =>{
                if self.autocomplete.is_active && !self.autocomplete.matches.is_empty(){
                    self.autocomplete.selected_idx = (self.autocomplete.selected_idx + 1) % self.autocomplete.matches.len();
                }
            }
            KeyCode::Enter =>{
                let raw_cwd = self.input_buffer.clone();
                let trimmed = raw_cwd.trim_start_matches(':');
                let token = trimmed.split_whitespace().next().unwrap_or("");

                if token == "health" || token == "checkhealth" || token == "keybinds" || token == "help" || token == "loglist"{
                    self.input_mode = InputMode::Normal;
                    return PluginAction::None;
                }
                self.input_buffer.clear();
                self.input_mode = InputMode::Normal;
                self.autocomplete.is_active = false;
                self.autocomplete.matches.clear();
                self.autocomplete.selected_idx = 0;
                if raw_cwd == ":q"{
                    return PluginAction::Quit;
                }
                self.dispach_cli_action(&raw_cwd);
            }
            _ => {}
        }
        PluginAction::None
    }

    pub fn update_autocomplete(&mut self, active_plugin: Option<&Box<dyn XAllPlugin>>){
        self.autocomplete.matches.clear();
        if self.input_buffer.is_empty(){
            self.autocomplete.is_active = false;
            return;
        }

        let first_char = self.input_buffer.chars().next().unwrap();
        if first_char == ':'{
            let search = self.input_buffer[1..].to_lowercase();
            let possibilities = vec![
                ("health", "Get plugin health info.(success/warn/err)"),
                ("checkhealth", "Check general health. All plugins"),
                ("keybinds", "view keybinds mapping"),
                ("help", "Read plugin documentation"),
                ("loglist", "Summary plugin health info"),
                ("q", "Kill")
            ];

            for(name, desc) in possibilities{
                if name.to_lowercase().contains(&search){
                    self.autocomplete.matches.push(AutocompleteItem{
                        display: format!("{:<14} | {}", name, desc),
                        insert_text: format!(":{}", name),
                        icon: ""
                    });
                }
            }
            let namespaces = if self.active_plugin_id == 0{
                vec![0]
            }else{
                vec![0, self.active_plugin_id]
            };
            for p_id in namespaces{
                if let Some(cmd_map) = self.cli.commands.get(&p_id){
                    for(name, cmd) in cmd_map{
                        if name.to_lowercase().contains(&search){
                            self.autocomplete.matches.push(AutocompleteItem{
                                display: format!("{:<14} | {}", name, cmd.description),
                                insert_text: format!(":{}", name),
                                icon: ""
                            });
                        }
                    }
                }
            }
        }else if first_char == '/'{
            if let Some(plugin) = active_plugin{
                let search = &self.input_buffer[1..];
                let plugin_items = plugin.query_autocomp(search);
                for item in plugin_items{
                    if item.insert_text.to_lowercase().contains(&search.to_lowercase()){
                        self.autocomplete.matches.push(item);
                    }
                }
            }
        }
        if self.autocomplete.matches.is_empty(){
            self.autocomplete.is_active = false;
            self.autocomplete.selected_idx = 0;
        }else{
            self.autocomplete.is_active = true;
            if self.autocomplete.selected_idx >= self.autocomplete.matches.len(){
                self.autocomplete.selected_idx = 0;
            }
        }
    }

    pub fn dispach_cli_action(&mut self, command: &str){
        let input = command.trim_start_matches(':');
        let mut parts = input.split_whitespace();

        if let Some(cmd_name) = parts.next(){
            let args: Vec<&str> = parts.collect();
            let p_id = self.active_plugin_id;
            let mut cmd = self.cli.commands.get_mut(&p_id).and_then(|map| map.remove(cmd_name)).or_else(|| self.cli.commands.get_mut(&0).and_then(|map| map.remove(cmd_name)));
            if let Some(mut cmd_obj) = cmd{
                (cmd_obj.callback)(self, &args);
                self.cli.commands.get_mut(&cmd_obj.plugin_id).unwrap().insert(cmd_name.to_string(), cmd_obj);
            }else{
                self.notify.send(crate::core::notify::StatusLevel::Error, "CMD", "Command not found", NotifScope::Entire, 2500);
            }
        }
    }

    fn serialize_keyevent(&self, key: KeyEvent) -> String{
        let mut tokens = Vec::new();
        if key.modifiers.contains(KeyModifiers::CONTROL){tokens.push("Ctrl");}
        if key.modifiers.contains(KeyModifiers::SHIFT){tokens.push("Shift");}
        match key.code{
            KeyCode::Char(c) => tokens.push(Box::leak(c.to_string().into_boxed_str())),
            KeyCode::Up => tokens.push("Up"),
            KeyCode::Down => tokens.push("Down"),
            KeyCode::Enter => tokens.push("Enter"),
            KeyCode::Tab => tokens.push("Tab"),
            _ => tokens.push("Unknown")
        }
        tokens.join("-")
    }


    pub fn get_plugin_id(&self, name: &str)->Option<u16>{
        self.plugin_reg_names.get(&name.to_lowercase()).cloned()
    }
}
