use crate::mon::ast::*;
use crate::mon::lexer::{Lexer, LexerError, Span, Spanned, Token};
use miette::Diagnostic;
use std::iter::Peekable;
use thiserror::Error;

type ParseResult<T> = Result<T, Spanned<ParseError>>;

/// The parser for the MON language.
///
/// It consumes a stream of tokens from a `Lexer` and produces a `MonDocument` AST.
pub struct Parser<'a> {
    lexer: Peekable<Lexer<'a>>,
    current_span: Span,
}

/// An error that can occur during the parsing phase.
#[derive(Debug, Error, Diagnostic, PartialEq)]
pub enum ParseError {
    /// An error reported by the lexer.
    #[error(transparent)]
    #[diagnostic(transparent)]
    Lexer(#[from] LexerError),

    /// An unexpected token was encountered.
    #[error("Unexpected token")]
    #[diagnostic(code(mycelc::mon::parser::unexpected_token))]
    UnexpectedToken,

    /// The end of the file was reached unexpectedly.
    #[error("Unexpected end of file")]
    #[diagnostic(code(mycelc::mon::parser::unexpected_eof))]
    UnexpectedEof,

    /// A specific token was expected but not found.
    #[error("Expected {expected}")]
    #[diagnostic(code(mycelc::mon::parser::expected_token))]
    ExpectedToken {
        expected: String,
    },
}

impl<'a> Parser<'a> {
    /// Creates a new `Parser` from a source string slice.
    pub fn new(input: &'a str) -> Self {
        Parser {
            lexer: Lexer::new(input).peekable(),
            current_span: Span::new(0, 0),
        }
    }

    fn next_token(&mut self) -> ParseResult<Spanned<Token<'a>>> {
        match self.lexer.next() {
            Some(Ok(token)) => {
                self.current_span = token.span;
                Ok(token)
            }
            Some(Err(err)) => Err(Spanned {
                span: err.span,
                value: ParseError::Lexer(err.value),
            }),
            None => Err(Spanned {
                span: self.current_span,
                value: ParseError::UnexpectedEof,
            }),
        }
    }

    fn peek_token(&mut self) -> Result<&Token<'a>, Spanned<ParseError>> {
        match self.lexer.peek() {
            Some(Ok(token)) => Ok(&token.value),
            Some(Err(err)) => Err(Spanned {
                span: err.span,
                value: ParseError::Lexer(err.value.clone()), // TODO: Avoid clone
            }),
            None => Err(Spanned {
                span: self.current_span,
                value: ParseError::UnexpectedEof,
            }),
        }
    }

    fn expect_token(&mut self, expected: &Token<'static>) -> ParseResult<Spanned<Token<'a>>> {
        let token = self.next_token()?;
        if &token.value == expected {
            Ok(token)
        } else {
            Err(Spanned {
                span: token.span,
                value: ParseError::ExpectedToken { expected: format!("{:?}", expected) },
            })
        }
    }

    /// Parses the entire input source into a `MonDocument`.
    ///
    /// This is the main entry point for the parser.
    pub fn parse_document(&mut self) -> ParseResult<MonDocument<'a>> {
        let value = self.parse_value()?;
        self.expect_token(&Token::Eof)?;
        Ok(MonDocument { value })
    }

    fn parse_value(&mut self) -> ParseResult<MonValue<'a>> {
        let mut anchor = None;
        if let Token::Anchor(_) = self.peek_token()? {
            let token = self.next_token()?;
            if let Token::Anchor(name) = token.value {
                 anchor = Some(name);
            } else { unreachable!() };
        }

        let start_span = self.current_span;
        let next_token = self.peek_token()?.clone();

        let kind = match next_token {
            Token::LBrace => self.parse_object(),
            Token::LBracket => self.parse_array(),
            Token::String(s) => {
                self.next_token()?;
                Ok(MonValueKind::String(s))
            }
            Token::Number(n) => {
                self.next_token()?;
                Ok(MonValueKind::Number(n))
            }
            Token::Boolean(b) => {
                self.next_token()?;
                Ok(MonValueKind::Boolean(b))
            }
            Token::Null => {
                self.next_token()?;
                Ok(MonValueKind::Null)
            }
            Token::Import => self.parse_import(),
            Token::Alias(name) => {
                self.next_token()?;
                Ok(MonValueKind::Alias(name))
            }
            _ => Err(Spanned {
                span: self.current_span,
                value: ParseError::UnexpectedToken,
            }),
        }?;

        let end_span = self.current_span;
        Ok(MonValue {
            anchor,
            kind,
            span: Span::new(start_span.start, end_span.end),
        })
    }

    fn parse_object(&mut self) -> ParseResult<MonValueKind<'a>> {
        self.expect_token(&Token::LBrace)?;
        let mut members = Vec::new();

        if let Token::RBrace = self.peek_token()? {
            self.next_token()?;
            return Ok(MonValueKind::Object(members));
        }

        loop {
            let member = match self.peek_token()?.clone() {
                Token::Spread => {
                    self.next_token()?; // consume Spread
                    let value = self.parse_value()?;
                    if let MonValueKind::Alias(name) = value.kind {
                        Member::Spread(name)
                    } else {
                        return Err(Spanned { span: value.span, value: ParseError::UnexpectedToken });
                    }
                }
                _ => {
                    let key_token = self.next_token()?;
                    let key = match key_token.value {
                        Token::String(s) => MonValue { anchor: None, kind: MonValueKind::String(s), span: key_token.span },
                        Token::Identifier(s) => MonValue { anchor: None, kind: MonValueKind::String(s), span: key_token.span },
                        _ => return Err(Spanned { span: key_token.span, value: ParseError::UnexpectedToken })
                    };

                    self.expect_token(&Token::Colon)?;
                    let value = self.parse_value()?;
                    Member::Pair { key, value }
                }
            };
            members.push(member);

            if let Token::RBrace = self.peek_token()? {
                self.next_token()?;
                break;
            }

            self.expect_token(&Token::Comma)?;

            if let Token::RBrace = self.peek_token()? {
                self.next_token()?;
                break;
            }
        }

        Ok(MonValueKind::Object(members))
    }

    fn parse_array(&mut self) -> ParseResult<MonValueKind<'a>> {
        self.expect_token(&Token::LBracket)?;
        let mut elements = Vec::new();

        if let Token::RBracket = self.peek_token()? {
            self.next_token()?;
            return Ok(MonValueKind::Array(elements));
        }

        loop {
            let value = self.parse_value()?;
            elements.push(value);

            if let Token::RBracket = self.peek_token()? {
                self.next_token()?;
                break;
            }

            self.expect_token(&Token::Comma)?;

            if let Token::RBracket = self.peek_token()? {
                self.next_token()?;
                break;
            }
        }
        Ok(MonValueKind::Array(elements))
    }

    fn parse_import(&mut self) -> ParseResult<MonValueKind<'a>> {
        self.expect_token(&Token::Import)?;
        self.expect_token(&Token::LParen)?;
        let path_token = self.next_token()?;
        let path = if let Token::String(s) = path_token.value {
            s
        } else {
            return Err(Spanned { span: path_token.span, value: ParseError::ExpectedToken { expected: "String".to_string() }});
        };
        self.expect_token(&Token::RParen)?;
        Ok(MonValueKind::Import(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn parse_golden() {
        let contents = fs::read_to_string("test_files/mon/golden.mon").unwrap();
        let mut parser = Parser::new(&contents);
        let doc = parser.parse_document();
        insta::assert_debug_snapshot!(doc);
    }
}
