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

    // Keywords
    KwAlways,
    KwAnd,
    KwAssign,
    KwAutomatic,
    KwBegin,
    KwBuf,
    KwBufif0,
    KwBufif1,
    KwCase,
    KwCasex,
    KwCasez,
    KwCell,
    KwCmos,
    KwConfig,
    KwDeassign,
    KwDefault,
    KwDefparam,
    KwDesign,
    KwDisable,
    KwEdge,
    KwElse,
    KwEnd,
    KwEndcase,
    KwEndconfig,
    KwEndfunction,
    KwEndgenerate,
    KwEndmodule,
    KwEndprimitive,
    KwEndspecify,
    KwEndtable,
    KwEndtask,
    KwEvent,
    KwFor,
    KwForce,
    KwForever,
    KwFork,
    KwFunction,
    KwGenerate,
    KwGenvar,
    KwHighz0,
    KwHighz1,
    KwIf,
    KwIfnone,
    KwIncdir,
    KwInclude,
    KwInitial,
    KwInout,
    KwInput,
    KwInstance,
    KwInteger,
    KwJoin,
    KwLarge,
    KwLiblist,
    KwLibrary,
    KwLocalparam,
    KwMacromodule,
    KwMedium,
    KwModule,
    KwNand,
    KwNegedge,
    KwNmos,
    KwNor,
    KwNoshowcancelled,
    KwNot,
    KwNotif0,
    KwNotif1,
    KwOr,
    KwOutput,
    KwParameter,
    KwPmos,
    KwPosedge,
    KwPrimitive,
    KwPull0,
    KwPull1,
    KwPulldown,
    KwPullup,
    KwPulsestyleOnevent,
    KwPulsestyleOndetect,
    KwRcmos,
    KwReal,
    KwRealtime,
    KwReg,
    KwRelease,
    KwRepeat,
    KwRnmos,
    KwRpmos,
    KwRtran,
    KwRtranif0,
    KwRtranif1,
    KwScalared,
    KwShowcancelled,
    KwSigned,
    KwSmall,
    KwSpecify,
    KwSpecparam,
    KwStrong0,
    KwStrong1,
    KwSupply0,
    KwSupply1,
    KwTable,
    KwTask,
    KwTime,
    KwTran,
    KwTranif0,
    KwTranif1,
    KwTri,
    KwTri0,
    KwTri1,
    KwTriand,
    KwTrior,
    KwTrireg,
    KwUnsigned,
    KwUse,
    KwUwire,
    KwVectored,
    KwWait,
    KwWand,
    KwWeak0,
    KwWeak1,
    KwWhile,
    KwWire,
    KwWor,
    KwXnor,
    KwXor,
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
                        break;
                    }
                }
            }
            match_keyword(&self.text[start..self.pos])
        } else {
            self.pos += c.len_utf8();
            TokenKind::Unknown
        };

        let span = start..self.pos;
        Some(Token { kind, span })
    }
}

