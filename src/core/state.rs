use std::collections::HashMap;

pub struct StateApi{
    pub store: HashMap<String, usize>,
}

impl StateApi{
    pub fn new()-> Self{
        Self{store: HashMap::new()}
    }

    pub fn get(&self, plugin_id: &'static str, key: &str)-> usize{
        self.store.get(&format!("{}:{}", plugin_id, key)).cloned().unwrap_or(0)
    }

    pub fn set(&mut self, plugin_id: &'static str, key: &str, val: usize){
        self.store.insert(format!("{}:{}", plugin_id, key), val);
    }
}
