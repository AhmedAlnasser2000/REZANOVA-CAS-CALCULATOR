// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A small JSON reader and writer for the boundary documents (`contract`). The crate depends only on
//! `rezanova-bigint`, so this is our own.
//!
//! - **The reader** is bounded: the bytes, the number of values, and the nesting (64 levels). Its recursion is
//!   bounded by that nesting, and every boundary document is shallow. Numbers must be integers, since documents
//!   carry exact rationals as strings.
//! - **The writer** is canonical: the caller fixes the key order, there are no spaces, and strings use the minimal
//!   escapes. Identical values therefore always give identical bytes.

use alloc::string::String;
use alloc::vec::Vec;

use crate::execution::{Code, Error, Res};

/// A parsed JSON value; objects keep their key order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// An integer.
    Int(i64),
    /// A string.
    Str(String),
    /// An array.
    Array(Vec<Value>),
    /// An object, in key order.
    Object(Vec<(String, Value)>),
}

/// The reader's bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonBounds {
    /// The most bytes.
    pub bytes: usize,
    /// The most values.
    pub values: usize,
    /// The deepest nesting.
    pub depth: usize,
}

/// The boundary documents' bounds: 16 MiB, 100,000 values, depth 64 (the TypeScript kernel's `INTEGRATION_BOUNDS`).
pub const JSON_BOUNDS: JsonBounds = JsonBounds {
    bytes: 16 * 1024 * 1024,
    values: 100_000,
    depth: 64,
};

fn bad(reason: &str) -> Error {
    Error {
        code: Code::InvalidInput,
        reason: reason.into(),
    }
}

struct Reader<'a> {
    s: &'a [u8],
    at: usize,
    values: usize,
    bounds: JsonBounds,
}

impl Reader<'_> {
    fn ws(&mut self) {
        while self.at < self.s.len() && matches!(self.s[self.at], b' ' | b'\t' | b'\n' | b'\r') {
            self.at += 1;
        }
    }
    fn eat(&mut self, c: u8) -> Res<()> {
        self.ws();
        if self.s.get(self.at) == Some(&c) {
            self.at += 1;
            Ok(())
        } else {
            Err(bad("malformed JSON"))
        }
    }
    fn literal(&mut self, word: &[u8], v: Value) -> Res<Value> {
        if self.s[self.at..].starts_with(word) {
            self.at += word.len();
            Ok(v)
        } else {
            Err(bad("malformed JSON literal"))
        }
    }
    /// A value whose containers sit `depth` levels deep (the document's outermost container is level 1).
    fn value(&mut self, depth: usize) -> Res<Value> {
        self.values += 1;
        if self.values > self.bounds.values {
            return Err(bad("JSON exceeds its value bound"));
        }
        self.ws();
        if matches!(self.s.get(self.at), Some(b'[' | b'{')) && depth > self.bounds.depth {
            return Err(bad("JSON exceeds its depth bound"));
        }
        match self.s.get(self.at) {
            Some(b'n') => self.literal(b"null", Value::Null),
            Some(b't') => self.literal(b"true", Value::Bool(true)),
            Some(b'f') => self.literal(b"false", Value::Bool(false)),
            Some(b'"') => Ok(Value::Str(self.string()?)),
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                self.ws();
                if self.s.get(self.at) == Some(&b']') {
                    self.at += 1;
                    return Ok(Value::Array(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.ws();
                    match self.s.get(self.at) {
                        Some(b',') => self.at += 1,
                        Some(b']') => {
                            self.at += 1;
                            return Ok(Value::Array(items));
                        }
                        _ => return Err(bad("malformed JSON array")),
                    }
                }
            }
            Some(b'{') => {
                self.at += 1;
                let mut fields = Vec::new();
                self.ws();
                if self.s.get(self.at) == Some(&b'}') {
                    self.at += 1;
                    return Ok(Value::Object(fields));
                }
                loop {
                    self.ws();
                    let key = self.string()?;
                    self.eat(b':')?;
                    fields.push((key, self.value(depth + 1)?));
                    self.ws();
                    match self.s.get(self.at) {
                        Some(b',') => self.at += 1,
                        Some(b'}') => {
                            self.at += 1;
                            return Ok(Value::Object(fields));
                        }
                        _ => return Err(bad("malformed JSON object")),
                    }
                }
            }
            Some(b'-' | b'0'..=b'9') => self.integer(),
            _ => Err(bad("malformed JSON value")),
        }
    }
    fn integer(&mut self) -> Res<Value> {
        let start = self.at;
        if self.s[self.at] == b'-' {
            self.at += 1;
        }
        while self.at < self.s.len() && self.s[self.at].is_ascii_digit() {
            self.at += 1;
        }
        if matches!(self.s.get(self.at), Some(b'.' | b'e' | b'E')) {
            return Err(bad("JSON numbers must be integers"));
        }
        let text = core::str::from_utf8(&self.s[start..self.at]).map_err(|_| bad("malformed JSON number"))?;
        text.parse::<i64>()
            .map(Value::Int)
            .map_err(|_| bad("malformed JSON integer"))
    }
    fn hex4(&mut self) -> Res<u32> {
        let h = self
            .s
            .get(self.at..self.at + 4)
            .ok_or_else(|| bad("malformed JSON escape"))?;
        self.at += 4;
        let t = core::str::from_utf8(h).map_err(|_| bad("malformed JSON escape"))?;
        u32::from_str_radix(t, 16).map_err(|_| bad("malformed JSON escape"))
    }
    fn string(&mut self) -> Res<String> {
        if self.s.get(self.at) != Some(&b'"') {
            return Err(bad("expected a JSON string"));
        }
        self.at += 1;
        let mut out = String::new();
        loop {
            let start = self.at;
            while self.at < self.s.len() && self.s[self.at] != b'"' && self.s[self.at] != b'\\' {
                if self.s[self.at] < 0x20 {
                    return Err(bad("control character in a JSON string"));
                }
                self.at += 1;
            }
            out.push_str(core::str::from_utf8(&self.s[start..self.at]).map_err(|_| bad("JSON is not UTF-8"))?);
            match self.s.get(self.at) {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.at += 1;
                    let e = *self.s.get(self.at).ok_or_else(|| bad("malformed JSON escape"))?;
                    self.at += 1;
                    let c = match e {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            let hi = self.hex4()?;
                            let code = if (0xd800..0xdc00).contains(&hi) {
                                if self.s.get(self.at..self.at + 2) != Some(b"\\u") {
                                    return Err(bad("lone JSON surrogate"));
                                }
                                self.at += 2;
                                let lo = self.hex4()?;
                                if !(0xdc00..0xe000).contains(&lo) {
                                    return Err(bad("lone JSON surrogate"));
                                }
                                0x10000 + ((hi - 0xd800) << 10) + (lo - 0xdc00)
                            } else {
                                hi
                            };
                            char::from_u32(code).ok_or_else(|| bad("invalid JSON escape"))?
                        }
                        _ => return Err(bad("malformed JSON escape")),
                    };
                    out.push(c);
                }
                _ => return Err(bad("unterminated JSON string")),
            }
        }
    }
}

