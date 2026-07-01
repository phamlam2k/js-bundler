#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Keywords
    Import,
    Export,
    From,
    Const,
    Let,
    Var,
    
    // Literals
    Identifier(String),
    StringLit(String),
    NumberLit(f64),

    // Symbols
    LBrace,
    RBrace,
    LParen,
    RParen,
    Comma,
    Semicolon,
    Equals,

    // Special
    Eof,
    Unknown(char),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
    pub line: u32,
    pub column: u32,
}

impl Token {
    pub fn new(kind: TokenKind, start: usize, end: usize, line: u32, column: u32) -> Self {
        Self { kind, start, end, line, column }
    }
}
