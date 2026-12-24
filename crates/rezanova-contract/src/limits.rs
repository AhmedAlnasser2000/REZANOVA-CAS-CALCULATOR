// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The shared result-document bounds (port of `src/lib/result-contract/limits.ts`).

use crate::structured_value::Inspection;

/// The most JSON values a document may hold.
pub const CANONICAL_RESULT_MAX_NODES: usize = 10_000;
/// The deepest nesting a document may have (the root is level 1).
pub const CANONICAL_RESULT_MAX_DEPTH: usize = 64;
/// The longest a document's `JSON.stringify` text may be, in UTF-8 bytes.
pub const CANONICAL_RESULT_MAX_BYTES: usize = 640_000;

/// Bounds for one check; [`Limits::DEFAULT`] are the shared ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most values.
    pub max_nodes: usize,
    /// The deepest nesting.
    pub max_depth: usize,
    /// The longest text in bytes.
    pub max_bytes: usize,
}

impl Limits {
    /// The shared bounds.
    pub const DEFAULT: Limits = Limits {
        max_nodes: CANONICAL_RESULT_MAX_NODES,
        max_depth: CANONICAL_RESULT_MAX_DEPTH,
        max_bytes: CANONICAL_RESULT_MAX_BYTES,
    };
}

/// Why a document is refused. Rust builds documents of the right shape, so only these can occur; TypeScript's
/// schema-7 validator checks every Rust document's shape (spec §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The value is not an object.
    InvalidRoot,
    /// More values than the bound.
    NodeLimit,
    /// Nested deeper than the bound.
    DepthLimit,
    /// A longer text than the bound.
    ByteLimit,
    /// A number that is not finite.
    NonFiniteNumber,
}

impl Reason {
    /// TypeScript's name for the reason.
    pub fn name(self) -> &'static str {
        match self {
            Reason::InvalidRoot => "invalid-root",
            Reason::NodeLimit => "node-limit",
            Reason::DepthLimit => "depth-limit",
            Reason::ByteLimit => "byte-limit",
            Reason::NonFiniteNumber => "non-finite-number",
        }
    }

    /// Whether it is one of the size reasons (`SIZE` in `result.ts`).
    pub fn is_size(self) -> bool {
        matches!(self, Reason::NodeLimit | Reason::DepthLimit | Reason::ByteLimit)
    }
}

/// A refused document: the reason and TypeScript's message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// Why.
    pub reason: Reason,
    /// The message TypeScript gives.
    pub message: String,
}

/// 12345 as "12,345".
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// How far a document is over a size bound, in a sentence for the page; `None` for the other reasons.
/// (`measured` is the size of the whole document, [`crate::structured_value::measure`].)
pub fn size_sentence(reason: Reason, measured: Inspection, limits: Limits) -> Option<String> {
    let (what, bound) = match reason {
        Reason::NodeLimit => (
            format!("It has {} values", grouped(measured.node_count)),
            limits.max_nodes,
        ),
        Reason::ByteLimit => (
            format!("It takes {} bytes", grouped(measured.byte_length)),
            limits.max_bytes,
        ),
        Reason::DepthLimit => (
            format!("It is nested {} levels deep", grouped(measured.depth)),
            limits.max_depth,
        ),
        Reason::InvalidRoot | Reason::NonFiniteNumber => return None,
    };
    Some(format!("{what}, and the limit is {}.", grouped(bound)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_said_with_its_limit() {
        let measured = Inspection {
            node_count: 1_234_567,
            depth: 70,
            byte_length: 640_001,
        };
        let say = |reason| size_sentence(reason, measured, Limits::DEFAULT);
        assert_eq!(
            say(Reason::NodeLimit).as_deref(),
            Some("It has 1,234,567 values, and the limit is 10,000.")
        );
        assert_eq!(
            say(Reason::ByteLimit).as_deref(),
            Some("It takes 640,001 bytes, and the limit is 640,000.")
        );
        assert_eq!(
            say(Reason::DepthLimit).as_deref(),
            Some("It is nested 70 levels deep, and the limit is 64.")
        );
        assert_eq!(say(Reason::NonFiniteNumber), None);
        assert_eq!([0, 999, 1_000, 100_000].map(grouped), ["0", "999", "1,000", "100,000"]);
    }
}
