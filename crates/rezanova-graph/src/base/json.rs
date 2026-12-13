// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Graphing's own JSON reader (K1 specification G5): the text of a tape, read into a tree of values.
//!
//! It reads standard JSON and nothing more, in one loop with an explicit stack, so no input can exhaust the call
//! stack; nesting beyond [`MAX_DEPTH`] is refused. A number is kept as its text, because the tape's numbers are
//! exact. An object keeps its members in order and refuses a repeated key.

use alloc::string::String;
use alloc::vec::Vec;

/// The deepest nesting of arrays and objects that is read. A tape needs four levels.
pub const MAX_DEPTH: usize = 16;

/// A JSON value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A number, as written.
    Number(String),
    /// A string, with its escapes resolved.
    String(String),
    /// An array.
    Array(Vec<Json>),
    /// An object: its members in the order written, no key twice.
    Object(Vec<(String, Json)>),
}

/// Why a text is not read, and the byte index where reading stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonError {
    /// The byte index in the text.
    pub at: usize,
    /// What is wrong there.
    pub kind: JsonErrorKind,
}

/// What is wrong with a JSON text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonErrorKind {
    /// The text ends inside a value.
    UnexpectedEnd,
    /// A byte that cannot stand here.
    UnexpectedByte,
    /// Nesting deeper than [`MAX_DEPTH`].
    TooDeep,
    /// A number that is not written as JSON writes numbers.
    BadNumber,
    /// A string with a raw control byte, a bad escape or a broken surrogate pair.
    BadString,
    /// A key that the same object already has.
    RepeatedKey,
    /// Something other than white space after the value.
    TrailingText,
}

impl Json {
    /// The member of an object with this key.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(members) => members.iter().find(|(name, _)| name == key).map(|(_, value)| value),
            _ => None,
        }
    }

    /// The elements of an array.
    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(elements) => Some(elements),
            _ => None,
        }
    }

    /// The text of a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(text) => Some(text),
            _ => None,
        }
    }

    /// A number written as a whole number without sign, fraction or exponent, when it fits.
    pub fn as_index(&self) -> Option<usize> {
        match self {
            Json::Number(text) if text.bytes().all(|b| b.is_ascii_digit()) => text.parse().ok(),
            _ => None,
        }
    }

    /// A number written as a whole number, with an optional minus sign, when it fits.
    pub fn as_whole(&self) -> Option<i64> {
        match self {
            Json::Number(text)
                if text
                    .strip_prefix('-')
                    .unwrap_or(text)
                    .bytes()
                    .all(|b| b.is_ascii_digit()) =>
            {
                text.parse().ok()
            }
            _ => None,
        }
    }
}

/// A container that is being read.
enum Open {
    Array(Vec<Json>),
    /// The members so far, and the key whose value is being read.
    Object(Vec<(String, Json)>, Option<String>),
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn fail<T>(&self, kind: JsonErrorKind) -> Result<T, JsonError> {
        Err(JsonError { at: self.at, kind })
    }

    fn skip_space(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn expect(&mut self, byte: u8) -> Result<(), JsonError> {
        match self.peek() {
            Some(found) if found == byte => {
                self.at += 1;
                Ok(())
            }
            Some(_) => self.fail(JsonErrorKind::UnexpectedByte),
            None => self.fail(JsonErrorKind::UnexpectedEnd),
        }
    }

    fn word(&mut self, word: &[u8], value: Json) -> Result<Json, JsonError> {
        if self.bytes[self.at..].starts_with(word) {
            self.at += word.len();
            Ok(value)
        } else {
            self.fail(JsonErrorKind::UnexpectedByte)
        }
    }

    /// `-? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?`
    fn number(&mut self) -> Result<Json, JsonError> {
        let start = self.at;
        let digits = |reader: &mut Self| {
            let from = reader.at;
            while reader.peek().is_some_and(|b| b.is_ascii_digit()) {
                reader.at += 1;
            }
            reader.at - from
        };
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        let whole_from = self.at;
        let whole = digits(self);
        if whole == 0 || (whole > 1 && self.bytes[whole_from] == b'0') {
            return self.fail(JsonErrorKind::BadNumber);
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            if digits(self) == 0 {
                return self.fail(JsonErrorKind::BadNumber);
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if digits(self) == 0 {
                return self.fail(JsonErrorKind::BadNumber);
            }
        }
        let text = core::str::from_utf8(&self.bytes[start..self.at]).expect("a number is ASCII");
        Ok(Json::Number(String::from(text)))
    }

    fn hex4(&mut self) -> Result<u32, JsonError> {
        let mut value = 0;
        for _ in 0..4 {
            let digit = match self.peek() {
                Some(byte) => (byte as char).to_digit(16),
                None => return self.fail(JsonErrorKind::UnexpectedEnd),
            };
            let Some(digit) = digit else {
                return self.fail(JsonErrorKind::BadString);
            };
            value = value * 16 + digit;
            self.at += 1;
        }
        Ok(value)
    }

    fn string(&mut self) -> Result<String, JsonError> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let start = self.at;
            while self.peek().is_some_and(|b| b != b'"' && b != b'\\' && b >= 0x20) {
                self.at += 1;
            }
            // The input is a `str`, and the run stops only at ASCII bytes, so it is whole characters.
            out.push_str(core::str::from_utf8(&self.bytes[start..self.at]).expect("a run of a string is UTF-8"));
            match self.peek() {
                None => return self.fail(JsonErrorKind::UnexpectedEnd),
                Some(b'"') => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.at += 1;
                    let escape = self.peek();
                    self.at += 1;
                    out.push(match escape {
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        Some(b'/') => '/',
                        Some(b'b') => '\u{8}',
                        Some(b'f') => '\u{c}',
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'u') => self.escaped_character()?,
                        Some(_) => {
                            self.at -= 1;
                            return self.fail(JsonErrorKind::BadString);
                        }
                        None => {
                            self.at -= 1;
                            return self.fail(JsonErrorKind::UnexpectedEnd);
                        }
                    });
                }
                Some(_) => return self.fail(JsonErrorKind::BadString),
            }
        }
    }

    /// The character of a `\uXXXX` escape whose four digits come next, with its low surrogate when it has one.
    fn escaped_character(&mut self) -> Result<char, JsonError> {
        let first = self.hex4()?;
        let code = if (0xD800..0xDC00).contains(&first) {
            if !self.bytes[self.at..].starts_with(b"\\u") {
                return self.fail(JsonErrorKind::BadString);
            }
            self.at += 2;
            let second = self.hex4()?;
            if !(0xDC00..0xE000).contains(&second) {
                return self.fail(JsonErrorKind::BadString);
            }
            0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
        } else {
            first
        };
        match char::from_u32(code) {
            Some(character) => Ok(character),
            None => self.fail(JsonErrorKind::BadString),
        }
    }
}

