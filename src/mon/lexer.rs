use miette::Diagnostic;
use std::iter::Peekable;
use std::str::Chars;
use thiserror::Error;

/// Represents a region of source code, defined by a start and end byte position.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    /// Creates a new `Span`.
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

/// A generic wrapper that associates a value with a `Span` in the source code.
#[derive(Debug, PartialEq)]
pub struct Spanned<T> {
    pub value: T,
    pub span: Span,
}

/// An error that can occur during the lexing phase.
#[derive(Debug, Error, Diagnostic, PartialEq, Clone, Copy)]
pub enum LexerError {
    /// A string literal was not properly terminated.
    #[error("Unterminated string")]
    #[diagnostic(code(mycelc::mon::lexer::unterminated_string))]
    UnterminatedString,
    /// A number literal was malformed.
    #[error("Invalid number")]
    #[diagnostic(code(mycelc::mon::lexer::invalid_number))]
    InvalidNumber,
    /// An unexpected character was encountered.
    #[error("Unexpected character: {0}")]
    #[diagnostic(code(mycelc::mon::lexer::unexpected_char))]
    UnexpectedChar(char),
}

/// Represents a single token in the MON language.
#[derive(Debug, PartialEq, Clone)]
pub enum Token<'a> {
    // Delimiters
    /// ` { `
    LBrace,
    /// ` } `
    RBrace,
    /// ` [ `
    LBracket,
    /// ` ] `
    RBracket,
    /// ` ( `
    LParen,
    /// ` ) `
    RParen,
    /// ` : `
    Colon,
    /// ` , `
    Comma,

    // Literals
    /// A string literal, e.g., `"hello"`.
    String(&'a str),
    /// A number literal, e.g., `123`, `3.14`.
    Number(f64),
    /// A boolean literal: `true`, `false`, `on`, `off`.
    Boolean(bool),
    /// The `null` literal.
    Null,

    // Keywords & Operators
    /// The `import` keyword.
    Import,
    /// An identifier, e.g., an unquoted object key.
    Identifier(&'a str),
    /// An anchor, e.g., `&my_anchor`.
    Anchor(&'a str),
    /// An alias, e.g., `*my_anchor`.
    Alias(&'a str),
    /// The spread operator, `...`.
    Spread,

    // End of File
    /// Represents the end of the input stream.
    Eof,
}

/// The lexer for the MON language, responsible for turning a source string into a stream of tokens.
pub struct Lexer<'a> {
    src: &'a str,
    chars: Peekable<Chars<'a>>,
    pos: usize,
    eof_sent: bool,
}

impl<'a> Lexer<'a> {
    /// Creates a new `Lexer` from a source string slice.
    pub fn new(src: &'a str) -> Self {
        Self {
            src,
            chars: src.chars().peekable(),
            pos: 0,
            eof_sent: false,
        }
    }

    fn next_char(&mut self) -> Option<char> {
        let c = self.chars.next();
        if let Some(c) = c {
            self.pos += c.len_utf8();
        }
        c
    }

    fn peek_char(&mut self) -> Option<&char> {
        self.chars.peek()
    }

    fn advance_while<F>(&mut self, mut f: F)
    where
        F: FnMut(char) -> bool,
    {
        while let Some(&c) = self.peek_char() {
            if f(c) {
                self.next_char();
            } else {
                break;
            }
        }
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            self.advance_while(|c| c.is_whitespace());
            if self.peek_char() == Some(&'/') {
                let mut chars_clone = self.chars.clone();
                chars_clone.next(); // Consume '/'
                if chars_clone.peek() == Some(&'/') {
                    // It's a comment, consume it
                    self.next_char(); // consume first '/'
                    self.next_char(); // consume second '/'
                    self.advance_while(|c| c != '\n');
                    continue; // Continue to skip more whitespace/comments
                }
            }
            break; // No more whitespace or comments
        }
    }

    fn lex_string(&mut self, start_pos: usize) -> Result<Spanned<Token<'a>>, Spanned<LexerError>> {
        self.next_char(); // consume the opening quote
        let content_start = self.pos;
        // TODO: Handle escaped quotes \"
        self.advance_while(|c| c != '"');
        let content_end = self.pos;

        if self.next_char() == Some('"') {
            let span = Span::new(start_pos, self.pos);
            let value = &self.src[content_start..content_end];
            Ok(Spanned {
                value: Token::String(value),
                span,
            })
        } else {
            Err(Spanned {
                value: LexerError::UnterminatedString,
                span: Span::new(start_pos, self.pos),
            })
        }
    }

    fn lex_number(&mut self, start_pos: usize) -> Result<Spanned<Token<'a>>, Spanned<LexerError>> {
        let mut has_dot = false;
        self.advance_while(|c| {
            if c == '.' {
                if has_dot {
                    return false; // Don't allow more than one dot
                }
                has_dot = true;
                true
            } else {
                c.is_ascii_digit() || c == '-'
            }
        });
        let span = Span::new(start_pos, self.pos);
        let value_str = &self.src[span.start..span.end];

        // A single '-' is not a valid number
        if value_str == "-" {
            return Err(Spanned {
                value: LexerError::InvalidNumber,
                span,
            });
        }

        match value_str.parse::<f64>() {
            Ok(num) => Ok(Spanned {
                value: Token::Number(num),
                span,
            }),
            Err(_) => Err(Spanned {
                value: LexerError::InvalidNumber,
                span,
            }),
        }
    }

    fn lex_identifier_or_keyword(&mut self, start_pos: usize) -> Spanned<Token<'a>> {
        self.advance_while(|c| c.is_alphanumeric() || c == '_');
        let span = Span::new(start_pos, self.pos);
        let value_str = &self.src[span.start..span.end];

        let token = match value_str {
            "true" | "on" => Token::Boolean(true),
            "false" | "off" => Token::Boolean(false),
            "null" => Token::Null,
            "import" => Token::Import,
            _ => Token::Identifier(value_str),
        };

        Spanned { value: token, span }
    }

    fn lex_anchor_or_alias(&mut self, start_pos: usize, is_alias: bool) -> Spanned<Token<'a>> {
        self.next_char(); // consume '&' or '*'
        let content_start = self.pos;
        self.advance_while(|c| c.is_alphanumeric() || c == '_');
        let span = Span::new(start_pos, self.pos);
        let value_str = &self.src[content_start..self.pos];

        let token = if is_alias {
            Token::Alias(value_str)
        } else {
            Token::Anchor(value_str)
        };

        Spanned { value: token, span }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Spanned<Token<'a>>, Spanned<LexerError>>;

    fn next(&mut self) -> Option<Self::Item> {
        self.skip_whitespace_and_comments();
        let start_pos = self.pos;

        let c = match self.peek_char() {
            Some(c) => *c,
            None => {
                if self.eof_sent {
                    return None;
                }
                self.eof_sent = true;
                return Some(Ok(Spanned {
                    value: Token::Eof,
                    span: Span::new(start_pos, start_pos),
                }));
            }
        };

        let result = match c {
            '{' => {
                self.next_char();
                Ok(Spanned {
                    value: Token::LBrace,
                    span: Span::new(start_pos, self.pos),
                })
            }
            '}' => {
                self.next_char();
                Ok(Spanned {
                    value: Token::RBrace,
                    span: Span::new(start_pos, self.pos),
                })
            }
            '[' => {
                self.next_char();
                Ok(Spanned {
                    value: Token::LBracket,
                    span: Span::new(start_pos, self.pos),
                })
            }
            ']' => {
                self.next_char();
                Ok(Spanned {
                    value: Token::RBracket,
                    span: Span::new(start_pos, self.pos),
                })
            }
            '(' => {
                self.next_char();
                Ok(Spanned {
                    value: Token::LParen,
                    span: Span::new(start_pos, self.pos),
                })
            }
            ')' => {
                self.next_char();
                Ok(Spanned {
                    value: Token::RParen,
                    span: Span::new(start_pos, self.pos),
                })
            }
            ':' => {
                self.next_char();
                Ok(Spanned {
                    value: Token::Colon,
                    span: Span::new(start_pos, self.pos),
                })
            }
            ',' => {
                self.next_char();
                Ok(Spanned {
                    value: Token::Comma,
                    span: Span::new(start_pos, self.pos),
                })
            }
            '"' => self.lex_string(start_pos),
            '&' => Ok(self.lex_anchor_or_alias(start_pos, false)),
            '*' => Ok(self.lex_anchor_or_alias(start_pos, true)),
            '.' => {
                let mut chars_clone = self.chars.clone();
                chars_clone.next(); // consume first .
                if chars_clone.next() == Some('.') && chars_clone.next() == Some('.') {
                    self.next_char();
                    self.next_char();
                    self.next_char();
                    Ok(Spanned {
                        value: Token::Spread,
                        span: Span::new(start_pos, self.pos),
                    })
                } else {
                    self.next_char();
                    Err(Spanned {
                        value: LexerError::UnexpectedChar('.'),
                        span: Span::new(start_pos, self.pos),
                    })
                }
            }
            c if c.is_ascii_digit() || c == '-' => self.lex_number(start_pos),
            c if c.is_alphabetic() || c == '_' => Ok(self.lex_identifier_or_keyword(start_pos)),
            other => {
                self.next_char();
                Err(Spanned {
                    value: LexerError::UnexpectedChar(other),
                    span: Span::new(start_pos, self.pos),
                })
            }
        };
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn lex_golden() {
        let contents = fs::read_to_string("test_files/mon/golden.mon").unwrap();
        let lexer = Lexer::new(&contents);
        let tokens: Vec<_> = lexer.collect();
        insta::assert_debug_snapshot!(tokens);
    }

    #[test]
    fn lex_error() {
        let contents = fs::read_to_string("test_files/mon/error.mon").unwrap();
        let lexer = Lexer::new(&contents);
        let tokens: Vec<_> = lexer.collect();
        insta::assert_debug_snapshot!(tokens);
    }

    #[test]
    fn lex_comments() {
        let input = "\n        {\n            // This is a comment\n            \"key\": \"value\" // another comment\n        }\n        // final comment\n        ";
        let lexer = Lexer::new(input);
        let tokens: Vec<_> = lexer.map(|r| r.map(|s| s.value).map_err(|e| e.value)).collect();
        assert_eq!(
            tokens,
            vec![
                Ok(Token::LBrace),
                Ok(Token::String("key")),
                Ok(Token::Colon),
                Ok(Token::String("value")),
                Ok(Token::RBrace),
                Ok(Token::Eof),
            ]
        );
    }

    #[test]
    fn lex_numbers() {
        let input = "123 -45 0 3.14 -0.5";
        let lexer = Lexer::new(input);
        let tokens: Vec<_> = lexer.map(|r| r.map(|s| s.value).map_err(|e| e.value)).collect();
        assert_eq!(
            tokens,
            vec![
                Ok(Token::Number(123.0)),
                Ok(Token::Number(-45.0)),
                Ok(Token::Number(0.0)),
                Ok(Token::Number(3.14)),
                Ok(Token::Number(-0.5)),
                Ok(Token::Eof),
            ]
        );
    }

    #[test]
    fn lex_invalid_numbers() {
        let input = "1.2.3 --5";
        let lexer = Lexer::new(input);
        let tokens: Vec<_> = lexer.map(|r| r.map(|s| s.value).map_err(|e| e.value)).collect();
        assert_eq!(
            tokens,
            vec![
                Ok(Token::Number(1.2)),
                Err(LexerError::UnexpectedChar('.')),
                Ok(Token::Number(3.0)),
                Err(LexerError::InvalidNumber),
                Ok(Token::Eof),
            ]
        );
    }

    #[test]
    fn lex_spread() {
        let input = "{ ...*alias }";
        let lexer = Lexer::new(input);
        let tokens: Vec<_> = lexer.map(|r| r.map(|s| s.value).map_err(|e| e.value)).collect();
        assert_eq!(
            tokens,
            vec![
                Ok(Token::LBrace),
                Ok(Token::Spread),
                Ok(Token::Alias("alias")),
                Ok(Token::RBrace),
                Ok(Token::Eof),
            ]
        );
    }
}