/// Parses a whole JSON document within `bounds`.
pub fn parse(text: &str, bounds: JsonBounds) -> Res<Value> {
    if text.len() > bounds.bytes {
        return Err(bad("JSON exceeds its byte bound"));
    }
    let mut r = Reader {
        s: text.as_bytes(),
        at: 0,
        values: 0,
        bounds,
    };
    let v = r.value(1)?;
    r.ws();
    if r.at != r.s.len() {
        return Err(bad("trailing characters after JSON"));
    }
    Ok(v)
}

impl Value {
    /// The field `key` of an object.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    /// The string, if this is one.
    pub fn as_str(&self) -> Option<&str> {
        if let Value::Str(s) = self { Some(s) } else { None }
    }
    /// The integer, if this is one.
    pub fn as_int(&self) -> Option<i64> {
        if let Value::Int(n) = self { Some(*n) } else { None }
    }
    /// The items, if this is an array.
    pub fn as_array(&self) -> Option<&[Value]> {
        if let Value::Array(v) = self { Some(v) } else { None }
    }
}

/// Appends `s` as a canonical JSON string.
pub fn write_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&alloc::format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_writes_and_bounds() {
        let v = parse(
            r#" {"a":[1,-2,"x\u00e9\ud83d\ude00\n"],"b":{"c":null,"d":true}} "#,
            JSON_BOUNDS,
        )
        .unwrap();
        assert_eq!(v.get("a").unwrap().as_array().unwrap()[1], Value::Int(-2));
        assert_eq!(v.get("a").unwrap().as_array().unwrap()[2].as_str().unwrap(), "xé😀\n");
        assert_eq!(v.get("b").unwrap().get("d"), Some(&Value::Bool(true)));
        for bad in ["1.5", "[1,]", "{\"a\":1", "\"\\ud800\"", "[1] 2", "\"a\u{1}\"", "{1:2}"] {
            assert!(parse(bad, JSON_BOUNDS).is_err(), "{bad}");
        }
        let deep = alloc::format!("{}0{}", "[".repeat(64), "]".repeat(64));
        assert!(parse(&deep, JSON_BOUNDS).is_ok());
        let deeper = alloc::format!("{}0{}", "[".repeat(65), "]".repeat(65));
        assert!(parse(&deeper, JSON_BOUNDS).is_err());
        let many = alloc::format!("[{}]", ["0"; 10].join(","));
        assert!(
            parse(
                &many,
                JsonBounds {
                    values: 5,
                    ..JSON_BOUNDS
                }
            )
            .is_err()
        );
        let mut out = String::new();
        write_str(&mut out, "a\"b\\c\n\u{1}é");
        assert_eq!(out, "\"a\\\"b\\\\c\\n\\u0001é\"");
    }
}
