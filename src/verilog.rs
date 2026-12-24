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

fn is_identifier_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_identifier_continue(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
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

    fn lex_escape(&mut self) -> TokenKind {
        match self.first() {
            Some('\n') => {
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
    }

    fn lex_slash(&mut self) -> TokenKind {
        match self.first() {
            Some('/') => {
                self.bump();
                self.lex_oneline_comment()
            }
            Some('*') => {
                self.bump();
                self.lex_block_comment()
            }
            _ => TokenKind::Slash,
        }
    }

    fn lex_oneline_comment(&mut self) -> TokenKind {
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

    fn lex_block_comment(&mut self) -> TokenKind {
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

    fn lex_string(&mut self) -> TokenKind {
        while let Some(c) = self.first() {
            match c {
                '\\' if self.second().is_some() => {
                    self.bump();
                    self.bump();
                }
                '"' => {
                    self.bump();
                    return TokenKind::StringLiteral;
                }
                _ => {
                    self.bump();
                }
            }
        }
        TokenKind::UnfinishedString
    }

    fn lex_identifier(&mut self, start: usize) -> TokenKind {
        self.eat_while(is_identifier_continue);
        match match_keyword(&self.text[start..self.pos()]) {
            Some(kw) => TokenKind::Kw(kw),
            None => TokenKind::SimpleIdentifier,
        }
    }

    fn lex_macro(&mut self, start: usize) -> TokenKind {
        match self.first() {
            Some(c) if is_identifier_start(c) => {
                self.eat_while(is_identifier_continue);
                match match_compiler_directive(&self.text[start + 1..self.pos()]) {
                    Some(cd) => TokenKind::Cd(cd),
                    None => TokenKind::SimpleMacro,
                }
            }
            Some('\\') => {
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
    }

    fn lex_system_procedure(&mut self, start: usize) -> TokenKind {
        match self.first() {
            Some(c) if is_identifier_continue(c) => {
                self.eat_while(is_identifier_continue);
                match match_system_procedure(&self.text[start..self.pos()]) {
                    Some(sp) => TokenKind::Sp(sp),
                    None => TokenKind::NonstandardSystemProcedure,
                }
            }
            _ => TokenKind::EmptySystemProcedure,
        }
    }

    fn lex_number(&mut self) -> TokenKind {
        self.eat_while(|c| c.is_digit(10));
        TokenKind::SimpleDecimalNumber
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let start = self.pos();

        let c = self.bump()?;

        let kind = match c {
            '\n' => TokenKind::Newline,
            '\\' => self.lex_escape(),
            c if c.is_whitespace() => {
                self.eat_while(|c| c.is_whitespace() && c != '\n');
                TokenKind::Space
            }
            '/' => self.lex_slash(),
            '"' => self.lex_string(),
            c if is_identifier_start(c) => self.lex_identifier(start),
            '`' => self.lex_macro(start),
            '$' => self.lex_system_procedure(start),
            c if c.is_digit(10) => self.lex_number(),
            '=' if self.eat('=') => TokenKind::EqEqual,
            '=' => TokenKind::Equal,
            '!' if self.eat('=') => TokenKind::NotEqual,
            '!' => TokenKind::Bang,
            '<' if self.eat('=') => TokenKind::LessEqual,
            '<' => TokenKind::Less,
            '>' if self.eat('=') => TokenKind::GreaterEqual,
            '>' => TokenKind::Greater,
            ';' => TokenKind::Semicolon,
            '(' => TokenKind::LeftParen,
            ')' => TokenKind::RightParen,
            ',' => TokenKind::Comma,
            '[' => TokenKind::LeftBracket,
            ']' => TokenKind::RightBracket,
            ':' => TokenKind::Colon,
            '.' => TokenKind::Dot,
            '#' => TokenKind::Pound,
            '~' => TokenKind::Tilde,
            '+' => TokenKind::Plus,
            '@' => TokenKind::At,
            _ => TokenKind::Unknown,
        };

        let span = start..self.pos();
        Some(Token { kind, span })
    }
}
