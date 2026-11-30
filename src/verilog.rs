#[derive(Debug, PartialEq)]
pub enum TokenContent {
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub line: usize,
    pub collumn: usize,
    pub content: TokenContent,
}

pub struct Lexer<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text: text,
            pos: 0,
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        return None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verilog_lex_null_test() {
        let text = "";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(tokens, vec![]);
    }
}
