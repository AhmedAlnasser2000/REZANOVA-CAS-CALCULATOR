// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! In-token markers: data stored inside one token's own LaTeX, so it survives editing, moving, copy and paste, undo
//! and round trips (spec §11; units spec §13 and §16). MathLive 0.108.3 keeps `\htmlData{<data>}{<body>}` intact.
//!
//! | Marker | Data | Body | Meaning |
//! | --- | --- | --- | --- |
//! | meaning | `sym=<id>` | one symbol | the symbol's meaning for this occurrence (`\htmlData{sym=elementary-charge}{e}`) |
//! | unit | `unit=<id>` | the unit's display | a unit from the registry (`\htmlData{unit=km}{\mathrm{km}}`) |
//! | uncertainty | `unc=std`, `unc=exp,k=<k>` or `unc=bnd` | `\pm` | a standard uncertainty, an expanded one with its coverage factor, or bounds |
//!
//! Ids are ASCII letters, digits, `-`, `_` and `.`; a coverage factor is a positive exact decimal.

use crate::text::mention;
use alloc::format;
use alloc::string::{String, ToString};

use crate::tree::UncKind;

/// A parsed marker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Marker {
    /// `sym=<id>`
    Sym(String),
    /// `unit=<id>`
    Unit(String),
    /// `unc=…`
    Unc(UncKind),
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// Whether `k` is a positive exact decimal (digits, optionally a point and digits).
fn valid_factor(k: &str) -> bool {
    let (int, frac) = k.split_once('.').unwrap_or((k, ""));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    digits(int)
        && (frac.is_empty() && !k.ends_with('.') || digits(frac))
        && k.bytes().any(|b| b.is_ascii_digit() && b != b'0')
}

/// Parses a marker's data, or gives the reason it is malformed.
pub fn parse_marker(data: &str) -> Result<Marker, String> {
    let data = data.trim();
    let (key, value) = data
        .split_once('=')
        .ok_or_else(|| format!("expected key=value, found {}", mention(data)))?;
    let value = value.trim();
    match key.trim() {
        "sym" | "unit" if !valid_id(value) => Err(format!("{} is not a valid id", mention(value))),
        "sym" => Ok(Marker::Sym(value.into())),
        "unit" => Ok(Marker::Unit(value.into())),
        "unc" => {
            let mut parts = value.split(',').map(str::trim);
            let kind = parts.next().unwrap_or("");
            let rest: alloc::vec::Vec<&str> = parts.collect();
            match (kind, rest.as_slice()) {
                ("std", []) => Ok(Marker::Unc(UncKind::Standard)),
                ("bnd", []) => Ok(Marker::Unc(UncKind::Bounds)),
                ("exp", [k]) => match k.split_once('=').map(|(a, b)| (a.trim(), b.trim())) {
                    Some(("k", f)) if valid_factor(f) => Ok(Marker::Unc(UncKind::Expanded(f.into()))),
                    _ => Err(format!(
                        "an expanded uncertainty needs k=<positive decimal>, found {}",
                        mention(k)
                    )),
                },
                ("exp", []) => Err("an expanded uncertainty needs its coverage factor k".into()),
                _ => Err(format!(
                    "unknown uncertainty kind {} (std, exp,k=… or bnd)",
                    mention(value)
                )),
            }
        }
        other => Err(format!("unknown marker key {} (sym, unit or unc)", mention(other))),
    }
}

/// A marker's data, canonically spelled.
pub fn marker_data(marker: &Marker) -> String {
    match marker {
        Marker::Sym(id) => format!("sym={id}"),
        Marker::Unit(id) => format!("unit={id}"),
        Marker::Unc(UncKind::Standard) => "unc=std".to_string(),
        Marker::Unc(UncKind::Bounds) => "unc=bnd".to_string(),
        Marker::Unc(UncKind::Expanded(k)) => format!("unc=exp,k={k}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_parse_and_print() {
        for data in [
            "sym=elementary-charge",
            "unit=km",
            "unit=deg_C",
            "unc=std",
            "unc=bnd",
            "unc=exp,k=2",
            "unc=exp,k=1.96",
        ] {
            let m = parse_marker(data).unwrap();
            assert_eq!(marker_data(&m), data);
        }
        assert_eq!(
            parse_marker(" unc = exp , k = 2 "),
            Ok(Marker::Unc(UncKind::Expanded("2".into())))
        );
        for bad in [
            "",
            "sym",
            "sym=",
            "sym=a b",
            "colour=red",
            "unc=exp",
            "unc=exp,k=0",
            "unc=exp,k=-1",
            "unc=exp,k=2.",
            "unc=std,k=2",
            "unc=sigma",
        ] {
            assert!(parse_marker(bad).is_err(), "{bad}");
        }
    }
}
