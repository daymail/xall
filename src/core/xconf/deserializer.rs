use std::collections::HashMap;
use super::ast::XLValue;

pub trait ExtractOption: Sized{
    fn extract(value: &XLValue) -> Result<Self, String>;
}

impl ExtractOption for String{
    fn extract(value: &XLValue) -> Result<Self, String> {
        match value{
            XLValue::Str(s) => Ok(s.clone()),
            XLValue::Ident(s) => Ok(s.clone()),
            _ => Err("[DES] Expected string or identifier literal".to_string())
        }
    }
}

impl ExtractOption for i64{
    fn extract(value: &XLValue) -> Result<Self, String> {
        match value{
            XLValue::Num(n) => Ok(*n),
            _ => Err("[DES] Expected integer value".to_string())
        }
    }
}

impl ExtractOption for bool{
    fn extract(value: &XLValue) -> Result<Self, String> {
        match value{
            XLValue::Bool(b) => Ok(*b),
            _ => Err("[DES] Expected boolean".to_string())
        }
    }
}

impl<T: ExtractOption> ExtractOption for Vec<T>{
    fn extract(value: &XLValue) -> Result<Self, String> {
        match value{
            XLValue::Array(a) =>{
                a.iter().map(|v| T::extract(v)).collect()
            }
            _ => Err("[DES] Expected array collection".to_string())
        }
    }
}

impl<T: ExtractOption> ExtractOption for HashMap<String, T>{
    fn extract(value: &XLValue) -> Result<Self, String> {
        match value{
            XLValue::Table(t) =>{
                let mut map = HashMap::new();
                for(k, v) in t{
                    map.insert(k.clone(), T::extract(v)?);
                }
                Ok(map)
            }
            _ => Err("[DES] Expected table block mapping".to_string())
        }
    }
}

pub struct CfgDeserializer<'a>{
    src_map: &'a HashMap<String, XLValue>
}

impl<'a> CfgDeserializer<'a>{
    pub fn new(map: &'a HashMap<String, XLValue>) -> Self{
        Self{src_map: map}
    }

    pub fn get<T: ExtractOption>(&self, key: &str) -> Result<T, String>{
        let clean_key = key.strip_prefix(':').unwrap_or(key);
        let val = self.src_map.get(clean_key).ok_or_else(|| format!("Missing required config attribute ':{}'", clean_key))?;
        T::extract(val).map_err(|e| format!("Failed to extract field ':{}': {}", clean_key, e))
    }

    pub fn get_optional<T: ExtractOption>(&self, key: &str) -> Result<Option<T>, String>{
        let clean_key = key.strip_prefix(':').unwrap_or(key);
        match self.src_map.get(clean_key){
            Some(val) => T::extract(val).map(Some),
            None => Ok(None)
        }
    }
}
