use std;

mod compiler_directive;
mod keyword;
mod system_procedure;

#[cfg(test)]
mod tests;

use compiler_directive::{CompilerDirective, match_compiler_directive};
use keyword::{Keyword, match_keyword};
use system_procedure::{SystemProcedure, match_system_procedure};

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
    Macro,
    SimpleDecimalNumber,

    // Warnings for Lexer
    NonstandardSystemProcedure,

    // Errors for Lexer
    Unknown,
    EmptyEscape,
    UnfinishedEscape,
    UnfinishedBlockComment,
    UnfinishedString,
    EmptySystemProcedure,
    EmptyCompilerDirective,
    WrongDecimalNumber,

    // Keywords
    Kw(Keyword),

    // Compiler Directives
    Cd(CompilerDirective),

    // System Procedures (System tasks and functions)
    Sp(SystemProcedure),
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
            match match_keyword(&self.text[start..self.pos]) {
                Some(kw) => TokenKind::Kw(kw),
                None => TokenKind::SimpleIdentifier,
            }
        } else if c == '`' {
            self.pos += c.len_utf8();
            match chars.next() {
                Some(c) if c.is_alphabetic() || c == '_' => {
                    self.pos += c.len_utf8();
                    loop {
                        match chars.next() {
                            Some(c) if c.is_alphanumeric() || c == '_' => {
                                self.pos += c.len_utf8();
                            }
                            _ => {
                                break match match_compiler_directive(
                                    &self.text[start + 1..self.pos],
                                ) {
                                    Some(cd) => TokenKind::Cd(cd),
                                    None => TokenKind::Macro,
                                };
                            }
                        }
                    }
                }
                _ => TokenKind::EmptyCompilerDirective,
            }
        } else if c == '$' {
            self.pos += c.len_utf8();
            match chars.next() {
                Some(c) if c.is_alphanumeric() || c == '_' || c == '$' => {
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
                    match match_system_procedure(&self.text[start..self.pos]) {
                        Some(sp) => TokenKind::Sp(sp),
                        None => TokenKind::NonstandardSystemProcedure,
                    }
                }
                _ => TokenKind::EmptySystemProcedure,
            }
        } else if c.is_digit(10) {
            self.pos += c.len_utf8();
            let mut has_wrong_char = false;
            loop {
                match chars.next() {
                    Some(c) if c.is_digit(10) => {
                        self.pos += c.len_utf8();
                    }
                    Some(c) if c.is_alphanumeric() => {
                        self.pos += c.len_utf8();
                        has_wrong_char = true;
                    }
                    _ => {
                        break;
                    }
                }
            }
            if has_wrong_char {
                TokenKind::WrongDecimalNumber
            } else {
                TokenKind::SimpleDecimalNumber
            }
        } else {
            self.pos += c.len_utf8();
            TokenKind::Unknown
        };

        let span = start..self.pos;
        Some(Token { kind, span })
    }
}
