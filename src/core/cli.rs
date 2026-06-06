use std::collections::HashMap;
use crate::core::{context::XAllContext, notify::NotifyApi, state::StateApi};

pub enum InterfaceReq{
    Cli(String),
    Query(String),
    None
}

pub struct CliCommand{
    pub description: String,
    pub plugin_id: u16,
    pub callback: Box<dyn FnMut(&mut XAllContext, &[&str])>
}

pub struct CliApi{
    pub commands: HashMap<u16, HashMap<String, CliCommand>>,
}

impl CliApi{
    pub fn new()-> Self{
        Self{commands: HashMap::new()}
    }

    pub fn command_add<F>(&mut self, name: &str, description: &str, plugin_id: u16, callback: F) where F: FnMut(&mut XAllContext, &[&str]) + 'static{
        self.commands.entry(plugin_id).or_insert_with(HashMap::new).insert(name.to_string(), CliCommand{
            plugin_id,
            description: description.to_string(),
            callback: Box::new(callback)
        });
    }

}
