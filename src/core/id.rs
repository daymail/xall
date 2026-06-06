use std::collections::HashMap;
pub struct PluginMetadata{
    pub name: &'static str,
    pub desc: &'static str,
    pub class: &'static str
}

pub struct XId{
    pub registry: HashMap<u16, PluginMetadata>
}

impl XId{
    pub fn new()-> Self{ Self{registry: HashMap::new()} }
    pub fn name(&self, plugin_id: u16)-> &'static str{ self.registry.get(&plugin_id).map(|m| m.name).unwrap_or("XId: Unknown OP task") }
    pub fn desc(&self, plugin_id: u16)-> &'static str{ self.registry.get(&plugin_id).map(|m| m.desc).unwrap_or("No descriptive data available") }
    pub fn class(&self, plugin_id: u16)-> &'static str{ self.registry.get(&plugin_id).map(|m| m.class).unwrap_or("Main XALL core!") }
}
