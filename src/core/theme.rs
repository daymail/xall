use crate::config::CONFIG;
use ratatui::style::Color;
use serde_json::Value;
use std::{collections::HashMap, fs, path::PathBuf};

#[derive(Clone)]
pub enum ThemeCase{
    Wallpaper,
    KittyConf(String),
    User(String)
}

pub struct ThemeManager{
    pub theme: Theme
}

impl ThemeManager{
    pub fn new(initial_case: ThemeCase) -> Self{
        Self{theme: Theme::from_case(initial_case)}
    }
    pub fn update_case(&mut self, new_case: ThemeCase){
        self.theme = Theme::from_case(new_case)
    }
    pub fn refresh(&mut self){
        self.theme.theme_refresh();
    }
}

pub struct ThemeApi{
    pub theme_manager: ThemeManager
}

impl ThemeApi{
    pub fn new()->Self{
        Self{
            theme_manager: ThemeManager::new(ThemeCase::Wallpaper)
        }
    }
    pub fn current(&self)-> &Theme{
        &self.theme_manager.theme
    }
}

pub struct Theme {
    pub current_case: ThemeCase, //only for theme compatibility purposes.
    pub bg: Color,
    pub fg: Color,
    pub surface: Color,
    pub border_inactive: Color,
    pub border_active: Color,
    pub primary: Color,
    pub secondary: Color,
    pub text: Color,
    pub dim: Color,
    pub highlight: Color,
    pub selection: Color,
    pub brand: Color,
    pub error: Color,
    pub success: Color,
}

impl Theme{
    pub fn from_case(case: ThemeCase) -> Self{
        let mut theme = match &case{
            ThemeCase::Wallpaper => Self::from_json(CONFIG.scheme_path.clone()),
            ThemeCase::User(name) => {
                let filename = format!("{}.conf", name);
                Self::from_user(CONFIG.theme_folder.join(filename))
            }
            ThemeCase::KittyConf(name) => {
                Self::from_kitty(&name)
            }
        };
        theme.current_case = case;
        theme
    }

