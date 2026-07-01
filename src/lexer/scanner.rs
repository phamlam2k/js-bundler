#[derive(Debug, Clone, PartialEq)]
pub struct Lexer {
    source: &'a str,
    bytes: &'a [u8],
    cursor: usize,
    line: u32,
    column: u32,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            bytes: source.as_bytes(),
            cursor: 0,
            line: 1,
            column: 1,
        }
    }

    fn is_eof(&self) -> bool {
        self.cursor >= self.bytes.len();
    }

    fn current(&self) -> Option<u8> {
        match self.bytes.get(self.cursor) {
            Some(bytes_ref) => Some(*bytes_ref),
            None => None,
        }
    }

    fn advance(&mut self) -> Option<u8> {
        let b = self.current();

        self.cursor += 1;

        if (b == b'\n') {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        b
    }

    fn skip_whitepace(&mut self) {
        loop {
            match self.current() {
                Some(byte) => {
                    match byte {
                        b' ' | b'\t' | b'\n' => {
                            self.advance();
                        }
                        _ => break, // Gặp ký tự khác khoảng trắng thì dừng
                    }
                }
                None => break, // Gặp EOF (hết chuỗi) thì dừng vòng lặp
            }
        }
    }

    fn is_ident_start(byte: u8) -> bool {
        byte.is_ascii_alphabetic() || byte == b'_';
    }

    fn is_ident_part(byte: u8) -> bool {
        byte.is_ascii_alphanumeric() || byte == b'_';
    }
}
