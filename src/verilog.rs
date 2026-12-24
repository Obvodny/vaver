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
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            chars: text.chars(),
        }
    }

    fn pos(&self) -> usize {
        self.text.len() - self.chars.as_str().len()
    }

    fn bump(&mut self) -> Option<char> {
        self.chars.next()
    }

    fn first(&self) -> Option<char> {
        self.chars.clone().next()
    }

    fn second(&self) -> Option<char> {
        let mut chars = self.chars.clone();
        chars.next();
        chars.next()
    }

    fn eat(&mut self, expected: char) -> bool {
        if self.first() == Some(expected) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn eat_while(&mut self, mut predicate: impl FnMut(char) -> bool) {
        while let Some(c) = self.first() {
            if predicate(c) {
                self.bump();
            } else {
                break;
            }
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let start = self.pos();

        let c = self.bump()?;

        let kind = if c == '\n' {
            TokenKind::Newline
        } else if c == '\\' {
            match self.first() {
                Some(c) if c == '\n' => {
                    self.bump();
                    TokenKind::EscapedNewline
                }
                Some(c) if c.is_whitespace() => TokenKind::EmptyEscape,
                Some(_) => {
                    self.eat_while(|c| !c.is_whitespace());
                    TokenKind::EscapedIdentifier
                }
                None => TokenKind::UnfinishedEscape,
            }
        } else if c.is_whitespace() && c != '\n' {
            self.eat_while(|c| c.is_whitespace() && c != '\n');
            TokenKind::Space
        } else if c == '/' {
            match self.first() {
                Some(c) if c == '/' => {
                    self.bump();
                    loop {
                        if self.first() == Some('\n') {
                            break;
                        } else if self.first() == Some('\\') && self.second() == Some('\n') {
                            break;
                        } else if self.first().is_some() {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    TokenKind::OnelineComment
                }
                Some(c) if c == '*' => {
                    self.bump();
                    loop {
                        if self.first() == Some('*') && self.second() == Some('/') {
                            self.bump();
                            self.bump();
                            break TokenKind::BlockComment;
                        } else if self.first().is_some() {
                            self.bump();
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
                    self.bump();
                    self.bump();
                } else if self.first() == Some('"') {
                    self.bump();
                    break TokenKind::StringLiteral;
                } else if self.first().is_some() {
                    self.bump();
                } else {
                    break TokenKind::UnfinishedString;
                }
            }
        } else if c.is_alphabetic() || c == '_' {
            self.eat_while(|c| c.is_alphanumeric() || c == '_' || c == '$');
            match match_keyword(&self.text[start..self.pos()]) {
                Some(kw) => TokenKind::Kw(kw),
                None => TokenKind::SimpleIdentifier,
            }
        } else if c == '`' {
            match self.first() {
                Some(c) if c.is_alphabetic() || c == '_' => {
                    self.eat_while(|c| c.is_alphanumeric() || c == '_' || c == '$');
                    match match_compiler_directive(&self.text[start + 1..self.pos()]) {
                        Some(cd) => TokenKind::Cd(cd),
                        None => TokenKind::SimpleMacro,
                    }
                }
                Some(c) if c == '\\' => {
                    self.bump();
                    match self.first() {
                        Some(c) if !c.is_whitespace() => {
                            self.eat_while(|c| !c.is_whitespace());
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
                    self.eat_while(|c| c.is_alphanumeric() || c == '_' || c == '$');
                    match match_system_procedure(&self.text[start..self.pos()]) {
                        Some(sp) => TokenKind::Sp(sp),
                        None => TokenKind::NonstandardSystemProcedure,
                    }
                }
                _ => TokenKind::EmptySystemProcedure,
            }
        } else if c.is_digit(10) {
            self.eat_while(|c| c.is_digit(10));
            TokenKind::SimpleDecimalNumber
        } else if c == '=' {
            if self.eat('=') {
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
            if self.eat('=') {
                TokenKind::NotEqual
            } else {
                TokenKind::Bang
            }
        } else if c == '<' {
            if self.eat('=') {
                TokenKind::LessEqual
            } else {
                TokenKind::Less
            }
        } else if c == '>' {
            if self.eat('=') {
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

        let span = start..self.pos();
        Some(Token { kind, span })
    }
}
