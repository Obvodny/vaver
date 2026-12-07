use std;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Newline,
    EscapedNewline,
    Space,
    OnelineComment,
    BlockComment,
    String,
    SimpleIdentifier,
    EscapedIdentifier,
    Unknown,
    EmptyEscape,
    UnfinishedEscape,
    UnfinishedBlockComment,
    UnfinishedString,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: std::ops::Range<usize>,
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
                Some(c) if c.is_whitespace() => TokenKind::EmptyEscape,
                Some(c) => {
                    self.pos += c.len_utf8();
                    loop {
                        match chars.next() {
                            Some(c) if !c.is_whitespace() => {
                                self.pos += c.len_utf8();
                            }
                            _ => {
                                break TokenKind::EscapedIdentifier;
                            }
                        }
                    }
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
                                break TokenKind::BlockComment;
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
                                break TokenKind::UnfinishedBlockComment;
                            }
                        }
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
        } else if c.is_alphabetic() || c == '_' {
            self.pos += c.len_utf8();
            loop {
                match chars.next() {
                    Some(c) if c.is_alphanumeric() || c == '_' || c == '$' => {
                        self.pos += c.len_utf8();
                    }
                    _ => {
                        break TokenKind::SimpleIdentifier;
                    }
                }
            }
        } else {
            self.pos += c.len_utf8();
            TokenKind::Unknown
        };

        let span = start..self.pos;
        Some(Token { kind, span })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TokenKind::*;

    fn test_lex<'a>(text: &str, expects: impl IntoIterator<Item = (TokenKind, &'a str)>) {
        let tokens: Vec<Token> = Lexer::new(text).collect();

        let mut pos = 0usize;
        let mut sanity: Vec<&str> = Vec::new();
        let expects: Vec<Token> = expects
            .into_iter()
            .map(|(kind, frag)| {
                let start = pos;
                pos = pos + frag.len();
                let span = start..pos;
                sanity.push(frag);
                Token { kind, span }
            })
            .collect();

        assert_eq!(
            sanity.concat(),
            text,
            "concatenated expects fragments do not match input text"
        );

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
        test_lex("\n", [(Newline, "\n")]);
    }

    #[test]
    fn lex_escaped_newline() {
        test_lex("\\\n", [(EscapedNewline, "\\\n")]);
    }

    #[test]
    fn lex_newline_mix_escaped_newline() {
        test_lex(
            "\n\\\n\n",
            [(Newline, "\n"), (EscapedNewline, "\\\n"), (Newline, "\n")],
        );
    }

    #[test]
    fn lex_escaped_newline_mix_newline() {
        test_lex(
            "\\\n\n\\\n",
            [
                (EscapedNewline, "\\\n"),
                (Newline, "\n"),
                (EscapedNewline, "\\\n"),
            ],
        );
    }

    #[test]
    fn lex_space() {
        test_lex(" \t", [(Space, " \t")]);
    }

    #[test]
    fn lex_space_newline_escaped_newline() {
        test_lex(
            " \t \n    \\\n\t\t\t",
            [
                (Space, " \t "),
                (Newline, "\n"),
                (Space, "    "),
                (EscapedNewline, "\\\n"),
                (Space, "\t\t\t"),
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
                (OnelineComment, "// test for oneline comments"),
                (Newline, "\n"),
                (OnelineComment, "//"),
                (Newline, "\n"),
                (Space, "    "),
                (OnelineComment, "// comment in line"),
                (Newline, "\n"),
                (Space, "    "),
                (EscapedNewline, "\\\n"),
                (Space, "    "),
                (OnelineComment, "// comment in macro"),
                (EscapedNewline, "\\\n"),
                (Space, "    "),
                (OnelineComment, "//"),
                (EscapedNewline, "\\\n"),
                (Newline, "\n"),
                (OnelineComment, "// comment finished by EOF"),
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
            "/* unfinished block comment\n",
        ];
        test_lex(
            text,
            [
                (BlockComment, "/* test for block comments */"),
                (Newline, "\n"),
                (BlockComment, "/**/"),
                (OnelineComment, "// side by side"),
                (Newline, "\n"),
                (Space, "    "),
                (BlockComment, "/* this has two\n    lines****/"),
                (EscapedNewline, "\\\n"),
                (Space, "    "),
                (OnelineComment, "// no nested /* comments */"),
                (Newline, "\n"),
                (Space, "    "),
                (BlockComment, "/* no nested // comments */"),
                (Newline, "\n"),
                (Space, "    "),
                (BlockComment, "/* no nested /* comments */"),
                (Newline, "\n"),
                (Space, "    "),
                (BlockComment, "/* also no \\\n  **/"),
                (OnelineComment, "//"),
                (Newline, "\n"),
                (UnfinishedBlockComment, "/* unfinished block comment\n"),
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
                (OnelineComment, "// test for string"),
                (Newline, "\n"),
                (Space, "    "),
                (String, "\"String\""),
                (Newline, "\n"),
                (Space, "    "),
                (String, "\"String with \\t\\n\\\" escape\""),
                (Newline, "\n"),
                (Space, "    "),
                (String, "\"String\""),
                (String, "\"\""),
                (String, "\" String with\n    multiple lines\""),
                (Newline, "\n"),
                (String, "\" accept unknown escape \\w \""),
                (Newline, "\n"),
                (Space, "    "),
                (UnfinishedString, "\" Unfinished string"),
            ],
        )
    }

    #[test]
    fn lex_simple_identifier() {
        let text = concat![
            "busa_index\n",
            "    shiftreg_a T _\n",
            "n$657 _bus3\n",
            "    汉语_标识符$$$__$utf8",
        ];
        test_lex(
            text,
            [
                (SimpleIdentifier, "busa_index"),
                (Newline, "\n"),
                (Space, "    "),
                (SimpleIdentifier, "shiftreg_a"),
                (Space, " "),
                (SimpleIdentifier, "T"),
                (Space, " "),
                (SimpleIdentifier, "_"),
                (Newline, "\n"),
                (SimpleIdentifier, "n$657"),
                (Space, " "),
                (SimpleIdentifier, "_bus3"),
                (Newline, "\n"),
                (Space, "    "),
                (SimpleIdentifier, "汉语_标识符$$$__$utf8"),
            ],
        )
    }

    #[test]
    fn lex_escaped_identifier() {
        let text = concat![
            "\\busa+index\n",
            "    \\-clock \\module\n",
            "\\***error-condition***\n",
            "    \\线网1/\\线网2\t\\\\{a,b}\n",
            " \\ \n",
            "\\a*(b+c)",
        ];
        test_lex(
            text,
            [
                (EscapedIdentifier, "\\busa+index"),
                (Newline, "\n"),
                (Space, "    "),
                (EscapedIdentifier, "\\-clock"),
                (Space, " "),
                (EscapedIdentifier, "\\module"),
                (Newline, "\n"),
                (EscapedIdentifier, "\\***error-condition***"),
                (Newline, "\n"),
                (Space, "    "),
                (EscapedIdentifier, "\\线网1/\\线网2"),
                (Space, "\t"),
                (EscapedIdentifier, "\\\\{a,b}"),
                (Newline, "\n"),
                (Space, " "),
                (EmptyEscape, "\\"),
                (Space, " "),
                (Newline, "\n"),
                (EscapedIdentifier, "\\a*(b+c)"),
            ],
        )
    }

    #[test]
    fn lex_unfinished_escape() {
        test_lex("\\", [(UnfinishedEscape, "\\")]);
    }
}
