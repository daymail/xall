use crate::core::{context::XAllContext, id::PluginMetadata, xconf::ast::PluginDef};
use ratatui::{Frame, layout::Rect};

pub enum InputMode{
    Normal,
    Interface
}

pub enum PluginAction{
    None,
    Quit
}

#[derive(Debug, Clone)]
pub struct DiagnosticPair{
    pub issue: String,
    pub fix: String,
    pub is_error: bool
}

#[derive(Debug, Clone)]
pub struct KeybindMeta{
    pub key: String,
    pub desc: String
}

#[derive(Debug, Clone)]
pub struct AutocompleteItem{
    pub display: String,
    pub insert_text: String,
    pub icon: &'static str
}

pub trait XAllPlugin{ //super plugin trait for all root.rs filest
    fn identity(&self) -> PluginMetadata;
    fn config(&mut self, _config: &PluginDef) -> Result<(), String>{
        Ok(())
    }
    fn render(&mut self, frame: &mut Frame, working_area: Rect, ctx: &mut XAllContext);
    fn health(&self) ->Vec<DiagnosticPair>{Vec::new()}
    fn keybinds(&self) -> Vec<KeybindMeta>{Vec::new()}
    fn help_docs(&self) -> Vec<String>{ vec!["No manuals registered for this plugin".to_string()] }
    fn query_autocomp(&self, _input: &str) -> Vec<AutocompleteItem> {Vec::new()}
    fn register_commands(&mut self, _ctx: &mut XAllContext){}
}
