use crate::ast::*;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    MismatchedTypes {
        op: Op,
        left: Type,
        right: Type,
    },
    InvalidOperandType {
        op: Op,
        typ: Type,
    },
    InvalidUnaryOperandType {
        op: UnaryOp,
        typ: Type,
    },
    UnexpectedType {
        statement: String,
        found_type: Type,
    },
    SyntaxError {
        messages: Vec<String>,
    },
    /// A character other than ASCII outside a string, such as a Japanese name or a
    /// full-width space. `line` counts from 1.
    NonAsciiOutsideString {
        line: usize,
        character: char,
    },
    NameError {
        name: String,
    },
    /// A variable keeps the type of its first assignment.
    TypeChanged {
        name: String,
        from: Type,
        to: Type,
    },
    ArgError {
        called: String,
        expected: u8,
        got: u8,
    },
    CommandNotAllowed {
        command: String,
    },
    ZeroDivisionError,
    TooLargeNumber,
}
