use std::{collections::HashMap, path::PathBuf, sync::{Arc, Mutex}};
use serde::{Deserialize, Serialize};
use ratatui::style::Color;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ColorNameCache(HashMap<String, String>);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallScheme{
    pub colors: HashMap<String, String>,
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub hash: String,
    #[serde(default)]
    pub theme: String,
    #[serde(default)]
    pub variant: String
}

#[derive(Debug, Clone)]
pub struct RegisteredWalls{
    pub filename: String,
    pub relative_path: String,
    pub seed_hex: String,
    pub color_name: Option<String>
}

#[derive(Debug, Clone, Default)]
pub struct ColorRegistryState{
    pub items: HashMap<String, RegisteredWalls>,
    pub schemes: Vec<WallScheme>,
    pub current_hash: String,
    pub is_dark: bool,
    pub variant: String
}

#[derive(Deserialize, Debug)]
struct WallCache {
    state: Option<RegistryStateDef>,
    wallpapers: HashMap<String, CacheWall>,
}

#[derive(Deserialize, Debug)]
struct RegistryStateDef{
    current_hash: String,
    is_dark: bool,
    variant: String
}

#[derive(Deserialize, Debug)]
struct CacheWall{
    filename: String,
    relative_path: String,
    seed_argb: String
}

#[derive(Deserialize, Debug)]
struct ColorApi{
    name: ColorName
}

#[derive(Deserialize, Debug)]
struct ColorName{
    value: String
}

#[derive(Debug, Clone)]
pub struct WallwatchMgr{
    state: Arc<Mutex<ColorRegistryState>>,
    color_cache_path: PathBuf,
    scheme_json_path: PathBuf
}

impl WallwatchMgr{
    pub fn new(cfg_dir: &str) -> Self{
        let mut path = PathBuf::from(cfg_dir);
        let mut color_path = path.clone();
        color_path.push("color_names.json");

        let home = std::env::var("HOME").unwrap_or_else(|_| "home/user".to_string());
        let scheme_path = PathBuf::from(home).join(".local/state/scheme.json");
        let mgr = Self{
            state: Arc::new(Mutex::new(ColorRegistryState::default())),
            color_cache_path: color_path,
            scheme_json_path: scheme_path
        };
        let active_schemes = mgr.load_schemes();
        mgr.state.lock().unwrap().schemes = active_schemes;
        mgr
    }

    pub fn get_state(&self) -> ColorRegistryState{
        self.state.lock().unwrap().clone()
    }

    pub fn load_schemes(&self) -> Vec<WallScheme>{
        if !self.scheme_json_path.exists(){
            return Vec::new();
        }
        if let Ok(content) = std::fs::read_to_string(&self.scheme_json_path){
            if let Ok(schemes) = serde_json::from_str::<Vec<WallScheme>>(&content){
                return schemes;
            }
            if let Ok(scheme) = serde_json::from_str::<WallScheme>(&content){
                return vec![scheme];
            }
        }
        Vec::new()
    }


    pub fn parse_hex(hex: &str) -> Color {
        let hex = hex.trim_start_matches('#');
        if let Ok(rgb) = u32::from_str_radix(hex, 16) {
            Color::Rgb(
                ((rgb >> 16) & 0xFF) as u8,
                ((rgb >> 8) & 0xFF) as u8,
                (rgb & 0xFF) as u8,
            )
        } else {
            Color::Reset
        }
    }

    pub fn name_lookup(&self, hex: &str) -> String{
        let clean = hex.trim_start_matches('#').to_lowercase();
        let cache = self.load_color_cache();
        cache.0.get(&clean).cloned().unwrap_or_else(|| "Unknown".to_string())
    }

    pub fn load_cache_state(&self, registry_json: &str){
        let parsed: WallCache = match serde_json::from_str(registry_json){
            Ok(data) => data,
            Err(_) => return
        };

        let color_cache = self.load_color_cache();
        let mut lock = self.state.lock().unwrap();

        for(key, wall) in parsed.wallpapers{
            let raw_hex = wall.seed_argb.trim_start_matches("0x").trim_start_matches("0X");
            let clean_hex = if raw_hex.len() == 8 {raw_hex.get(2..).unwrap_or("ffffff")} else {raw_hex}.to_lowercase();

            let color_name = color_cache.0.get(&clean_hex).cloned();
            lock.items.insert(key, RegisteredWalls{
                filename: wall.filename,
                relative_path: wall.relative_path,
                seed_hex: clean_hex,
                color_name
            });
        }
    }

    pub fn register_toplevel_dir(&self, dir: PathBuf){
        let state_handle = Arc::clone(&self.state);
        tokio::spawn(async move{
            let mut dirs = vec![dir.clone()];
            let extensions = ["jpg", "jpeg", "png", "webp", "mp4", "mkv", "gif"];
            while let Some(current_dir) = dirs.pop(){
                if let Ok(entries) = std::fs::read_dir(current_dir){
                    for entry in entries.flatten(){
                        let path = entry.path();
                        if path.is_dir(){
                            dirs.push(path);
                        }else if path.is_file(){
                            if let Some(ext) = path.extension().and_then(|e| e.to_str()){
                                if extensions.contains(&ext.to_lowercase().as_str()){
                                    let filename = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                                    let relative_path = path.strip_prefix(&dir).unwrap_or(&path).to_string_lossy().to_string();
                                    let key = path.to_string_lossy().to_string();

                                    let mut lock = state_handle.lock().unwrap();
                                    lock.items.entry(key).or_insert(RegisteredWalls{
                                        filename,
                                        relative_path,
                                        seed_hex: "ffffff".to_string(),
                                        color_name: None
                                    });
                                }
                            }
                        }
                    }
                }
            }
        });
    }

    pub fn name_fetch(&self){
        let state_handle = Arc::clone(&self.state);
        let cache_path = self.color_cache_path.clone();
        tokio::spawn(async move{
            let client = reqwest::Client::new();
            let mut color_cache = Self::load_cache_from_path(&cache_path);
            let mut needs_save = false;

            let keys_to_fetch: Vec<(String, String)> = {
                let lock = state_handle.lock().unwrap();
                lock.items.iter().filter(|(_, v)| v.color_name.is_none()).map(|(k, v)| (k.clone(), v.seed_hex.clone())).collect()
            };

            for(key, hex) in keys_to_fetch{
                let url = format!("https://www.thecolorapi.com/id?hex={}", hex);
                if let Ok(res) = client.get(&url).send().await{
                    if let Ok(data) = res.json::<ColorApi>().await{
                        let name = data.name.value;
                        color_cache.0.insert(hex, name.clone());
                        needs_save = true;
                        let mut lock = state_handle.lock().unwrap();
                        if let Some(item) = lock.items.get_mut(&key){
                            item.color_name = Some(name);
                        }
                    }
                }
                tokio::time::sleep(tokio::time::Duration::from_millis(120)).await;
            }
            if needs_save{
                if let Ok(json) = serde_json::to_string(&color_cache){
                    let _ = std::fs::write(cache_path, json);
                }
            }
        });
    }

    fn load_color_cache(&self) -> ColorNameCache{
        Self::load_cache_from_path(&self.color_cache_path)
    }

    fn load_cache_from_path(path: &PathBuf) -> ColorNameCache{
        std::fs::read_to_string(path).ok().and_then(|c| serde_json::from_str(&c).ok()).unwrap_or_default()
    }
}
