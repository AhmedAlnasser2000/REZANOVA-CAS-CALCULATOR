// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Typed reading errors. Nothing is ever dropped or guessed: input the reader does not understand stops the row
//! with one of these, naming the construct and the byte range of the source it came from.

use alloc::format;
use alloc::string::String;

use crate::text::{command, delimiter, math};

/// What went wrong while reading a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// The row holds no mathematics.
    Empty,
    /// A LaTeX command the input language does not know (the name, without the backslash).
    UnknownCommand(String),
    /// A LaTeX environment (`\begin{…}`) the input language does not read.
    UnsupportedEnvironment(String),
    /// A character the input language does not read.
    UnsupportedChar(char),
    /// An opening delimiter that is never closed (the delimiter as written).
    Unclosed(String),
    /// A closing delimiter with nothing open (as written).
    UnexpectedClose(String),
    /// A closing delimiter that does not match the opening one.
    Mismatched {
        /// The opening delimiter as written.
        open: String,
        /// The closing delimiter as written.
        close: String,
    },
    /// `\left` or `\right` followed by something that is not a delimiter.
    BadDelimiter(String),
    /// A term is missing: an operator with nothing after it, or a row that starts with an operator. `found` says
    /// what came instead.
    ExpectedOperand {
        /// What was found where the term should be.
        found: String,
    },
    /// Something that cannot continue the row here.
    Unexpected(String),
    /// A command missing one of its arguments (the command, with its backslash).
    MissingArgument(String),
    /// An empty slot where mathematics is required (which slot).
    EmptySlot(&'static str),
    /// Two superscripts, two subscripts, or primes after a superscript on one base (the script character).
    DoubleScript(char),
    /// A script with nothing before it (the script character).
    ScriptWithoutBase(char),
    /// `{}` scripts (pre-scripts) not followed by a symbol.
    PreScriptsWithoutSymbol,
    /// A style command (`\mathrm`, `\operatorname`, …) holding something other than letters or one Greek letter
    /// (the command, with its backslash).
    BadStyleContent(String),
    /// A malformed in-token marker (`\htmlData{…}`), with the reason.
    BadMarker(String),
    /// `@` not followed by a name.
    BadInline,
    /// A number with more than two primes (′ is arcminutes and ″ arcseconds).
    TooManyPrimes,
    /// A quantifier (∀, ∃) whose variable part is not followed by `:`.
    ExpectedColon,
    /// Terms nested deeper than [`crate::MAX_DEPTH`] levels.
    TooDeep,
    /// A declaration row with an unknown keyword.
    UnknownKeyword(String),
    /// A declared name that is not a name, with what was found.
    BadName(String),
    /// A guard that is not one of the grammar's forms, with the reason.
    BadGuard(String),
    /// A set that is not one of the grammar's domains, with the reason.
    BadDomain(String),
    /// A bare ℕ, which is never stored (ℕ₀ or ℕ≥1).
    BareNaturals,
    /// An item of a `where` clause that is not a relation.
    NotARelation,
    /// A `[…]` annotation that is malformed or misplaced, with the reason.
    BadAnnotation(String),
    /// A `function`, `sequence` or `field` signature that is malformed, with the reason.
    BadSignature(String),
    /// A `constant` row that is malformed, with the reason.
    BadConstant(String),
}

