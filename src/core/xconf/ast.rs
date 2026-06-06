use std::collections::HashMap;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum XLValue{
    Str(String),
    Num(i64),
    Bool(bool),
    Ident(String),
    Array(Vec<XLValue>),
    Table(HashMap<String, XLValue>)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PluginDef{ //entire plugin file definition parts
    pub gh_url: String,
    pub options: HashMap<String, XLValue>,
    pub keybindings: Vec<XmKeybind>
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct XmKeybind{ //x-mode-keybind conf
    pub key: String,
    pub mode: String,
    pub action: String,
    pub desc: Option<String>
}