/// Reads one JSON value from a text; nothing but white space may follow it.
pub fn read(text: &str) -> Result<Json, JsonError> {
    let mut reader = Reader {
        bytes: text.as_bytes(),
        at: 0,
    };
    let mut open: Vec<Open> = Vec::new();
    let value = loop {
        // Read one value, or open a container.
        reader.skip_space();
        let mut value = match reader.peek() {
            None => return reader.fail(JsonErrorKind::UnexpectedEnd),
            Some(b'[' | b'{') if open.len() == MAX_DEPTH => return reader.fail(JsonErrorKind::TooDeep),
            Some(b'[') => {
                reader.at += 1;
                reader.skip_space();
                if reader.peek() != Some(b']') {
                    open.push(Open::Array(Vec::new()));
                    continue;
                }
                reader.at += 1;
                Json::Array(Vec::new())
            }
            Some(b'{') => {
                reader.at += 1;
                reader.skip_space();
                if reader.peek() != Some(b'}') {
                    open.push(Open::Object(Vec::new(), None));
                    read_key(&mut reader, &mut open)?;
                    continue;
                }
                reader.at += 1;
                Json::Object(Vec::new())
            }
            Some(b'"') => Json::String(reader.string()?),
            Some(b't') => reader.word(b"true", Json::Bool(true))?,
            Some(b'f') => reader.word(b"false", Json::Bool(false))?,
            Some(b'n') => reader.word(b"null", Json::Null)?,
            Some(b'-' | b'0'..=b'9') => reader.number()?,
            Some(_) => return reader.fail(JsonErrorKind::UnexpectedByte),
        };
        // Put the value into the innermost open container, closing every container that it completes.
        let finished = loop {
            let Some(container) = open.last_mut() else {
                break Some(value);
            };
            match container {
                Open::Array(elements) => elements.push(value),
                Open::Object(members, key) => members.push((key.take().expect("a value follows its key"), value)),
            }
            reader.skip_space();
            let closes = matches!(container, Open::Array(_)) && reader.peek() == Some(b']')
                || matches!(container, Open::Object(..)) && reader.peek() == Some(b'}');
            if !closes {
                reader.expect(b',')?;
                if matches!(container, Open::Object(..)) {
                    read_key(&mut reader, &mut open)?;
                }
                break None;
            }
            reader.at += 1;
            value = match open.pop().expect("the container is open") {
                Open::Array(elements) => Json::Array(elements),
                Open::Object(members, _) => Json::Object(members),
            };
        };
        if let Some(value) = finished {
            break value;
        }
    };
    reader.skip_space();
    if reader.at != reader.bytes.len() {
        return reader.fail(JsonErrorKind::TrailingText);
    }
    Ok(value)
}

/// Reads `"key" :` into the innermost open object.
fn read_key(reader: &mut Reader, open: &mut [Open]) -> Result<(), JsonError> {
    reader.skip_space();
    let at = reader.at;
    let name = reader.string()?;
    let Some(Open::Object(members, key)) = open.last_mut() else {
        unreachable!("a key is read into an object")
    };
    if members.iter().any(|(existing, _)| *existing == name) {
        return Err(JsonError {
            at,
            kind: JsonErrorKind::RepeatedKey,
        });
    }
    *key = Some(name);
    reader.skip_space();
    reader.expect(b':')
}
