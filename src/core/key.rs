use std::collections::HashMap;
use crate::core::context::XAllContext;

pub struct Keybind{
    pub description: String,
    pub plugin_id: u16,
    pub callback: Box<dyn FnMut(&mut XAllContext)>,
}

pub struct KeyApi{
    pub bindings: HashMap<String, Keybind>,
}

impl KeyApi{
    pub fn new() -> Self{
        Self{bindings: HashMap::new()}
    }

    pub fn bind_add<F>(&mut self, key: &str, description: &str, plugin_id: u16, callback: F) where F: FnMut(&mut XAllContext) + 'static,{
        self.bindings.insert(key.to_string(), Keybind{
            description: description.to_string(),
            plugin_id,
            callback: Box::new(callback)
        });
    }
}
