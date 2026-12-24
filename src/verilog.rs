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
    StringLiteral,
    SimpleIdentifier,
    EscapedIdentifier,
    SimpleMacro,
    EscapedMacro,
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
    EmptyMacro,
    EmptyEscapedMacro,

    // Keywords
    Kw(Keyword),

    // Compiler Directives
    Cd(CompilerDirective),

    // System Procedures (System tasks and functions)
    Sp(SystemProcedure),

    Slash,
    Equal,
    Semicolon,
    LeftParen,
    RightParen,
    Comma,
    LeftBracket,
    RightBracket,
    Colon,
    Bang,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    EqEqual,
    Dot,
    Pound,
    Tilde,
    Plus,
    At,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: std::ops::Range<usize>,
}

pub struct Lexer<'a> {
    text: &'a str,
    chars: std::str::Chars<'a>,
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text: text,
            chars: text.chars(),
            pos: 0,
        }
    }

    fn bump(&mut self) -> Option<char> {
        let nc = self.chars.next();
        if let Some(c) = nc {
            self.pos += c.len_utf8();
        }
        nc
    }

    fn advance(&mut self) {
        let nc = self.chars.next();
        if let Some(c) = nc {
            self.pos += c.len_utf8();
        }
    }

    fn first(&self) -> Option<char> {
        let mut chars = self.chars.clone();
        chars.next()
    }

    fn second(&self) -> Option<char> {
        let mut chars = self.chars.clone();
        chars.next();
        chars.next()
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let start = self.pos;

        let c = self.bump()?;

        let kind = if c == '\n' {
            TokenKind::Newline
        } else if c == '\\' {
            match self.first() {
                Some(c) if c == '\n' => {
                    self.advance();
                    TokenKind::EscapedNewline
                }
                Some(c) if c.is_whitespace() => TokenKind::EmptyEscape,
                Some(_) => {
                    self.advance();
                    while let Some(c) = self.first() {
                        if !c.is_whitespace() {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    TokenKind::EscapedIdentifier
                }
                None => TokenKind::UnfinishedEscape,
            }
        } else if c.is_whitespace() && c != '\n' {
            while let Some(c) = self.first() {
                if c.is_whitespace() && c != '\n' {
                    self.advance();
                } else {
                    break;
                }
            }
            TokenKind::Space
        } else if c == '/' {
            match self.first() {
                Some(c) if c == '/' => {
                    self.advance();
                    loop {
                        if self.first() == Some('\n') {
                            break;
                        } else if self.first() == Some('\\') && self.second() == Some('\n') {
                            break;
                        } else if self.first().is_some() {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    TokenKind::OnelineComment
                }
                Some(c) if c == '*' => {
                    self.advance();
                    loop {
                        if self.first() == Some('*') && self.second() == Some('/') {
                            self.advance();
                            self.advance();
                            break TokenKind::BlockComment;
                        } else if self.first().is_some() {
                            self.advance();
                        } else {
                            break TokenKind::UnfinishedBlockComment;
                        }
                    }
                }
                _ => TokenKind::Slash,
            }
        } else if c == '"' {
            loop {
                if self.first() == Some('\\') && self.second().is_some() {
                    self.advance();
                    self.advance();
                } else if self.first() == Some('"') {
                    self.advance();
                    break TokenKind::StringLiteral;
                } else if self.first().is_some() {
                    self.advance();
                } else {
                    break TokenKind::UnfinishedString;
                }
            }
        } else if c.is_alphabetic() || c == '_' {
            while let Some(c) = self.first() {
                if c.is_alphanumeric() || c == '_' || c == '$' {
                    self.advance();
                } else {
                    break;
                }
            }
            match match_keyword(&self.text[start..self.pos]) {
                Some(kw) => TokenKind::Kw(kw),
                None => TokenKind::SimpleIdentifier,
            }
        } else if c == '`' {
            match self.first() {
                Some(c) if c.is_alphabetic() || c == '_' => {
                    self.advance();
                    while let Some(c) = self.first() {
                        if c.is_alphanumeric() || c == '_' || c == '$' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    match match_compiler_directive(&self.text[start + 1..self.pos]) {
                        Some(cd) => TokenKind::Cd(cd),
                        None => TokenKind::SimpleMacro,
                    }
                }
                Some(c) if c == '\\' => {
                    self.advance();
                    match self.first() {
                        Some(c) if !c.is_whitespace() => {
                            while let Some(c) = self.first() {
                                if !c.is_whitespace() {
                                    self.advance();
                                } else {
                                    break;
                                }
                            }
                            TokenKind::EscapedMacro
                        }
                        _ => TokenKind::EmptyEscapedMacro,
                    }
                }
                _ => TokenKind::EmptyMacro,
            }
        } else if c == '$' {
            match self.first() {
                Some(c) if c.is_alphanumeric() || c == '_' || c == '$' => {
                    self.advance();
                    while let Some(c) = self.first() {
                        if c.is_alphanumeric() || c == '_' || c == '$' {
                            self.advance();
                        } else {
                            break;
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
            while let Some(c) = self.first() {
                if c.is_digit(10) {
                    self.advance();
                } else {
                    break;
                }
            }
            TokenKind::SimpleDecimalNumber
        } else if c == '=' {
            if self.first() == Some('=') {
                self.advance();
                TokenKind::EqEqual
            } else {
                TokenKind::Equal
            }
        } else if c == ';' {
            TokenKind::Semicolon
        } else if c == '(' {
            TokenKind::LeftParen
        } else if c == ')' {
            TokenKind::RightParen
        } else if c == ',' {
            TokenKind::Comma
        } else if c == '[' {
            TokenKind::LeftBracket
        } else if c == ']' {
            TokenKind::RightBracket
        } else if c == ':' {
            TokenKind::Colon
        } else if c == '!' {
            if self.first() == Some('=') {
                self.advance();
                TokenKind::NotEqual
            } else {
                TokenKind::Bang
            }
        } else if c == '<' {
            if self.first() == Some('=') {
                self.advance();
                TokenKind::LessEqual
            } else {
                TokenKind::Less
            }
        } else if c == '>' {
            if self.first() == Some('=') {
                self.advance();
                TokenKind::GreaterEqual
            } else {
                TokenKind::Greater
            }
        } else if c == '.' {
            TokenKind::Dot
        } else if c == '#' {
            TokenKind::Pound
        } else if c == '~' {
            TokenKind::Tilde
        } else if c == '+' {
            TokenKind::Plus
        } else if c == '@' {
            TokenKind::At
        } else {
            TokenKind::Unknown
        };

        let span = start..self.pos;
        Some(Token { kind, span })
    }
}
