#[derive(Debug, Clone, PartialEq)]
pub enum Token<'a>{
    PluginKw, OptsKw, KeysKw,
    Equals,
    LBrace, RBrace,
    Comma,
    StrLiteral(&'a str), NumLiteral(i64), BoolLiteral(bool),
    Identifier(&'a str)
}

#[derive(Debug, Clone)]
pub struct XLLexer<'a>{
    input: &'a str,
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    byte_idx: usize
}

impl<'a> XLLexer<'a>{
    pub fn new(input: &'a str)->Self{
        Self{
            input, chars: input.chars().peekable(),byte_idx: 0
        }
    }

    fn advance(&mut self)-> Option<char>{
        if let Some(c) = self.chars.next(){
            self.byte_idx += c.len_utf8();
            Some(c)
        }else{None}
    }

    fn peek(&mut self)-> Option<&char>{
        self.chars.peek()
    }

    fn skip_irrelevant(&mut self){ //comments and whitespaces
        while let Some(&c) = self.peek(){
            if c.is_whitespace(){
                self.advance();
            }else if c == '#'{
                while let Some(nc) = self.advance(){
                    if nc == '\n'{break;}
                }
            }else{break;}
        }
    }
}

impl<'a> Iterator for XLLexer<'a>{
    type Item = Token<'a>;
    fn next(&mut self) -> Option<Self::Item>{
        self.skip_irrelevant();
        let c = self.advance()?;

        match c{
            '=' => Some(Token::Equals),
            '{' => Some(Token::LBrace),
            '}' => Some(Token::RBrace),
            ',' => Some(Token::Comma),
            '"' =>{
                let start = self.byte_idx;
                while let Some(&nc) = self.peek(){
                    if nc == '"'{
                        let token_str = &self.input[start..self.byte_idx];
                        self.advance();
                        return Some(Token::StrLiteral(token_str));
                    }
                    self.advance();
                }
                None
            }

            _ if c.is_numeric() =>{
                let start = self.byte_idx - c.len_utf8();
                while let Some(&nc) = self.peek(){
                    if nc.is_numeric(){
                        self.advance();
                    }else {break;}
                }
                let num_str = &self.input[start..self.byte_idx];
                num_str.parse::<i64>().ok().map(Token::NumLiteral)
            }

            _ if c.is_alphabetic() || c == '_' || c == '-' || c == '>' || c == '~' || c == '/' =>{
                let start = self.byte_idx - c.len_utf8();
                while let Some(&nc) = self.peek(){
                    if nc.is_alphabetic() || nc == '_' || nc == '-' || nc == '.' || nc == '/' || nc == '~' || nc == '>'{
                        self.advance();
                    }else {break;}
                }

                let slice = &self.input[start..self.byte_idx];
                match slice{
                    "plug" => Some(Token::PluginKw),
                    "opts" => Some(Token::OptsKw),
                    "keys" => Some(Token::KeysKw),
                    "true" => Some(Token::BoolLiteral(true)),
                    "false" => Some(Token::BoolLiteral(false)),
                    _ => Some(Token::Identifier(slice))
                }
            }
            _ => None
        }
    }
}



#[cfg(test)]
mod test{
    use super::*;

    #[test]
    fn test_dsl_lexer(){
        let source = r#"
            plugin = "foo/foo_plugin"
            opts = { theme = "auto" }
        "#;

        let tokens: Vec<Token> = XLLexer::new(source).collect();
        assert_eq!(tokens[0], Token::PluginKw);
        assert_eq!(tokens[2], Token::StrLiteral("foo/foo_plugin"));
        assert_eq!(tokens[5], Token::LBrace);
        assert_eq!(tokens[6], Token::Identifier("theme"));
        assert_eq!(tokens[7], Token::Equals);
        assert_eq!(tokens[8], Token::StrLiteral("auto"));
        assert_eq!(tokens[9], Token::RBrace);
    }
}
