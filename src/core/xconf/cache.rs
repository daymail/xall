use super::{
    ast::{PluginDef},
    lexer::XLLexer,
    parser::XLPluginParser,
    sync::SyncMgr
};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::collections::HashMap;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct XAllMainConfig{
    pub active_plugins: HashMap<String, PluginDef>
}

pub struct CacheMgr{
    config_dir: PathBuf,
    bin_state: PathBuf,
    sync_mgr: SyncMgr,
    dev_override_path: Option<PathBuf>
}

impl CacheMgr{
    pub fn new() ->Self{
        let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
        let config_dir = PathBuf::from(&home).join(".config/xall");
        let bin_state = PathBuf::from(&home).join(".local/state/xall/compiled_xl.bin");
        let sync_mgr = SyncMgr::new();
        Self{config_dir, bin_state, sync_mgr, dev_override_path: None}
    }

    pub fn dev_override(&mut self, path: &str){
        self.dev_override_path = Some(PathBuf::from(path));
    }

    pub fn load_active_config(&self, force_refresh: bool) -> Result<XAllMainConfig, String>{
        if force_refresh || !self.bin_state.exists() || self.dev_override_path.is_some(){
            return self.compile_and_sync();
        }
        match File::open(&self.bin_state){
            Ok(mut file) =>{
                let mut data_buffer = Vec::new();
                if file.read_to_end(&mut data_buffer).is_ok(){
                    if let Ok(config) = bincode::deserialize::<XAllMainConfig>(&data_buffer){
                        return Ok(config);
                    }
                }
                self.compile_and_sync()
            }
            Err(_) => self.compile_and_sync()
        }
    }

    pub fn compile_and_sync(&self) -> Result<XAllMainConfig, String>{
        self.affirm_base_paths()?;
        let mut main_config = XAllMainConfig::default();

        if let Some(ref dev_dir) = self.dev_override_path{
            let entries = fs::read_dir(dev_dir).map_err(|e| format!("Failed to read plugin-devmake directory: {}", e))?;
            let mut has_xl = false;
            for entry in entries{
                let path = entry.map_err(|e| e.to_string())?.path();
                if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("xl"){
                    let plugin_name = path.file_stem().and_then(|s| s.to_str()).unwrap().to_string();
                    let mut contents = String::new();
                    File::open(&path).map_err(|e| e.to_string())?.read_to_string(&mut contents).map_err(|e| e.to_string())?;

                    let lexer = XLLexer::new(&contents);
                    let mut parser = XLPluginParser::new(lexer);
                    let user_def = parser.parse_definition().map_err(|e| format!("[DV] Parse error in [{}.xl]: {}", plugin_name, e))?;
                    self.sync_mgr.resolve_verify_local(&plugin_name, &user_def, dev_dir)?;
                    main_config.active_plugins.insert(plugin_name, user_def);
                    has_xl = true;
                    break;
                }
            }
            if !has_xl{
                return Err(format!("[DV] -d path has no .xl config schema. Check {:?}", dev_dir));
            }
        }else{
            let entries = fs::read_dir(&self.config_dir).map_err(|e| format!("Failed traching config directory entries: {}", e))?;
            for entry in entries{
                let path = entry.map_err(|e| e.to_string())?.path();
                if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("xl"){
                    let plugin_name = path.file_stem().and_then(|s| s.to_str()).ok_or_else(|| "Invalid filename format".to_string())?.to_string();
                    let mut contents = String::new();
                    File::open(&path)
                        .map_err(|e| format!("Unable to open file {:?}: {}", path, e))?
                        .read_to_string(&mut contents)
                        .map_err(|e| format!("Error decoding text content string: {}", e))?;

                    let lexer = XLLexer::new(&contents);
                    let mut parser = XLPluginParser::new(lexer);
                    let user_def = parser.parse_definition().map_err(|e| format!("Syntax error in -> [{}.xl]: {}", plugin_name, e))?;
                    self.sync_mgr.resolve_verify(&plugin_name, &user_def)?;
                    main_config.active_plugins.insert(plugin_name, user_def);
                }
            }
        }

        let serialized_bytes = bincode::serialize(&main_config).map_err(|e| format!("[Bincode] compilation output failed: {}", e))?;
        let mut file = File::create(&self.bin_state).map_err(|e| format!("Unable to breate binary configuration state container: {}", e))?;
        file.write_all(&serialized_bytes).map_err(|e| format!("Cache disk write cycle interrupted: {}", e))?;
        Ok(main_config)
    }

    fn affirm_base_paths(&self) -> Result<(), String>{
        if !self.config_dir.exists(){
            fs::create_dir_all(&self.config_dir).map_err(|e| e.to_string())?;
        }
        if let Some(state_dir) = self.bin_state.parent(){
            if !state_dir.exists(){
                fs::create_dir_all(state_dir).map_err(|e| e.to_string())?;
            }
        }
        let fallback_check = fs::read_dir(&self.config_dir).map_err(|e| e.to_string())?;
        if fallback_check.count() == 0{
            let default_plugin_file = self.config_dir.join("default.xl");
            let mut file = File::create(default_plugin_file).map_err(|e| e.to_string())?;
            let body = r#"# Default configuration structure from foo.
plug = "foo/foo_plugin"

opts = {
    theme = "auto",
    source = { "config", "~/.config" },
}

keys = {
    { "Tab", mode = "Normal", action = "swap_workspace", desc = "Cycle Workspace Modules" },
}
"#;
            let _ = file.write_all(body.as_bytes()).map_err(|e| e.to_string());
        }
    Ok(())
    }

}
