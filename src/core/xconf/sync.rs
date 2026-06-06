use super::{
    ast::{XLValue, PluginDef},
    lexer::XLLexer,
    parser::XLPluginParser
};

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;
use std::process::Command;

pub struct SyncMgr{
    plugin_base_dir: PathBuf
}

impl SyncMgr{
    pub fn new() ->Self{
        let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
        let plugin_base_dir = PathBuf::from(&home).join(".local/share/xall/plugins");
        Self{plugin_base_dir}
    }

    pub fn resolve_verify(&self, plugin_name: &str, user_def: &PluginDef) -> Result<(), String>{
        let target_repo = self.plugin_base_dir.join(plugin_name);

        if !target_repo.exists(){
            self.remote_install(&user_def.gh_url, &target_repo)?; //github install
        }

        let schema_fp = target_repo.join(format!("{}.xl", plugin_name));
        if !schema_fp.exists(){
            return Err(format!("Installed plugin '{}' missing it's schema file (expected: {:?})",plugin_name, schema_fp));
        }

        let mut raw_content = String::new();
        File::open(&schema_fp) .map_err(|e| format!("Unable to open schema file: {}", e))?.read_to_string(&mut raw_content) .map_err(|e| format!("Failed to read schema strinc layout:{}", e))?;

        let lexer = XLLexer::new(&raw_content);
        let mut parser = XLPluginParser::new(lexer);
        let auth_def = parser.parse_definition().map_err(|e| format!("Error in author reference file mapping inside target repository: {}", e))?;
        self.verify_cfg_options(plugin_name, &user_def.options, &auth_def.options)?;

        Ok(())
    }

    pub fn resolve_verify_local(&self, plugin_name: &str, user_def: &PluginDef, local_path: &PathBuf) -> Result<(), String>{
        if !local_path.exists(){
            return Err(format!("Dev path {:?} does not exist", local_path));
        }

        let schema_fp = local_path.join(format!("{}.xl", plugin_name));
        if !schema_fp.exists(){
            let fallback_fp = local_path.join("plugin.xl");
            if !fallback_fp.exists(){
                return Err(format!("Plugin '{}' missing config schema (.xl) file in {:?}", plugin_name, local_path));
            }
        }

        let target_fp = if schema_fp.exists() {schema_fp} else {local_path.join("plugin.xl")};
        let mut raw_content = String::new();
        File::open(&target_fp).map_err(|e| e.to_string())?.read_to_string(&mut raw_content).map_err(|e| e.to_string())?;
        let lexer = XLLexer::new(&raw_content);
        let mut parser = XLPluginParser::new(lexer);
        let auth_def = parser.parse_definition().map_err(|e| format!("Author config parse fail: {}", e))?;
        self.verify_cfg_options(plugin_name, &user_def.options, &auth_def.options)?;
        Ok(())
    }

    fn remote_install(&self, gh_url: &str, path: &PathBuf) -> Result<(), String>{
        if !self.plugin_base_dir.exists(){
            fs::create_dir_all(&self.plugin_base_dir).map_err(|e| format!("Failed allocating global shared plugins directory path: {}", e))?;
        }
        let git_uri = format!("https://github.com/{}", gh_url);
        println!("\x1b[1;32m[XALL SYNC]\x1b[0m Deploying remote repository target from: {}", git_uri);
        let output = Command::new("git")
            .args(["clone", "--depth", "1", &git_uri, &path.to_string_lossy()])
            .output()
            .map_err(|e| format!("Failed executing Git checkout operations sequence: {}", e))?;

        if !output.status.success(){
            let error_log = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Network failure installing plugin target blocks: {}", error_log.trim()));
        }
        Ok(())
    }

    fn verify_cfg_options(&self, plugin_name: &str, usr_opts: &HashMap<String, XLValue>, author_opts: &HashMap<String, XLValue>) -> Result<(), String>{
        for(key, usr_val) in usr_opts{
            let author_val = author_opts.get(key).ok_or_else(||{
                format!("Config Error: Option attribute ':{}' does not exist for @{}", key, plugin_name)
            })?;
            if !self.check_type_signatures(usr_val, author_val){
                return Err(format!("Type Verification Fail: Passed data for option ':{}' in '@{}' does not exist", key, plugin_name));
            }
        }
        Ok(())
    }

    fn check_type_signatures(&self, usr_val: &XLValue, author_val: &XLValue) -> bool{
        match (usr_val, author_val){
            (XLValue::Str(_), XLValue::Str(_)) => true,
            (XLValue::Num(_), XLValue::Num(_)) => true,
            (XLValue::Bool(_), XLValue::Bool(_)) => true,
            (XLValue::Ident(_), XLValue::Ident(_)) => true,
            (XLValue::Table(_), XLValue::Table(_)) => true,
            (XLValue::Array(u), XLValue::Array(a)) =>{
                if u.is_empty() || a.is_empty() {return true;}
                self.check_type_signatures(&u[0], &a[0])
            }
            _ => false
        }
    }
}