fn match_keyword(s: &str) -> TokenKind {
    match s {
        "always" => TokenKind::KwAlways,
        "and" => TokenKind::KwAnd,
        "assign" => TokenKind::KwAssign,
        "automatic" => TokenKind::KwAutomatic,
        "begin" => TokenKind::KwBegin,
        "buf" => TokenKind::KwBuf,
        "bufif0" => TokenKind::KwBufif0,
        "bufif1" => TokenKind::KwBufif1,
        "case" => TokenKind::KwCase,
        "casex" => TokenKind::KwCasex,
        "casez" => TokenKind::KwCasez,
        "cell" => TokenKind::KwCell,
        "cmos" => TokenKind::KwCmos,
        "config" => TokenKind::KwConfig,
        "deassign" => TokenKind::KwDeassign,
        "default" => TokenKind::KwDefault,
        "defparam" => TokenKind::KwDefparam,
        "design" => TokenKind::KwDesign,
        "disable" => TokenKind::KwDisable,
        "edge" => TokenKind::KwEdge,
        "else" => TokenKind::KwElse,
        "end" => TokenKind::KwEnd,
        "endcase" => TokenKind::KwEndcase,
        "endconfig" => TokenKind::KwEndconfig,
        "endfunction" => TokenKind::KwEndfunction,
        "endgenerate" => TokenKind::KwEndgenerate,
        "endmodule" => TokenKind::KwEndmodule,
        "endprimitive" => TokenKind::KwEndprimitive,
        "endspecify" => TokenKind::KwEndspecify,
        "endtable" => TokenKind::KwEndtable,
        "endtask" => TokenKind::KwEndtask,
        "event" => TokenKind::KwEvent,
        "for" => TokenKind::KwFor,
        "force" => TokenKind::KwForce,
        "forever" => TokenKind::KwForever,
        "fork" => TokenKind::KwFork,
        "function" => TokenKind::KwFunction,
        "generate" => TokenKind::KwGenerate,
        "genvar" => TokenKind::KwGenvar,
        "highz0" => TokenKind::KwHighz0,
        "highz1" => TokenKind::KwHighz1,
        "if" => TokenKind::KwIf,
        "ifnone" => TokenKind::KwIfnone,
        "incdir" => TokenKind::KwIncdir,
        "include" => TokenKind::KwInclude,
        "initial" => TokenKind::KwInitial,
        "inout" => TokenKind::KwInout,
        "input" => TokenKind::KwInput,
        "instance" => TokenKind::KwInstance,
        "integer" => TokenKind::KwInteger,
        "join" => TokenKind::KwJoin,
        "large" => TokenKind::KwLarge,
        "liblist" => TokenKind::KwLiblist,
        "library" => TokenKind::KwLibrary,
        "localparam" => TokenKind::KwLocalparam,
        "macromodule" => TokenKind::KwMacromodule,
        "medium" => TokenKind::KwMedium,
        "module" => TokenKind::KwModule,
        "nand" => TokenKind::KwNand,
        "negedge" => TokenKind::KwNegedge,
        "nmos" => TokenKind::KwNmos,
        "nor" => TokenKind::KwNor,
        "noshowcancelled" => TokenKind::KwNoshowcancelled,
        "not" => TokenKind::KwNot,
        "notif0" => TokenKind::KwNotif0,
        "notif1" => TokenKind::KwNotif1,
        "or" => TokenKind::KwOr,
        "output" => TokenKind::KwOutput,
        "parameter" => TokenKind::KwParameter,
        "pmos" => TokenKind::KwPmos,
        "posedge" => TokenKind::KwPosedge,
        "primitive" => TokenKind::KwPrimitive,
        "pull0" => TokenKind::KwPull0,
        "pull1" => TokenKind::KwPull1,
        "pulldown" => TokenKind::KwPulldown,
        "pullup" => TokenKind::KwPullup,
        "pulsestyle_onevent" => TokenKind::KwPulsestyleOnevent,
        "pulsestyle_ondetect" => TokenKind::KwPulsestyleOndetect,
        "rcmos" => TokenKind::KwRcmos,
        "real" => TokenKind::KwReal,
        "realtime" => TokenKind::KwRealtime,
        "reg" => TokenKind::KwReg,
        "release" => TokenKind::KwRelease,
        "repeat" => TokenKind::KwRepeat,
        "rnmos" => TokenKind::KwRnmos,
        "rpmos" => TokenKind::KwRpmos,
        "rtran" => TokenKind::KwRtran,
        "rtranif0" => TokenKind::KwRtranif0,
        "rtranif1" => TokenKind::KwRtranif1,
        "scalared" => TokenKind::KwScalared,
        "showcancelled" => TokenKind::KwShowcancelled,
        "signed" => TokenKind::KwSigned,
        "small" => TokenKind::KwSmall,
        "specify" => TokenKind::KwSpecify,
        "specparam" => TokenKind::KwSpecparam,
        "strong0" => TokenKind::KwStrong0,
        "strong1" => TokenKind::KwStrong1,
        "supply0" => TokenKind::KwSupply0,
        "supply1" => TokenKind::KwSupply1,
        "table" => TokenKind::KwTable,
        "task" => TokenKind::KwTask,
        "time" => TokenKind::KwTime,
        "tran" => TokenKind::KwTran,
        "tranif0" => TokenKind::KwTranif0,
        "tranif1" => TokenKind::KwTranif1,
        "tri" => TokenKind::KwTri,
        "tri0" => TokenKind::KwTri0,
        "tri1" => TokenKind::KwTri1,
        "triand" => TokenKind::KwTriand,
        "trior" => TokenKind::KwTrior,
        "trireg" => TokenKind::KwTrireg,
        "unsigned" => TokenKind::KwUnsigned,
        "use" => TokenKind::KwUse,
        "uwire" => TokenKind::KwUwire,
        "vectored" => TokenKind::KwVectored,
        "wait" => TokenKind::KwWait,
        "wand" => TokenKind::KwWand,
        "weak0" => TokenKind::KwWeak0,
        "weak1" => TokenKind::KwWeak1,
        "while" => TokenKind::KwWhile,
        "wire" => TokenKind::KwWire,
        "wor" => TokenKind::KwWor,
        "xnor" => TokenKind::KwXnor,
        "xor" => TokenKind::KwXor,
        _ => TokenKind::SimpleIdentifier,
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
    fn lex_keywords() {
        test_lex("always", [(KwAlways, "always")]);
        test_lex("alwaysa", [(SimpleIdentifier, "alwaysa")]);
        test_lex("Always", [(SimpleIdentifier, "Always")]);
        test_lex("\\always", [(EscapedIdentifier, "\\always")]);
    }

    #[test]
    fn lex_unfinished_escape() {
        test_lex("\\", [(UnfinishedEscape, "\\")]);
    }

    #[test]
    fn keywords_table_is_in_sync() {
        let keywords: Vec<&str> = include_str!("keywords.txt")
            .lines()
            .filter(|l| !l.is_empty())
            .collect();
        assert_eq!(keywords.len(), 124);
        for kw in keywords {
            assert_ne!(
                match_keyword(kw),
                SimpleIdentifier,
                "keyword `{kw}` missing from match_keyword"
            );
        }
    }
}
