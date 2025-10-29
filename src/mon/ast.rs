use crate::mon::lexer::Span;

/// Represents a fully parsed MON document.
#[derive(Debug, PartialEq)]
pub struct MonDocument<'a> {
    /// The root value of the document.
    pub value: MonValue<'a>,
}

/// Represents a value in the MON language, associated with an optional anchor and a span.
#[derive(Debug, PartialEq)]
pub struct MonValue<'a> {
    /// An optional anchor (`&name`) associated with this value.
    pub anchor: Option<&'a str>,
    /// The specific kind of value.
    pub kind: MonValueKind<'a>,
    /// The span in the source code that this value covers.
    pub span: Span,
}

/// Enumerates the different kinds of values possible in the MON language.
#[derive(Debug, PartialEq)]
pub enum MonValueKind<'a> {
    /// An object, represented as a vector of members (key-value pairs or spreads).
    Object(Vec<Member<'a>>),
    /// An array, represented as a vector of `MonValue`s.
    Array(Vec<MonValue<'a>>),
    /// A string literal.
    String(&'a str),
    /// A number literal (stored as f64).
    Number(f64),
    /// A boolean literal.
    Boolean(bool),
    /// A null literal.
    Null,
    /// An import expression, holding the path to the file to be imported.
    Import(&'a str),
    /// An alias to an anchor.
    Alias(&'a str),
}

/// Represents a member of a MON object.
#[derive(Debug, PartialEq)]
pub enum Member<'a> {
    /// A standard key-value pair.
    Pair {
        key: MonValue<'a>,
        value: MonValue<'a>,
    },
    /// A spread operator (`...*alias`), which merges another object.
    Spread(&'a str),
}
