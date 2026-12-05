#[derive(Debug, Clone, PartialEq)]
pub enum TokenContent {
    Newline,
    EscapedNewline,
    Space(String),
    OnelineComment(String),
    BlockComment(String),
    Unknown,
    UnfinishedEscape,
    UnfinishedBlockComment,
}

#[derive(Debug, Clone, PartialEq)]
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
                Some(c) if c == '*' => {
                    self.pos += c.len_utf8();
                    self.column += 1;
                    let mut s = String::new();
                    let mut nc1 = chars.next();
                    let mut nc2 = chars.next();
                    loop {
                        match (nc1, nc2) {
                            (Some(c1), Some(c2)) if c1 == '*' && c2 == '/' => {
                                self.pos += c1.len_utf8() + c2.len_utf8();
                                self.column += 2;
                                break;
                            }
                            (Some(c1), _) if c1 == '\n' => {
                                s.push(c1);
                                self.pos += c1.len_utf8();
                                self.line += 1;
                                self.column = 1;
                                nc1 = nc2;
                                nc2 = chars.next();
                            }
                            (Some(c1), _) => {
                                s.push(c1);
                                self.pos += c1.len_utf8();
                                self.column += 1;
                                nc1 = nc2;
                                nc2 = chars.next();
                            }
                            (None, _) => {
                                break;
                            }
                        }
                    }
                    if let None = nc1 {
                        Some(Token::new(
                            line,
                            column,
                            TokenContent::UnfinishedBlockComment,
                        ))
                    } else {
                        Some(Token::new(line, column, TokenContent::BlockComment(s)))
                    }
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
    use TokenContent::*;

    fn test_lex(text: &str, expects: impl IntoIterator<Item = (usize, usize, TokenContent)>) {
        let tokens: Vec<Token> = Lexer::new(text).collect();
        let expects: Vec<_> = expects
            .into_iter()
            .map(|(line, column, content)| Token::new(line, column, content))
            .collect();

        let diverge = tokens
            .iter()
            .zip(expects.iter())
            .position(|(a, b)| a != b)
            .unwrap_or(tokens.len().min(expects.len()));

        assert!(
            diverge == tokens.len() && diverge == expects.len(),
            "tokens diverge at index {}\n  got:    {:?}\n  expect: {:?}\n  lengths: got {}, expect {}",
            diverge,
            tokens.get(diverge),
            expects.get(diverge),
            tokens.len(),
            expects.len(),
        );
    }

    #[test]
    fn lex_null() {
        test_lex("", []);
    }

    #[test]
    fn lex_newline() {
        test_lex("\n", [(1, 1, Newline)]);
    }

    #[test]
    fn lex_newline_2() {
        test_lex("\n\n", [(1, 1, Newline), (2, 1, Newline)]);
    }

    #[test]
    fn lex_newline_3() {
        test_lex(
            "\n\n\n",
            [(1, 1, Newline), (2, 1, Newline), (3, 1, Newline)],
        );
    }

    #[test]
    fn lex_escaped_newline() {
        test_lex("\\\n", [(1, 1, EscapedNewline)]);
    }

    #[test]
    fn lex_escaped_newline_2() {
        test_lex("\\\n\\\n", [(1, 1, EscapedNewline), (2, 1, EscapedNewline)]);
    }

    #[test]
    fn lex_escaped_newline_3() {
        test_lex(
            "\\\n\\\n\\\n",
            [
                (1, 1, EscapedNewline),
                (2, 1, EscapedNewline),
                (3, 1, EscapedNewline),
            ],
        );
    }

    #[test]
    fn lex_newline_mix_escaped_newline() {
        test_lex(
            "\n\\\n\n",
            [(1, 1, Newline), (2, 1, EscapedNewline), (3, 1, Newline)],
        );
    }

    #[test]
    fn lex_escaped_newline_mix_newline() {
        test_lex(
            "\\\n\n\\\n",
            [
                (1, 1, EscapedNewline),
                (2, 1, Newline),
                (3, 1, EscapedNewline),
            ],
        );
    }

    #[test]
    fn lex_space() {
        test_lex(" \t", [(1, 1, Space(" \t".into()))]);
    }

    #[test]
    fn lex_space_newline_escaped_newline() {
        test_lex(
            " \t \n    \\\n\t\t\t",
            [
                (1, 1, Space(" \t ".into())),
                (1, 4, Newline),
                (2, 1, Space("    ".into())),
                (2, 5, EscapedNewline),
                (3, 1, Space("\t\t\t".into())),
            ],
        );
    }

    #[test]
    fn lex_oneline_comment() {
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
        test_lex(
            text,
            [
                (1, 1, OnelineComment(" test for oneline comments".into())),
                (1, 29, Newline),
                (2, 1, OnelineComment("".into())),
                (2, 3, Newline),
                (3, 1, Space("    ".into())),
                (3, 5, OnelineComment(" comment in line".into())),
                (3, 23, Newline),
                (4, 1, Space("    ".into())),
                (4, 5, EscapedNewline),
                (5, 1, Space("    ".into())),
                (5, 5, OnelineComment(" comment in macro".into())),
                (5, 24, EscapedNewline),
                (6, 1, Space("    ".into())),
                (6, 5, OnelineComment("".into())),
                (6, 7, EscapedNewline),
                (7, 1, Newline),
                (8, 1, OnelineComment(" comment finished by EOF".into())),
            ],
        );
    }

    #[test]
    fn lex_block_comment() {
        let text = concat![
            "/* test for block comments */\n",
            "/**/// side by side\n",
            "    /* this has two\n",
            "    lines****/\\\n",
            "    // no nested /* comments */\n",
            "    /* no nested // comments */\n",
            "    /* no nested /* comments */\n",
            "    /* also no \\\n",
            "  **///\n",
            "/* unfinished block comment",
            "/* end",
        ];
        test_lex(
            text,
            [
                (1, 1, BlockComment(" test for block comments ".into())),
                (1, 30, Newline),
                (2, 1, BlockComment("".into())),
                (2, 5, OnelineComment(" side by side".into())),
                (2, 20, Newline),
                (3, 1, Space("    ".into())),
                (3, 5, BlockComment(" this has two\n    lines***".into())),
                (4, 15, EscapedNewline),
                (5, 1, Space("    ".into())),
                (5, 5, OnelineComment(" no nested /* comments */".into())),
                (5, 32, Newline),
                (6, 1, Space("    ".into())),
                (6, 5, BlockComment(" no nested // comments ".into())),
                (6, 32, Newline),
                (7, 1, Space("    ".into())),
                (7, 5, BlockComment(" no nested /* comments ".into())),
                (7, 32, Newline),
                (8, 1, Space("    ".into())),
                (8, 5, BlockComment(" also no \\\n  *".into())),
                (9, 6, OnelineComment("".into())),
                (9, 8, Newline),
                (10, 1, UnfinishedBlockComment),
            ],
        );
    }

    #[test]
    fn lex_unfinished_escape() {
        test_lex("\\", [(1, 1, UnfinishedEscape)]);
    }
}
