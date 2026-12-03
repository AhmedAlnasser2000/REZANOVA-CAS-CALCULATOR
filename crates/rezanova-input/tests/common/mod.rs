//! Test helpers: a small JSON reader of our own (no outside crates), the round-trip check, and the s-expression of
//! a source string.

#![allow(dead_code)]

use rezanova_input::sexp::sexp;
use rezanova_input::{parse_math, print};

/// A JSON value.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// The value at `key` of an object.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_array(&self) -> &[Json] {
        match self {
            Json::Array(items) => items,
            _ => &[],
        }
    }
}

/// Parses a JSON document; panics on malformed input (test data only).
pub fn parse_json(src: &str) -> Json {
    let mut p = JsonParser {
        s: src.as_bytes(),
        i: 0,
        src,
    };
    let v = p.value();
    p.ws();
    assert_eq!(p.i, p.s.len(), "trailing JSON");
    v
}

struct JsonParser<'a> {
    s: &'a [u8],
    src: &'a str,
    i: usize,
}

impl JsonParser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) {
        self.ws();
        assert_eq!(self.s[self.i], c, "JSON: expected {:?} at {}", c as char, self.i);
        self.i += 1;
    }

    fn value(&mut self) -> Json {
        self.ws();
        match self.s[self.i] {
            b'{' => {
                self.i += 1;
                let mut fields = Vec::new();
                self.ws();
                if self.s[self.i] == b'}' {
                    self.i += 1;
                    return Json::Object(fields);
                }
                loop {
                    self.ws();
                    let k = self.string();
                    self.eat(b':');
                    fields.push((k, self.value()));
                    self.ws();
                    self.i += 1;
                    if self.s[self.i - 1] == b'}' {
                        return Json::Object(fields);
                    }
                }
            }
            b'[' => {
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if self.s[self.i] == b']' {
                    self.i += 1;
                    return Json::Array(items);
                }
                loop {
                    items.push(self.value());
                    self.ws();
                    self.i += 1;
                    if self.s[self.i - 1] == b']' {
                        return Json::Array(items);
                    }
                }
            }
            b'"' => Json::String(self.string()),
            b't' => {
                self.i += 4;
                Json::Bool(true)
            }
            b'f' => {
                self.i += 5;
                Json::Bool(false)
            }
            b'n' => {
                self.i += 4;
                Json::Null
            }
            _ => {
                let start = self.i;
                while self.i < self.s.len() && matches!(self.s[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                {
                    self.i += 1;
                }
                Json::Number(self.src[start..self.i].into())
            }
        }
    }

    fn string(&mut self) -> String {
        self.eat(b'"');
        let mut out = String::new();
        loop {
            let c = self.src[self.i..].chars().next().expect("unterminated JSON string");
            self.i += c.len_utf8();
            match c {
                '"' => return out,
                '\\' => {
                    let e = self.s[self.i];
                    self.i += 1;
                    match e {
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            let hex = &self.src[self.i..self.i + 4];
                            self.i += 4;
                            let mut code = u32::from_str_radix(hex, 16).expect("JSON \\u");
                            if (0xD800..0xDC00).contains(&code) {
                                let low = u32::from_str_radix(&self.src[self.i + 2..self.i + 6], 16).expect("JSON \\u");
                                self.i += 6;
                                code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                            }
                            out.push(char::from_u32(code).expect("JSON code point"));
                        }
                        other => out.push(other as char),
                    }
                }
                c => out.push(c),
            }
        }
    }
}

/// The s-expression of a source, or `error <class>`.
pub fn read(src: &str) -> String {
    match parse_math(src) {
        Ok(n) => sexp(&n),
        Err(e) => format!("error {}", e.kind.class()),
    }
}

/// Checks the round trip of a source that parses: printing and reading again gives the same tree, and printing is
/// idempotent. Returns the canonical LaTeX.
pub fn round_trip(src: &str) -> String {
    let tree = parse_math(src).unwrap_or_else(|e| panic!("{src:?} does not parse: {e:?}"));
    let printed = print(&tree);
    let again = parse_math(&printed).unwrap_or_else(|e| panic!("{src:?} printed as {printed:?}, which fails: {e:?}"));
    assert_eq!(again, tree, "{src:?} printed as {printed:?} reads differently");
    assert_eq!(print(&again), printed, "{src:?}: printing is not idempotent");
    printed
}
