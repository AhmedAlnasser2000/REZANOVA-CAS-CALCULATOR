// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Test helpers: a small JSON reader of our own (no outside crates), the round-trip check, the s-expression of a
//! source string, and for the binder, rows from a compact form and the check of a bound problem's ranges and fixes.

#![allow(dead_code)]

use rezanova_input::bind::dump::dump;
use rezanova_input::bind::{Bound, Field, Location, RowInput, Rule, apply, bind};
use rezanova_input::sexp::sexp;
use rezanova_input::text::well_formed;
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

/// Rows from a compact form: a declaration row starts with `!`, then its keyword, its main field, and ` where ` with
/// its `where` field (a `constant` row: its name, `: ` and its meaning field); any other string is a math row.
pub fn rows(spec: &[&str]) -> Vec<RowInput> {
    spec.iter()
        .map(|s| match s.strip_prefix('!') {
            Some(rest) => {
                let (keyword, rest) = rest.split_once(' ').unwrap_or((rest, ""));
                if keyword == "constant" {
                    let (main, meaning) = rest.split_once(": ").unwrap_or((rest, ""));
                    return RowInput::Decl {
                        keyword: keyword.into(),
                        main: main.into(),
                        where_field: None,
                        meaning: Some(meaning.into()),
                    };
                }
                let (main, where_field) = match rest.split_once(" where ") {
                    Some((m, w)) => (m, Some(w.to_string())),
                    None => (rest, None),
                };
                RowInput::Decl {
                    keyword: keyword.into(),
                    main: main.into(),
                    where_field,
                    meaning: None,
                }
            }
            None => RowInput::Math(s.to_string()),
        })
        .collect()
}

/// The text of a location's field.
fn field<'a>(rows: &'a [RowInput], at: &Location) -> &'a str {
    match (&rows[at.row], at.field) {
        (RowInput::Math(t), Field::Main) => t,
        (RowInput::Decl { main, .. }, Field::Main) => main,
        (RowInput::Decl { where_field, .. }, Field::Where) => where_field.as_deref().unwrap_or(""),
        (RowInput::Decl { meaning, .. }, Field::Meaning) => meaning.as_deref().unwrap_or(""),
        (row, field) => panic!("{row:?} has no {field:?} field"),
    }
}

fn check_location(rows: &[RowInput], at: &Location, what: &str) {
    assert!(at.row < rows.len(), "{what}: row {} of {}", at.row, rows.len());
    let text = field(rows, at);
    assert!(at.start <= at.end && at.end <= text.len(), "{what}: {at:?} in {text:?}");
    assert!(
        text.is_char_boundary(at.start) && text.is_char_boundary(at.end),
        "{what}: {at:?} in {text:?}"
    );
}

/// How often a rule occurs, as a reading or a diagnostic.
fn occurrences(b: &Bound, rule: Rule) -> usize {
    b.readings.iter().filter(|r| r.rule == rule).count() + b.diagnostics.iter().filter(|d| d.rule == rule).count()
}

/// Checks a bound problem against its rows: every range lies inside its field on character boundaries, and every
/// fix applies cleanly (fixes that only move the cursor aside): the rows it gives read wherever the original rows
/// did, and bind with fewer occurrences of the rule the fix answers.
pub fn check_bound(rows: &[RowInput], b: &Bound) {
    let unreadable = occurrences(b, Rule::Unreadable);
    let fixes = b
        .readings
        .iter()
        .flat_map(|r| r.switches.iter().map(move |f| (r.rule, &r.at, f)))
        .chain(
            b.diagnostics
                .iter()
                .flat_map(|d| d.fixes.iter().map(move |f| (d.rule, &d.at, f))),
        );
    for (rule, at, fix) in fixes {
        let what = format!("{} {:?} in {rows:?}", rule.id(), fix.title);
        check_location(rows, at, &what);
        fix.edits.iter().for_each(|e| check_location(rows, &e.at, &what));
        if let Some(j) = &fix.jump {
            check_location(rows, j, &what);
            continue;
        }
        let fixed = apply(rows, fix);
        let again = bind(&fixed);
        assert!(
            occurrences(&again, Rule::Unreadable) <= unreadable,
            "{what}: gives unreadable rows {fixed:?}"
        );
        assert!(
            occurrences(&again, rule) < occurrences(b, rule),
            "{what}: {fixed:?} still has as many {}",
            rule.id()
        );
    }
    for d in &b.diagnostics {
        check_location(rows, &d.at, d.rule.id());
    }
    // Every text the page shows marks its maths, and the rules document says which rules give readings (W0B-1
    // WIRING1 part 1b).
    for r in &b.readings {
        assert!(r.rule.is_reading(), "{} gave a reading", r.rule.id());
        check_text(&r.text, r.rule.id());
        r.switches.iter().for_each(|s| check_text(&s.title, r.rule.id()));
    }
    for d in &b.diagnostics {
        assert!(!d.rule.is_reading(), "{} gave a diagnostic", d.rule.id());
        check_text(&d.message, d.rule.id());
        d.fixes.iter().for_each(|f| check_text(&f.title, d.rule.id()));
    }
}

/// A binder text (a message, a reading's text, a switch or fix title) keeps its maths inside `\(…\)`, so the page
/// renders the maths and prints the prose (W0B-1 WIRING1 part 1b; `rezanova_input::text`).
pub fn check_text(text: &str, what: &str) {
    if let Err(why) = well_formed(text) {
        panic!("{what}: {text:?} {why}");
    }
}

/// Binds the rows of a compact form, compares the dump with `want`, and checks the bound problem's ranges and fixes.
pub fn case(spec: &[&str], want: &str) {
    let input = rows(spec);
    let bound = bind(&input);
    assert_eq!(dump(&bound), want.trim_start(), "{spec:?}");
    check_bound(&input, &bound);
}
