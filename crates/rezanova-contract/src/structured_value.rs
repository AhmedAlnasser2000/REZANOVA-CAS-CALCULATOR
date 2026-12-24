// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The size check of a JSON-compatible value (port of `inspectJsonCompatibleStructuredValue`,
//! `src/lib/result-contract/structured-value.ts`): values are counted depth first in key order, the root at level 1;
//! the first value past the node bound, or deeper than the depth bound, refuses it, and then the length of its
//! `JSON.stringify` text in UTF-8 bytes. The root must be an object. A [`Json`] holds only JSON values, so TypeScript's
//! other refusals (cycles, functions, class instances) cannot occur, except a number that is not finite. TypeScript's
//! failure path is not kept: no caller reads it.

use crate::json::Json;
use crate::limits::{Failure, Limits, Reason};

/// What an accepted value measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inspection {
    /// Every value, the root included.
    pub node_count: usize,
    /// The deepest level reached.
    pub depth: usize,
    /// The length of its text in UTF-8 bytes.
    pub byte_length: usize,
}

/// Checks `value` against `limits`; `label` begins the messages, as in TypeScript.
pub fn inspect(value: &Json, label: &str, limits: Limits) -> Result<Inspection, Failure> {
    if !matches!(value, Json::Object(_)) {
        return Err(Failure {
            reason: Reason::InvalidRoot,
            message: format!("{label} must be a plain object."),
        });
    }
    let mut node_count = 0usize;
    let mut deepest = 0usize;
    // Explicit stack in visiting order: children are pushed in reverse so the first is visited first.
    let mut stack: Vec<(&Json, usize)> = vec![(value, 1)];
    while let Some((v, depth)) = stack.pop() {
        node_count += 1;
        deepest = deepest.max(depth);
        if node_count > limits.max_nodes {
            return Err(Failure {
                reason: Reason::NodeLimit,
                message: format!("{label} exceeds the {} node limit.", limits.max_nodes),
            });
        }
        if depth > limits.max_depth {
            return Err(Failure {
                reason: Reason::DepthLimit,
                message: format!("{label} exceeds the {} level depth limit.", limits.max_depth),
            });
        }
        match v {
            Json::Number(x) if !x.is_finite() => {
                return Err(Failure {
                    reason: Reason::NonFiniteNumber,
                    message: format!("{label} numbers must be finite."),
                });
            }
            Json::Array(items) => stack.extend(items.iter().rev().map(|x| (x, depth + 1))),
            Json::Object(pairs) => stack.extend(pairs.iter().rev().map(|(_, x)| (x, depth + 1))),
            _ => {}
        }
    }
    let byte_length = value.to_text().len();
    if byte_length > limits.max_bytes {
        return Err(Failure {
            reason: Reason::ByteLimit,
            message: format!("{label} exceeds the {} byte limit.", limits.max_bytes),
        });
    }
    Ok(Inspection {
        node_count,
        depth: deepest,
        byte_length,
    })
}

/// The size of a value, whatever the bounds.
pub fn measure(value: &Json) -> Inspection {
    let mut size = Inspection {
        node_count: 0,
        depth: 0,
        byte_length: value.to_text().len(),
    };
    let mut stack: Vec<(&Json, usize)> = vec![(value, 1)];
    while let Some((v, depth)) = stack.pop() {
        size.node_count += 1;
        size.depth = size.depth.max(depth);
        match v {
            Json::Array(items) => stack.extend(items.iter().map(|x| (x, depth + 1))),
            Json::Object(pairs) => stack.extend(pairs.iter().map(|(_, x)| (x, depth + 1))),
            _ => {}
        }
    }
    size
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    fn limits(max_nodes: usize, max_depth: usize, max_bytes: usize) -> Limits {
        Limits {
            max_nodes,
            max_depth,
            max_bytes,
        }
    }

    #[test]
    fn counts_as_typescript_counts() {
        // inspectJsonCompatibleStructuredValue(JSON.parse(text), …) in Node 24: nodeCount 6, depth 4, byteLength 29.
        let v = parse(r#"{"a":[1,{"b":"é"}],"c":null}"#).expect("parse");
        let size = Inspection {
            node_count: 6,
            depth: 4,
            byte_length: 29,
        };
        assert_eq!(inspect(&v, "Canonical result", Limits::DEFAULT), Ok(size));
        assert_eq!(measure(&v), size);
    }

    #[test]
    fn refuses_at_the_first_value_past_a_bound() {
        // Each case as Node 24 answers it for {"a":[[1]],"b":2,"c":3} (6 values, depth 4, 23 bytes).
        let v = parse(r#"{"a":[[1]],"b":2,"c":3}"#).expect("parse");
        let ok = |n, d, b| inspect(&v, "X", limits(n, d, b)).is_ok();
        let refused = |n, d, b| {
            let e = inspect(&v, "X", limits(n, d, b)).expect_err("refused");
            (e.reason, e.message)
        };
        assert!(ok(6, 64, 100) && ok(6, 4, 100) && ok(6, 4, 23));
        assert_eq!(
            refused(5, 64, 100),
            (Reason::NodeLimit, "X exceeds the 5 node limit.".to_string())
        );
        assert_eq!(
            refused(6, 3, 100),
            (Reason::DepthLimit, "X exceeds the 3 level depth limit.".to_string())
        );
        assert_eq!(
            refused(6, 4, 22),
            (Reason::ByteLimit, "X exceeds the 22 byte limit.".to_string())
        );
        let e = inspect(&Json::Array(vec![Json::int(1)]), "X", Limits::DEFAULT).expect_err("root");
        assert_eq!(
            (e.reason, e.message.as_str()),
            (Reason::InvalidRoot, "X must be a plain object.")
        );
        let nan = Json::Object(vec![("x".into(), Json::Number(f64::NAN))]);
        assert_eq!(
            inspect(&nan, "X", Limits::DEFAULT).expect_err("nan").reason,
            Reason::NonFiniteNumber
        );
    }

    #[test]
    fn the_node_bound_wins_over_the_depth_bound_on_the_same_value() {
        // The 3rd value is past 2 nodes and at level 3 > 2: TypeScript checks the node bound first (Node 24).
        let v = parse(r#"{"a":[1]}"#).expect("parse");
        assert_eq!(
            inspect(&v, "X", limits(2, 2, 100)).expect_err("both").reason,
            Reason::NodeLimit
        );
    }
}
