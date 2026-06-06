use std::{collections::HashMap, path::PathBuf, sync::{Arc, Mutex}};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ColorNameCache(HashMap<String, String>);

#[derive(Debug, Clone)]
pub struct RegisteredWalls{
    pub filename: String,
    pub relative_path: String,
    pub seed_hex: String,
    pub color_name: Option<String>
}

#[derive(Debug, Clone, Default)]
pub struct ColorRegistryState{
    pub items: HashMap<String, RegisteredWalls>
}

#[derive(Deserialize, Debug)]
struct WallCache{
    wallpapers: HashMap<String, CacheWall>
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

#[derive(Debug)]
pub struct WallwatchMgr{
    state: Arc<Mutex<ColorRegistryState>>,
    color_cache_path: PathBuf
}

impl WallwatchMgr{
    pub fn new(cfg_dir: &str) -> Self{
        let mut path = PathBuf::from(cfg_dir);
        path.push("color_names.json");
        Self{
            state: Arc::new(Mutex::new(ColorRegistryState::default())),
            color_cache_path: path
        }
    }

    pub fn get_state(&self) -> ColorRegistryState{
        self.state.lock().unwrap().clone()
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