    pub fn from_user(path: PathBuf) -> Self{
        let content = fs::read_to_string(path).unwrap_or_default();
        let mut key_vals = HashMap::new();
        for line in content.lines(){
            let line = line.trim();
            if line.is_empty() || line.starts_with('#'){continue;}
            let parts : Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                key_vals.insert(parts[0].to_string(), parts[1].to_string());
            }
        }
        let get = |key: &str, fallback: &str| -> Color{
            key_vals.get(key).map(|h| Self::parse_hex(h)).unwrap_or_else(|| Self::parse_hex(fallback))
        };
        Self{
            current_case: ThemeCase::Wallpaper,
            bg: get("background", "#0D1925"),
            fg: get("foreground", "#D9E5F1"),
            surface: get("inactive_tab_background", "#0A141E"),
            border_inactive: get("inactive_tab_background", "#0A141E"),
            border_active: get("color4", "#797978"),
            primary: get("color4", "#7979B8"),
            secondary: get("color6", "#79B8B8"),
            text: get("foreground", "#D9E5F1"),
            dim: get("color8", "#252525"),
            highlight: get("active_tab_background", "#D9E6F2"),
            selection: get("selection_background", "#D9E6F2"),
            brand: get("color5", "#B879B8"),
            error: get("color1", "#B87979"),
            success: get("color2", "#79B879")
        }
    }
    pub fn from_json(path: PathBuf) -> Self{
        let content = fs::read_to_string(path).unwrap_or_default();
        let json: Value = serde_json::from_str(&content).unwrap_or(Value::Null);
        let colors = if json.is_array(){
            &json[0]["colors"]
        }else{
            &json["colors"]
        };

        let get = |key: &str, fallback_hex: &str| -> Color{
            colors[key].as_str().map(|h| Self::parse_hex(h)).unwrap_or_else(|| Self::parse_hex(fallback_hex))
        };

        Self{
            current_case: ThemeCase::Wallpaper,
            bg: get("background", "#0D141B"),
            fg: get("onSurface", "#DCE3EE"),
            surface: get("surfaceContainer", "#192028"),
            border_inactive: get("outlineVariant", "#3F4853"),
            border_active: get("primary", "#9BCAFF"),
            primary: get("primary", "#9BCAFF"),
            secondary: get("secondary", "#B8C6EA"),
            text: get("onSurfaceVariant", "#BEC7D5"),
            dim: get("outline", "#89919E"),
            highlight: get("primaryContainer", "#004A7A"),
            selection: get("surfaceVariant", "#3F4853"),
            brand: get("brand", "#A0CBF4"),
            error: get("error", "#FBB3BC"),
            success: get("success", "#67DBB3"),
        }
    }

    pub fn from_kitty(theme_name: &str) -> Self{
        let home = std::env::var("HOME").unwrap_or_default();
        let kitty_cache = std::path::PathBuf::from(format!("{}/.cache/kitty", home));
        let zip_path = kitty_cache.join("kitty-themes.zip");
        if !zip_path.exists(){
            let _ = fs::create_dir_all(&kitty_cache);
            let url = "https://github.com/kovidgoyal/kitty-themes/archive/refs/heads/master.zip";
            if let Ok(response) = reqwest::blocking::get(url){
                if let Ok(bytes) = response.bytes(){
                    let _ = fs::write(&zip_path, bytes);
                }
            }
        }
        let mut key_vals = HashMap::new();
        if let Ok(file) = fs::File::open(&zip_path){
            if let Ok(mut archive) = zip::ZipArchive::new(file){
                let target = format!("kitty-themes-master/themes/{}.conf", theme_name);
                if let Ok(mut zip_file) = archive.by_name(&target){
                    use std::io::Read;
                    let mut content = String::new();
                    if zip_file.read_to_string(&mut content).is_ok(){
                        for line in content.lines(){
                            let line = line.trim();
                            if line.is_empty() || line.starts_with('#'){continue;}
                            let parts: Vec<&str> = line.split_whitespace().collect();
                            if parts.len() >= 2{
                                key_vals.insert(parts[0].to_string(), parts[1].to_string());
                            }
                        }
                    }
                }
            }
        }
        let get = |key: &str, fallback: &str| -> Color{
            key_vals.get(key).map(|h| Self::parse_hex(h)).unwrap_or_else(|| Self::parse_hex(fallback))
        };
        Self{
            current_case: ThemeCase::Wallpaper,
            bg: get("background", "#0D1925"),
            fg: get("foreground", "#D9E5F1"),
            border_active: get("color4", "#7979B8"),
            primary: get("color4", "#7979B8"),
            secondary: get("color6", "#79B8B8"),
            text: get("foreground", "#D9E5F1"),
            dim: get("color8", "#252525"),
            brand: get("color5", "#B879B8"),
            error: get("color1", "#B87979"),
            success: get("color2", "#79B879"),
            highlight: get("active_tab_background", "#D9E6F2"),
            selection: get("selection_background", "#D9E6F2"),
            surface: get("inactive_tab_background", "#0A141E"),
            border_inactive: get("inactive_tab_background", "#0A141E"),
        }
    }

    fn parse_hex(hex: &str) ->Color{
        let hex = hex.trim_start_matches('#');
        if let Ok(rgb) = u32::from_str_radix(hex, 16){
            Color::Rgb(
                ((rgb >> 16) & 0xFF) as u8,
                ((rgb >> 8) & 0xFF) as u8,
                (rgb & 0xFF) as u8
            )
        }else{
            Color::Reset
        }
    }

    pub fn theme_refresh(&mut self){
        let updated = match &self.current_case{
            ThemeCase::Wallpaper => {
                Self::from_json(CONFIG.scheme_path.clone())
            }
            ThemeCase::User(name) => {
                let filename = format!("{}.conf", name);
                Self::from_user(CONFIG.theme_folder.join(filename))
            }
            ThemeCase::KittyConf(name) => {
                Self::from_kitty(name)
            }
        };
        let saved_case = self.current_case.clone();
        *self = updated;
        self.current_case = saved_case;
    }
}

pub trait ColorExt{
    fn adjust_tone(&self, tone: f32)-> Self;
}

impl ColorExt for Color{
    fn adjust_tone(&self, tone: f32)-> Self {
        let target_tone = tone.clamp(0.0, 1.0);
        match self{
            Color::Rgb(r,g,b) =>{
                let (h,s,_) = rgb_hsl(*r,*g,*b);
                let (r, g, b) = hsl_rgb(h, s, target_tone);
                Color::Rgb(r, g, b)
            }
            _ => *self
        }
    }
}

fn rgb_hsl(r:u8, g:u8, b:u8)->(f32, f32, f32){
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);

    let mut h = 0.0;
    let mut s = 0.0;
    let l = (max + min)/2.0;

    if max != min{
        let d = max - min;
        s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
        if max == r{
            h = (g - b) / d + (if g < b { 6.0 } else { 0.0 });
        }else if max == g{
            h = (b-r)/d + 2.0;
        }else if max == b{
            h = (r - g)/d + 4.0;
        }
        h /= 6.0;
    }
    (h,s,l)
}

fn hsl_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8){
    fn hue_rgb(p:  f32, q: f32, mut t: f32)->f32{
        if t < 0.0 { t += 1.0; }
        if t > 1.0 { t -= 1.0; }
        if t < 1.0 / 6.0 { return p + (q - p) * 6.0 * t; }
        if t < 1.0 / 2.0 { return q; }
        if t < 2.0 / 3.0 { return p + (q - p) * (2.0 / 3.0 - t) * 6.0; }
        p
    }

    if s == 0.0{
        let val = (l * 255.0).round() as u8;
        return(val, val, val);
    }

    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;

    let r = hue_rgb(p, q, h + 1.0 / 3.0);
    let g = hue_rgb(p, q, h);
    let b = hue_rgb(p, q, h - 1.0 / 3.0);
    (
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8
    )
}
