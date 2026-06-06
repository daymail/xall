use ratatui::widgets::BorderType;

use crate::core::xconf::{
    ast::{XLValue},
    deserializer::{CfgDeserializer, ExtractOption}
};

#[derive(Debug)]
pub struct WallwatchSettings{
    pub theme: ThemeSettings,
    pub border_type: String
}

impl Default for WallwatchSettings{
    fn default() -> Self {
        Self{
            theme: ThemeSettings::default(),
            border_type: "none".to_string()
        }
    }
}

impl WallwatchSettings{
    pub fn border_type(&self) -> BorderType{
        match self.border_type.to_lowercase().as_str(){
            "rounded" => BorderType::Rounded,
            "double" => BorderType::Double,
            "thick" => BorderType::Thick,
            "quad_out" => BorderType::QuadrantOutside,
            "quad_in" => BorderType::QuadrantInside,
            "plain" => BorderType::Plain,
            _ => BorderType::Plain
        }
    }
    pub fn has_borders(&self) -> bool{
        self.border_type.to_lowercase() != "none"
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThemeSettings{
    pub auto: bool,
    pub case: String,
    pub source: String
}

impl Default for ThemeSettings{
    fn default() -> Self {
        Self{
            auto: true,
            case: "wallpaper".to_string(),
            source: "~/.local/share/wallpapers".to_string()
        }
    }
}

impl ExtractOption for ThemeSettings{
    fn extract(value: &XLValue) -> Result<Self, String> {
        match value{
            XLValue::Table(inner_map) =>{
                let de = CfgDeserializer::new(inner_map);
                Ok(ThemeSettings{
                    auto: de.get::<bool>("auto")?,
                    case: de.get::<String>("case")?,
                    source: de.get::<String>("source")?
                })
            }
            _ => Err("[DES] Expected a nested theme config table".to_string())
        }
    }
}
