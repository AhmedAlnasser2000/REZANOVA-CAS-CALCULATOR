// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The JavaScript behaviours the printers rely on, kept exactly: `BigInt(string)`, `String.prototype.trim`'s white
//! space, `localeCompare` on symbol names, and `Number(bigint)`.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

pub use rezanova_contract::binder_text::is_js_whitespace;

/// `BigInt(text)`: surrounding white space ignored, empty text is 0, `[+-]digits` in decimal, or unsigned `0x`, `0o`,
/// `0b` literals; anything else is JavaScript's `SyntaxError` (`None`).
pub fn bigint_from_string(text: &str) -> Option<BigInt> {
    let s = text.trim_matches(is_js_whitespace);
    if s.is_empty() {
        return Some(BigInt::from(0i64));
    }
    let radix = match s.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => return s.parse::<BigInt>().ok(),
    };
    let digits = &s[2..];
    if digits.is_empty() {
        return None;
    }
    let mut out = BigInt::from(0i64);
    for c in digits.chars() {
        let d = c.to_digit(radix)?;
        out = out * BigInt::from(radix as i64) + BigInt::from(d as i64);
    }
    Some(out)
}

/// `Number(n)` for a BigInt: the nearest double (ties to even), ±Infinity past the largest.
pub fn bigint_to_number(n: &BigInt) -> f64 {
    n.to_string_decimal().parse::<f64>().unwrap_or(f64::NAN)
}

/// ICU's root collation weights for the characters of a symbol name: `_` before digits before letters, letters
/// case-blind at the first level; at the third, lowercase before uppercase.
fn primary(c: char) -> u32 {
    match c {
        '_' => 1,
        '0'..='9' => 10 + (c as u32 - '0' as u32),
        'a'..='z' => 100 + (c as u32 - 'a' as u32),
        'A'..='Z' => 100 + (c as u32 - 'A' as u32),
        _ => 1_000 + c as u32,
    }
}

fn tertiary(c: char) -> u32 {
    u32::from(c.is_ascii_uppercase())
}

/// `a.localeCompare(b)` in V8 with the default (`en-US`) locale, for symbol names (`[A-Za-z][A-Za-z0-9_]*`, as the
/// Equation grammar's names are): ICU compares the first-level weights of the whole strings (a prefix first), then
/// the case of each character. Other characters are ordered after these by code point, which no name reaches.
pub fn locale_compare(a: &str, b: &str) -> Ordering {
    let pa = a.chars().map(primary);
    let pb = b.chars().map(primary);
    pa.cmp(pb)
        .then_with(|| a.chars().map(tertiary).cmp(b.chars().map(tertiary)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bigint_strings_as_javascript_reads_them() {
        let n = |s: &str| bigint_from_string(s).map(|v| v.to_string_decimal());
        for (s, want) in [
            ("12", Some("12")),
            ("-12", Some("-12")),
            ("+7", Some("7")),
            ("007", Some("7")),
            ("-0", Some("0")),
            ("", Some("0")),
            ("  \u{feff}", Some("0")),
            (" 5\n", Some("5")),
            ("0x1f", Some("31")),
            ("0b101", Some("5")),
            ("0o17", Some("15")),
            ("-0x1", None),
            ("0x", None),
            ("1.5", None),
            ("1e3", None),
            ("abc", None),
        ] {
            assert_eq!(n(s).as_deref(), want, "{s:?}");
        }
    }

    #[test]
    fn names_sort_as_v8_sorts_them() {
        // [...names].sort((p, q) => p.localeCompare(q)) in Node 24 (en-US).
        let mut names = vec![
            "b", "A", "a", "B", "x_1", "x1", "x", "X", "r_10", "r_2", "ab", "aB", "Ab", "_a", "a_b", "a0", "a_", "aa",
            "Z", "z", "t", "T1", "t1", "t_1", "x_10", "x2", "alpha", "Alpha", "beta",
        ];
        names.sort_by(|p, q| locale_compare(p, q));
        assert_eq!(
            names,
            [
                "_a", "a", "A", "a_", "a_b", "a0", "aa", "ab", "aB", "Ab", "alpha", "Alpha", "b", "B", "beta", "r_10",
                "r_2", "t", "t_1", "t1", "T1", "x", "X", "x_1", "x_10", "x1", "x2", "z", "Z"
            ]
        );
        assert_eq!(locale_compare("a", "a"), Ordering::Equal);
    }

    #[test]
    fn numbers_from_bigints() {
        assert_eq!(bigint_to_number(&BigInt::from(-3i64)), -3.0);
        let big = bigint_from_string("9007199254740993").expect("big");
        assert_eq!(bigint_to_number(&big), 9007199254740992.0);
    }
}