impl ErrorKind {
    /// A short, stable class name, used to group errors in reports.
    pub fn class(&self) -> &'static str {
        match self {
            ErrorKind::Empty => "empty",
            ErrorKind::UnknownCommand(_) => "unknown-command",
            ErrorKind::UnsupportedEnvironment(_) => "unsupported-environment",
            ErrorKind::UnsupportedChar(_) => "unsupported-char",
            ErrorKind::Unclosed(_) => "unclosed",
            ErrorKind::UnexpectedClose(_) => "unexpected-close",
            ErrorKind::Mismatched { .. } => "mismatched",
            ErrorKind::BadDelimiter(_) => "bad-delimiter",
            ErrorKind::ExpectedOperand { .. } => "expected-operand",
            ErrorKind::Unexpected(_) => "unexpected",
            ErrorKind::MissingArgument(_) => "missing-argument",
            ErrorKind::EmptySlot(_) => "empty-slot",
            ErrorKind::DoubleScript(_) => "double-script",
            ErrorKind::ScriptWithoutBase(_) => "script-without-base",
            ErrorKind::PreScriptsWithoutSymbol => "pre-scripts-without-symbol",
            ErrorKind::BadStyleContent(_) => "bad-style-content",
            ErrorKind::BadMarker(_) => "bad-marker",
            ErrorKind::BadInline => "bad-inline",
            ErrorKind::TooManyPrimes => "too-many-primes",
            ErrorKind::ExpectedColon => "expected-colon",
            ErrorKind::TooDeep => "too-deep",
            ErrorKind::UnknownKeyword(_) => "unknown-keyword",
            ErrorKind::BadName(_) => "bad-name",
            ErrorKind::BadGuard(_) => "bad-guard",
            ErrorKind::BadDomain(_) => "bad-domain",
            ErrorKind::BareNaturals => "bare-naturals",
            ErrorKind::NotARelation => "not-a-relation",
            ErrorKind::BadAnnotation(_) => "bad-annotation",
            ErrorKind::BadSignature(_) => "bad-signature",
            ErrorKind::BadConstant(_) => "bad-constant",
        }
    }

    /// A plain-English message.
    pub fn message(&self) -> String {
        match self {
            ErrorKind::Empty => "The row is empty.".into(),
            ErrorKind::UnknownCommand(name) => {
                format!("{} is not part of the input language.", command(&format!("\\{name}")))
            }
            ErrorKind::UnsupportedEnvironment(name) => format!("The {name} environment is not read in equations."),
            ErrorKind::UnsupportedChar(c) => format!("The character “{c}” is not read in equations."),
            ErrorKind::Unclosed(open) => sentence(&format!("{} is never closed", delimiter(open))),
            ErrorKind::UnexpectedClose(close) => sentence(&format!("{} closes nothing", delimiter(close))),
            ErrorKind::Mismatched { open, close } => {
                sentence(&format!("{} cannot be closed by {}", delimiter(open), delimiter(close)))
            }
            ErrorKind::BadDelimiter(what) => sentence(&format!("{what} is not a delimiter")),
            ErrorKind::ExpectedOperand { found } => format!("A term is missing: found {found}."),
            ErrorKind::Unexpected(what) => sentence(&format!("{what} cannot appear here")),
            ErrorKind::MissingArgument(cmd) => format!("{} is missing an argument.", command(cmd)),
            ErrorKind::EmptySlot(slot) => format!("The {slot} is empty."),
            ErrorKind::DoubleScript(c) => format!("Two {} on one base; group them with braces.", script_name(*c)),
            ErrorKind::ScriptWithoutBase(c) => format!("A {} needs something before it.", script_name(*c)),
            ErrorKind::PreScriptsWithoutSymbol => "Scripts written before a symbol need that symbol after them.".into(),
            ErrorKind::BadStyleContent(cmd) => format!("{} holds letters or one Greek letter only.", command(cmd)),
            ErrorKind::BadMarker(reason) => format!("Malformed token marker: {reason}."),
            ErrorKind::BadInline => "@ needs a name right after it.".into(),
            ErrorKind::TooManyPrimes => "A number takes at most two primes (′ arcminutes, ″ arcseconds).".into(),
            ErrorKind::ExpectedColon => "A quantifier needs : after its variable.".into(),
            ErrorKind::TooDeep => format!("Terms are nested more than {} levels deep.", crate::MAX_DEPTH),
            ErrorKind::UnknownKeyword(word) if word.chars().all(char::is_alphanumeric) => {
                format!("{word} is not a declaration keyword.")
            }
            ErrorKind::UnknownKeyword(word) => format!("{} is not a declaration keyword.", math(word)),
            ErrorKind::BadName(found) if found.trim().is_empty() => {
                "A declared name is a letter with optional primes and subscript; found nothing.".into()
            }
            ErrorKind::BadName(found) => {
                format!(
                    "A declared name is a letter with optional primes and subscript; found {}.",
                    math(found)
                )
            }
            ErrorKind::BadGuard(reason) => format!("Malformed guard: {reason}."),
            ErrorKind::BadDomain(reason) => format!("Malformed set: {reason}."),
            ErrorKind::BareNaturals => "A bare ℕ is ambiguous: write ℕ₀ (from 0) or ℕ≥1 (from 1).".into(),
            ErrorKind::NotARelation => "A where clause holds relations only.".into(),
            ErrorKind::BadAnnotation(reason) => format!("Malformed annotation: {reason}."),
            // A full sentence (PAGE-FIX): the reason says what to write, without "Malformed signature".
            ErrorKind::BadSignature(reason) => sentence(reason),
            ErrorKind::BadConstant(reason) => format!("Malformed constant row: {reason}."),
        }
    }
}

/// A reason as a sentence: its first letter capitalised and a full stop.
fn sentence(reason: &str) -> String {
    let mut chars = reason.chars();
    match chars.next() {
        Some(first) => format!("{}{}.", first.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

fn script_name(c: char) -> &'static str {
    match c {
        '_' => "subscripts",
        '\'' => "primes after a superscript",
        _ => "superscripts",
    }
}

/// A reading error and the byte range of the source it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// What went wrong.
    pub kind: ErrorKind,
    /// The first byte of the offending source.
    pub start: usize,
    /// One past the last byte of the offending source.
    pub end: usize,
}

impl ParseError {
    /// An error over `start..end`.
    pub fn new(kind: ErrorKind, start: usize, end: usize) -> ParseError {
        ParseError { kind, start, end }
    }
}
