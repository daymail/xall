use std::collections::HashMap;
use super::{lexer::{Token, XLLexer}, ast::{PluginDef, XLValue, XmKeybind}};

pub struct XLPluginParser<'a>{
    lexer: std::iter::Peekable<XLLexer<'a>>,
}

impl<'a> XLPluginParser<'a>{
    pub fn new(lexer: XLLexer<'a>) ->Self{
        Self{lexer: lexer.peekable()}
    }

    pub fn parse_definition(&mut self) -> Result<PluginDef, String>{
        let mut p_define = PluginDef::default();
        let mut plugin_declared = false;

        while let Some(token) =  self.lexer.next(){
            match token{
                Token::PluginKw =>{
                    self.expect(Token::Equals)?;
                    if let Some(Token::StrLiteral(url)) = self.lexer.next(){
                        p_define.gh_url = url.to_string();
                        plugin_declared = true;
                    }else{
                        return Err("Expected string literal. 'gh-repo' path after 'plug ='".to_string());
                    }
                }
                Token::OptsKw =>{
                    self.expect(Token::Equals)?;
                    p_define.options = self.parse_table()?;
                }
                Token::KeysKw => {
                    self.expect(Token::Equals)?;
                    p_define.keybindings = self.parse_keys_block()?;
                }
                _ => return Err(format!("Unexpected top-level expression element: {:?}", token))
            }
        }

        if !plugin_declared{
            return Err("Config Error: Missing required 'plug = \"owner/repo\"' statement".to_string())
        }
        Ok(p_define)
    }

    fn parse_table(&mut self) -> Result<HashMap<String, XLValue>, String>{
        self.expect(Token::LBrace)?;
        let mut table = HashMap::new();

        while let Some(token) = self.lexer.peek(){
            if token == &Token::RBrace{
                self.lexer.next();
                return Ok(table);
            }
            if let Some(Token::Identifier(key)) = self.lexer.next(){
                self.expect(Token::Equals)?;
                let val = self.parse_value_expr()?;
                table.insert(key.to_string(), val);

                if self.lexer.peek() == Some(&Token::Comma){
                    self.lexer.next();
                }
            }else{
                return Err("Syntax Error: Expected valid identifier key name assignment inside config table block".to_string());
            }
        }
        Err("Syntax Error: Unterminated table context stream block missing closing '}'".to_string())
    }

    fn parse_value_expr(&mut self) -> Result<XLValue, String>{
        match self.lexer.next(){
            Some(Token::StrLiteral(s)) => Ok(XLValue::Str(s.to_string())),
            Some(Token::NumLiteral(n)) => Ok(XLValue::Num(n)),
            Some(Token::BoolLiteral(b)) => Ok(XLValue::Bool(b)),
            Some(Token::Identifier(i)) => Ok(XLValue::Ident(i.to_string())),
            Some(Token::LBrace) => self.parse_brace_block(),
            Some(t) => Err(format!("Invalid expression value: {:?}", t)),
            None => Err("Unexpected EOF reached while processing value initialization".to_string())
        }
    }

    fn parse_brace_block(&mut self) -> Result<XLValue, String>{
        let is_sub_table = match self.lexer.peek(){
            Some(Token::Identifier(_)) =>{
                let mut temp_iter = self.lexer.clone();
                temp_iter.next();
                temp_iter.peek() == Some(&Token::Equals)
            }
            _ => false
        };

        if is_sub_table{
            let mut sub_table = HashMap::new();
            while let Some(token) = self.lexer.peek(){
                if token == &Token::RBrace{
                    self.lexer.next();
                    return Ok(XLValue::Table(sub_table));
                }
                if let Some(Token::Identifier(key)) = self.lexer.next(){
                    self.expect(Token::Equals)?;
                    let val = self.parse_value_expr()?;
                    sub_table.insert(key.to_string(), val);
                    if self.lexer.peek() == Some(&Token::Comma) {self.lexer.next();}
                }
            }
            Err("Unclosed interior table configuration block".to_string())
        }else{
            let mut list = Vec::new();
            while let Some(token) = self.lexer.peek(){
                if token == &Token::RBrace{
                    self.lexer.next();
                    return Ok(XLValue::Array(list));
                }
                let value_item = self.parse_value_expr()?;
                list.push(value_item);
                if self.lexer.peek() == Some(&Token::Comma) {self.lexer.next();}
            }
            Err("Unclosed literal array index vector collection frame".to_string())
        }
    }

    fn parse_keys_block(&mut self) -> Result<Vec<XmKeybind>, String>{
        self.expect(Token::LBrace)?;
        let mut keybindings = Vec::new();

        while let Some(token) = self.lexer.peek(){
            if token == &Token::RBrace{
                self.lexer.next();
                return Ok(keybindings);
            }

            self.expect(Token::LBrace)?;
            let mut bind = XmKeybind::default();

            if let Some(Token::StrLiteral(k)) = self.lexer.next(){
                bind.key = k.to_string();
                self.expect(Token::Comma)?;
            }else{
                return Err("keybindings compilation fail: First argument in binding row array must be a string trigger literal".to_string());
            }

            while let Some(inner_token) = self.lexer.next(){
                match inner_token{
                    Token::Identifier("mode") =>{
                        self.expect(Token::Equals)?;
                        if let Some(Token::StrLiteral(m)) = self.lexer.next() {bind.mode = m.to_string();}
                    }
                    Token::Identifier("action") =>{
                        self.expect(Token::Equals)?;
                        if let Some(Token::StrLiteral(a)) = self.lexer.next() {bind.action = a.to_string();}
                    }
                    Token::Identifier("desc") =>{
                        self.expect(Token::Equals)?;
                        if let Some(Token::StrLiteral(d)) = self.lexer.next() {bind.desc = Some(d.to_string());}
                    }
                    Token::RBrace =>{
                        keybindings.push(bind);
                        break;
                    }
                    Token::Comma => continue,
                    t => return Err(format!("Invalid assignment id keyword token in keybind row: {:?}", t))
                }
            }
            if self.lexer.peek() == Some(&Token::Comma) {self.lexer.next();}
        }
        Err("Unclosed keybind block layer wrapper".to_string())
    }

    pub fn expect(&mut self, xpected: Token) ->Result<(), String>{
        let next_token = self.lexer.next();
        if next_token.as_ref() == Some(&xpected){
            Ok(())
        }else{
            Err(format!("Syntax layout error. Expected token match: {:?}, received tracking token value instead: {:?}", xpected, next_token))
        }
    }
}




#[cfg(test)]
mod tests{
    use super::super::lexer::XLLexer;
    use super::*;

    #[test]
    fn test_xl_parsing(){
        let input = r#"
            plugin = "foo/foo_plugin"
            opts = {
                theme = "auto",
                source = { "config", "~/.config" }
            }
            keys = {
                { "s", mode = "Normal", action = "jump", desc = "Flash selection" }
            }
        "#;

        let lexer = XLLexer::new(input);
        let mut parser = XLPluginParser::new(lexer);
        let p_definition = parser.parse_definition().unwrap();

        assert_eq!(p_definition.gh_url, "foo/foo_plugin");
        assert_eq!(p_definition.keybindings[0].key, "s");
        assert_eq!(p_definition.keybindings[0].mode, "Normal");
        if let Some(XLValue::Array(v)) = p_definition.options.get("source"){
            assert_eq!(v[0], XLValue::Str("config".to_string()));
            assert_eq!(v[1], XLValue::Str("~/.config".to_string()));
        }else{
            panic!("Failed tracking nested config array argument structure maps!")
        }
    }
}
