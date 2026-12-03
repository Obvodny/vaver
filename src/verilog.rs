#[derive(Debug, PartialEq)]
pub enum TokenContent {
    Newline,
    PseudoNewline,
    Space(String),
    Unknown,
    UnfinishedEscape,
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub line: usize,
    pub column: usize,
    pub content: TokenContent,
}

impl Token {
    pub const fn new(line: usize, column: usize, content: TokenContent) -> Self {
        Self {
            line,
            column,
            content,
        }
    }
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

        let mut chars = self.text[self.pos..].chars();

        let c = chars.next()?;
        self.pos += c.len_utf8();
        self.column += 1;

        if c == '\n' {
            self.line += 1;
            self.column = 1;
            Some(Token::new(line, column, TokenContent::Newline))
        } else if c == '\\' {
            match chars.next() {
                Some(c) if c == '\n' => {
                    self.pos += c.len_utf8();
                    self.line += 1;
                    self.column = 1;
                    Some(Token::new(line, column, TokenContent::PseudoNewline))
                }
                Some(_) => {
                    self.pos += c.len_utf8();
                    self.column += 1;
                    Some(Token::new(line, column, TokenContent::Unknown))
                }
                None => Some(Token::new(line, column, TokenContent::UnfinishedEscape)),
            }
        } else if c.is_whitespace() && c != '\n' {
            let mut s = String::new();
            s.push(c);
            loop {
                match chars.next() {
                    Some(c) if c.is_whitespace() && c != '\n' => {
                        self.pos += c.len_utf8();
                        self.column += 1;
                        s.push(c);
                    }
                    _ => {
                        break;
                    }
                }
            }
            Some(Token::new(line, column, TokenContent::Space(s)))
        } else {
            Some(Token::new(line, column, TokenContent::Unknown))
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
        assert_eq!(tokens, vec![Token::new(1, 1, TokenContent::Newline)]);
    }

    #[test]
    fn verilog_lex_2_newline_test() {
        let text = "\n\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![
                Token::new(1, 1, TokenContent::Newline),
                Token::new(2, 1, TokenContent::Newline),
            ],
        );
    }

    #[test]
    fn verilog_lex_3_newline_test() {
        let text = "\n\n\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![
                Token::new(1, 1, TokenContent::Newline),
                Token::new(2, 1, TokenContent::Newline),
                Token::new(3, 1, TokenContent::Newline),
            ],
        );
    }

    #[test]
    fn verilog_lex_pseudo_newline_test() {
        let text = "\\\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(tokens, vec![Token::new(1, 1, TokenContent::PseudoNewline)]);
    }

    #[test]
    fn verilog_lex_2_pseudo_newline_test() {
        let text = "\\\n\\\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![
                Token::new(1, 1, TokenContent::PseudoNewline),
                Token::new(2, 1, TokenContent::PseudoNewline),
            ],
        );
    }

    #[test]
    fn verilog_lex_3_pseudo_newline_test() {
        let text = "\\\n\\\n\\\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![
                Token::new(1, 1, TokenContent::PseudoNewline),
                Token::new(2, 1, TokenContent::PseudoNewline),
                Token::new(3, 1, TokenContent::PseudoNewline),
            ],
        );
    }

    #[test]
    fn verilog_lex_newline_mix_pseudo_newline_test() {
        let text = "\n\\\n\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![
                Token::new(1, 1, TokenContent::Newline),
                Token::new(2, 1, TokenContent::PseudoNewline),
                Token::new(3, 1, TokenContent::Newline),
            ],
        );
    }

    #[test]
    fn verilog_lex_pseudo_newline_mix_newline_test() {
        let text = "\\\n\n\\\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![
                Token::new(1, 1, TokenContent::PseudoNewline),
                Token::new(2, 1, TokenContent::Newline),
                Token::new(3, 1, TokenContent::PseudoNewline),
            ],
        );
    }

    #[test]
    fn verilog_lex_space_test() {
        let text = " \t";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![Token::new(1, 1, TokenContent::Space(" \t".to_string())),],
        )
    }

    #[test]
    fn verilog_lex_space_newline_pseudo_neline_test() {
        let text = " \t \n    \\\n\t\t\t";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![
                Token::new(1, 1, TokenContent::Space(" \t ".to_string())),
                Token::new(1, 4, TokenContent::Newline),
                Token::new(2, 1, TokenContent::Space("    ".to_string())),
                Token::new(2, 5, TokenContent::PseudoNewline),
                Token::new(3, 1, TokenContent::Space("\t\t\t".to_string())),
            ],
        )
    }

    #[test]
    fn verilog_lex_unfinished_escape() {
        let text = "\\";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![Token::new(1, 1, TokenContent::UnfinishedEscape)],
        )
    }
}
