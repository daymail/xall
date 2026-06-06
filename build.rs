use std::fs;
use std::path::Path;

fn main(){
    let plugins_dir = Path::new("src/plugins");
    let dest_path = Path::new("src/core/generated_plugins.rs");

    println!("cargo:rerun-if-changed=src/plugins");

    let mut mods_tokens = String::new();
    let mut register_tokens = String::new();

    if let Ok(entries) = fs::read_dir(plugins_dir){
        for entry in entries.flatten(){
            let path = entry.path();
            if path.is_dir(){
                if let Some(dir_name) = path.file_name().and_then(|s| s.to_str()){
                    if path.join("root.rs").exists(){
                        mods_tokens.push_str(&format!(
                            "#[path = \"../plugins/{}/root.rs\"]\npub mod {}_plugin;\n", 
                            dir_name, dir_name
                        ));
                        let mut chars = dir_name.chars();
                        let struct_name = match chars.next(){
                            Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                            None => dir_name.to_string()
                        };
                        register_tokens.push_str(&format!(
                            "    let p = Box::new(crate::core::generated_plugins::{}_plugin::{}Plugin::new());\n\
                                let n_key = crate::traits::XAllPlugin::identity(&*p).name.to_string();
                                map.insert(n_key, p as Box<dyn crate::traits::XAllPlugin>);\n", 
                            dir_name, struct_name));
                    }
                }
            }
        }
    }

    let generated_code = format!(
        "// Automatically generated code by build.rs. Do not modify manually.\n\n\
        {}\n\n\
        pub fn load_all_plugins(map: &mut std::collections::HashMap<String, Box<dyn crate::traits::XAllPlugin>>) {{\n\
        {}\n\
        }}\n",
        mods_tokens, register_tokens
    );
    fs::write(dest_path, generated_code).unwrap();
}
