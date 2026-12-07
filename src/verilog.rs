#[derive(Debug, Copy, Clone, PartialEq)]
pub enum TokenKind {
    Newline,
    EscapedNewline,
    Space,
    OnelineComment,
    BlockComment,
    String,
    Unknown,
    UnfinishedEscape,
    UnfinishedBlockComment,
    UnfinishedString,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

pub struct Lexer<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text: text, pos: 0 }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let start = self.pos;
        let mut chars = self.text[self.pos..].chars();

        let c = chars.next()?;
        let kind = if c == '\n' {
            self.pos += '\n'.len_utf8();
            TokenKind::Newline
        } else if c == '\\' {
            self.pos += c.len_utf8();
            match chars.next() {
                Some(c) if c == '\n' => {
                    self.pos += c.len_utf8();
                    TokenKind::EscapedNewline
                }
                Some(_) => {
                    self.pos += c.len_utf8();
                    TokenKind::Unknown
                }
                None => TokenKind::UnfinishedEscape,
            }
        } else if c.is_whitespace() && c != '\n' {
            self.pos += c.len_utf8();
            loop {
                match chars.next() {
                    Some(c) if c.is_whitespace() && c != '\n' => {
                        self.pos += c.len_utf8();
                    }
                    _ => {
                        break;
                    }
                }
            }
            TokenKind::Space
        } else if c == '/' {
            self.pos += c.len_utf8();
            match chars.next() {
                Some(c) if c == '/' => {
                    self.pos += c.len_utf8();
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
                                nc1 = nc2;
                                nc2 = chars.next();
                            }
                            (None, _) => {
                                break;
                            }
                        }
                    }
                    TokenKind::OnelineComment
                }
                Some(c) if c == '*' => {
                    self.pos += c.len_utf8();
                    let mut nc1 = chars.next();
                    let mut nc2 = chars.next();
                    loop {
                        match (nc1, nc2) {
                            (Some(c1), Some(c2)) if c1 == '*' && c2 == '/' => {
                                self.pos += c1.len_utf8() + c2.len_utf8();
                                break;
                            }
                            (Some(c1), _) if c1 == '\n' => {
                                self.pos += c1.len_utf8();
                                nc1 = nc2;
                                nc2 = chars.next();
                            }
                            (Some(c1), _) => {
                                self.pos += c1.len_utf8();
                                nc1 = nc2;
                                nc2 = chars.next();
                            }
                            (None, _) => {
                                break;
                            }
                        }
                    }
                    if let None = nc1 {
                        TokenKind::UnfinishedBlockComment
                    } else {
                        TokenKind::BlockComment
                    }
                }
                _ => TokenKind::Unknown,
            }
        } else if c == '"' {
            self.pos += c.len_utf8();
            let mut nc1 = chars.next();
            let mut nc2 = chars.next();
            loop {
                match (nc1, nc2) {
                    (Some(c1), Some(c2)) if c1 == '\\' => {
                        self.pos += c1.len_utf8() + c2.len_utf8();
                        nc1 = chars.next();
                        nc2 = chars.next();
                    }
                    (Some(c1), None) if c1 == '\\' => {
                        self.pos += c1.len_utf8();
                        break TokenKind::UnfinishedString;
                    }
                    (Some(c1), _) if c1 == '"' => {
                        self.pos += c1.len_utf8();
                        break TokenKind::String;
                    }
                    (Some(c1), _) => {
                        self.pos += c1.len_utf8();
                        nc1 = nc2;
                        nc2 = chars.next();
                    }
                    (None, _) => {
                        break TokenKind::UnfinishedString;
                    }
                }
            }
        } else {
            self.pos += c.len_utf8();
            TokenKind::Unknown
        };

        let end = self.pos;
        Some(Token { kind, start, end })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TokenKind::*;

    fn test_lex(text: &str, expects: impl IntoIterator<Item = (TokenKind, usize, usize)>) {
        let tokens: Vec<Token> = Lexer::new(text).collect();
        let expects: Vec<_> = expects
            .into_iter()
            .map(|(kind, start, end)| Token { kind, start, end })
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
        test_lex("\n", [(Newline, 0, 1)]);
    }

    #[test]
    fn lex_escaped_newline() {
        test_lex("\\\n", [(EscapedNewline, 0, 2)]);
    }

    #[test]
    fn lex_newline_mix_escaped_newline() {
        test_lex(
            "\n\\\n\n",
            [(Newline, 0, 1), (EscapedNewline, 1, 3), (Newline, 3, 4)],
        );
    }

    #[test]
    fn lex_escaped_newline_mix_newline() {
        test_lex(
            "\\\n\n\\\n",
            [
                (EscapedNewline, 0, 2),
                (Newline, 2, 3),
                (EscapedNewline, 3, 5),
            ],
        );
    }

    #[test]
    fn lex_space() {
        test_lex(" \t", [(Space, 0, 2)]);
    }

    #[test]
    fn lex_space_newline_escaped_newline() {
        test_lex(
            " \t \n    \\\n\t\t\t",
            [
                (Space, 0, 3),
                (Newline, 3, 4),
                (Space, 4, 8),
                (EscapedNewline, 8, 10),
                (Space, 10, 13),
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
                (OnelineComment, 0, 28),
                (Newline, 28, 29),
                (OnelineComment, 29, 31),
                (Newline, 31, 32),
                (Space, 32, 36),
                (OnelineComment, 36, 54),
                (Newline, 54, 55),
                (Space, 55, 59),
                (EscapedNewline, 59, 61),
                (Space, 61, 65),
                (OnelineComment, 65, 84),
                (EscapedNewline, 84, 86),
                (Space, 86, 90),
                (OnelineComment, 90, 92),
                (EscapedNewline, 92, 94),
                (Newline, 94, 95),
                (OnelineComment, 95, 121),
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
                (BlockComment, 0, 29),
                (Newline, 29, 30),
                (BlockComment, 30, 34),
                (OnelineComment, 34, 49),
                (Newline, 49, 50),
                (Space, 50, 54),
                (BlockComment, 54, 84),
                (EscapedNewline, 84, 86),
                (Space, 86, 90),
                (OnelineComment, 90, 117),
                (Newline, 117, 118),
                (Space, 118, 122),
                (BlockComment, 122, 149),
                (Newline, 149, 150),
                (Space, 150, 154),
                (BlockComment, 154, 181),
                (Newline, 181, 182),
                (Space, 182, 186),
                (BlockComment, 186, 204),
                (OnelineComment, 204, 206),
                (Newline, 206, 207),
                (UnfinishedBlockComment, 207, 240),
            ],
        );
    }

    #[test]
    fn lex_string() {
        let text = concat![
            "// test for string\n",
            "    \"String\"\n",
            "    \"String with \\t\\n\\\" escape\"\n",
            "    \"String\"\"\"\" String with\n",
            "    multiple lines\"\n",
            "\" accept unknown escape \\w \"\n",
            "    \" Unfinished string",
        ];
        test_lex(
            text,
            [
                (OnelineComment, 0, 18),
                (Newline, 18, 19),
                (Space, 19, 23),
                (String, 23, 31),
                (Newline, 31, 32),
                (Space, 32, 36),
                (String, 36, 63),
                (Newline, 63, 64),
                (Space, 64, 68),
                (String, 68, 76),
                (String, 76, 78),
                (String, 78, 111),
                (Newline, 111, 112),
                (String, 112, 140),
                (Newline, 140, 141),
                (Space, 141, 145),
                (UnfinishedString, 145, 164),
            ],
        )
    }

    #[test]
    fn lex_unfinished_escape() {
        test_lex("\\", [(UnfinishedEscape, 0, 1)]);
    }
}
