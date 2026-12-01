#[derive(Debug, PartialEq)]
pub enum TokenContent {
    Newline,
    Unknown,
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub line: usize,
    pub column: usize,
    pub content: TokenContent,
}

pub struct Lexer<'a> {
    text: &'a str,
    pos: usize,
    line: usize,
    column: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text: text,
            pos: 0,
            line: 1,
            column: 1,
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let line = self.line;
        let column = self.column;
        let c = self.text[self.pos..].chars().next()?;
        if c == '\n' {
            self.pos += c.len_utf8();
            self.line += 1;
            self.column = 1;
            Some(Token {line, column, content: TokenContent::Newline})
        } else {
            self.pos += c.len_utf8();
            self.column += 1;
            Some(Token {line, column, content: TokenContent::Unknown})
        }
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

    #[test]
    fn verilog_lex_newline_test() {
        let text = "\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        let expects: Vec<Token> = vec![
            Token { line: 1, column: 1, content: TokenContent::Newline },
        ];
        assert_eq!(tokens, expects);
    }

    #[test]
    fn verilog_lex_2_newline_test() {
        let text = "\n\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        let expects: Vec<Token> = vec![
            Token { line: 1, column: 1, content: TokenContent::Newline },
            Token { line: 2, column: 1, content: TokenContent::Newline },
        ];
        assert_eq!(tokens, expects);
    }

    #[test]
    fn verilog_lex_3_newline_test() {
        let text = "\n\n\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        let expects: Vec<Token> = vec![
            Token { line: 1, column: 1, content: TokenContent::Newline },
            Token { line: 2, column: 1, content: TokenContent::Newline },
            Token { line: 3, column: 1, content: TokenContent::Newline },
        ];
        assert_eq!(tokens, expects);
    }
}
