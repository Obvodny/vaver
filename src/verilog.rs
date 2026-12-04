#[derive(Debug, PartialEq)]
pub enum TokenContent {
    Newline,
    EscapedNewline,
    Space(String),
    OnelineComment(String),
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
                    Some(Token::new(line, column, TokenContent::EscapedNewline))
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
        } else if c == '/' {
            match chars.next() {
                Some(c) if c == '/' => {
                    self.pos += c.len_utf8();
                    self.column += 1;
                    let mut s = String::new();
                    let mut nc1 = chars.next();
                    let mut nc2 = chars.next();
                    loop {
                        match (nc1, nc2) {
                            (Some(c1), _) if c1 == '\n' => {
                                break;
                            }
                            (Some(c1), Some(c2)) if c1 == '\\' && c2 == '\n' => {
                                break;
                            }
                            (Some(c1), _) => {
                                self.pos += c1.len_utf8();
                                self.column += 1;
                                s.push(c1);
                                nc1 = nc2;
                                nc2 = chars.next();
                            }
                            (None, _) => {
                                break;
                            }
                        }
                    }
                    Some(Token::new(line, column, TokenContent::OnelineComment(s)))
                }
                _ => Some(Token::new(line, column, TokenContent::Unknown)),
            }
        } else {
            Some(Token::new(line, column, TokenContent::Unknown))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std;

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
        assert_eq!(tokens, vec![Token::new(1, 1, TokenContent::EscapedNewline)]);
    }

    #[test]
    fn verilog_lex_2_pseudo_newline_test() {
        let text = "\\\n\\\n";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![
                Token::new(1, 1, TokenContent::EscapedNewline),
                Token::new(2, 1, TokenContent::EscapedNewline),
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
                Token::new(1, 1, TokenContent::EscapedNewline),
                Token::new(2, 1, TokenContent::EscapedNewline),
                Token::new(3, 1, TokenContent::EscapedNewline),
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
                Token::new(2, 1, TokenContent::EscapedNewline),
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
                Token::new(1, 1, TokenContent::EscapedNewline),
                Token::new(2, 1, TokenContent::Newline),
                Token::new(3, 1, TokenContent::EscapedNewline),
            ],
        );
    }

    #[test]
    fn verilog_lex_space_test() {
        let text = " \t";
        let tokens: Vec<Token> = Lexer::new(text).collect();
        assert_eq!(
            tokens,
            vec![Token::new(1, 1, TokenContent::Space(" \t".to_string()))],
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
                Token::new(2, 5, TokenContent::EscapedNewline),
                Token::new(3, 1, TokenContent::Space("\t\t\t".to_string())),
            ],
        )
    }

    #[test]
    fn verilog_lex_oneline_comment() {
        let text = concat![
            "// test for oneline comments\n",
            "//\n",
            "    // comment in line\n",
            "    \\\n",
            "    // comment in macro\\\n",
            "    //\\\n",
            "\n",
            "// comment finished by EOF"
        ];
        let tokens: Vec<Token> = Lexer::new(text).collect();
        let expect = vec![
            Token::new(
                1,
                1,
                TokenContent::OnelineComment(" test for oneline comments".to_string()),
            ),
            Token::new(1, 29, TokenContent::Newline),
            Token::new(2, 1, TokenContent::OnelineComment("".to_string())),
            Token::new(2, 3, TokenContent::Newline),
            Token::new(3, 1, TokenContent::Space("    ".to_string())),
            Token::new(
                3,
                5,
                TokenContent::OnelineComment(" comment in line".to_string()),
            ),
            Token::new(3, 23, TokenContent::Newline),
            Token::new(4, 1, TokenContent::Space("    ".to_string())),
            Token::new(4, 5, TokenContent::EscapedNewline),
            Token::new(5, 1, TokenContent::Space("    ".to_string())),
            Token::new(
                5,
                5,
                TokenContent::OnelineComment(" comment in macro".to_string()),
            ),
            Token::new(5, 24, TokenContent::EscapedNewline),
            Token::new(6, 1, TokenContent::Space("    ".to_string())),
            Token::new(6, 5, TokenContent::OnelineComment("".to_string())),
            Token::new(6, 7, TokenContent::EscapedNewline),
            Token::new(7, 1, TokenContent::Newline),
            Token::new(
                8,
                1,
                TokenContent::OnelineComment(" comment finished by EOF".to_string()),
            ),
        ];
        let min = std::cmp::min(tokens.len(), expect.len());
        for i in 0..min {
            assert_eq!(tokens[i], expect[i])
        }
        assert_eq!(tokens.len(), expect.len())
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
