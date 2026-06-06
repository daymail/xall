use std::collections::HashMap;
use crate::traits::XAllPlugin;

include!("generated_plugins.rs");
pub struct PluginRegistry{
    pub loaded_plugins: HashMap<String, Box<dyn XAllPlugin>>,
    pub active_plugin: Option<String>
}

impl PluginRegistry{
    pub fn new() -> Self{
        let mut registry = Self{
            loaded_plugins: HashMap::new(),
            active_plugin: None
        };
        registry.autoload();
        registry
    }

    fn autoload(&mut self){
        load_all_plugins(&mut self.loaded_plugins);
        if let Some(first_plugin) = self.loaded_plugins.keys().next(){
            self.active_plugin = Some(first_plugin.clone());
        }
    }

    pub fn get_active_mut(&mut self) -> Option<&mut Box<dyn XAllPlugin>> {
        self.active_plugin.as_ref().and_then(|name| self.loaded_plugins.get_mut(name))
    }
}
