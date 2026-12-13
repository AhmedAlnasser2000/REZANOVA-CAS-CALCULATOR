// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The shared result-document bounds (port of `src/lib/result-contract/limits.ts`).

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
