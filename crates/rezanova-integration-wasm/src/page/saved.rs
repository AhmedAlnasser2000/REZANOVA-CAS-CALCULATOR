// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! New Integration's saved files from the switch to Rust on (Integration PORT4 G1), version 4:
//! `{"kind":"new-integration","version":4,"request":{"source","limits":{"work","allocation"}},"outcome","proof"}`,
//! the proof in Rust's own format as base64. Files of earlier versions are refused, never opened, checked or carried
//! forward: TypeScript's (owner, 2026-12-09) and version 3, whose proofs could hold the one-lattice factorization
//! evidence that PORT4 G4b1 retired (owner, 2026-12-10; one bump for every proof-format change of PORT4's pull
//! request).

use rezanova_contract::json::{Json, parse, utf16_len};
use rezanova_integration::contract::base64;
use rezanova_integration::proof::wire::DEFAULT_BOUNDS;

/// The largest saved file, in UTF-8 bytes and in UTF-16 units: 16 MiB.
pub const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;
/// The largest source, in UTF-8 bytes and in UTF-16 units: 64 KiB.
pub const MAX_SOURCE_BYTES: usize = 64 * 1024;
/// The saved-file version.
pub const VERSION: i64 = 4;

/// The message for a file saved before the switch to Rust.
pub const OLDER_FILE: &str = "This saved file is from an older version of New Integration and can't be opened. Solve the integral again and save it.";

/// A saved file's contents.
pub struct Saved {
    /// The typed source.
    pub source: String,
    /// The work and allocation budgets.
    pub limits: (u64, u64),
    /// `antiderivative`, `exponential-antiderivative` or `non-elementary`.
    pub outcome: String,
    /// The proof's bytes.
    pub proof: Vec<u8>,
}

/// Whether `source` is within the source bound.
pub fn bounded_source(source: &str) -> bool {
    source.len() <= MAX_SOURCE_BYTES && utf16_len(source) <= MAX_SOURCE_BYTES
}

/// The limits object `{work, allocation}`.
pub fn limits_json(limits: (u64, u64)) -> Json {
    Json::object(vec![
        ("work", Json::Number(limits.0 as f64)),
        ("allocation", Json::Number(limits.1 as f64)),
    ])
}

/// Reads `{work, allocation}`: exactly those keys, each a safe integer of at least 0.
pub fn read_limits(v: &Json) -> Option<(u64, u64)> {
    let pairs = v.as_object()?;
    if pairs.len() != 2 {
        return None;
    }
    let one = |key: &str| {
        v.get(key)
            .and_then(Json::as_safe_integer)
            .and_then(|n| u64::try_from(n).ok())
    };
    Some((one("work")?, one("allocation")?))
}

/// The file text for an answer.
pub fn write(source: &str, limits: (u64, u64), outcome: &str, proof: &str) -> String {
    Json::object(vec![
        ("kind", Json::str("new-integration")),
        ("version", Json::int(VERSION)),
        (
            "request",
            Json::object(vec![("source", Json::str(source)), ("limits", limits_json(limits))]),
        ),
        ("outcome", Json::str(outcome)),
        ("proof", Json::str(proof)),
    ])
    .to_text()
}

fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for (k, chunk) in bytes.chunks(4).enumerate() {
        let last = k + 1 == bytes.len() / 4;
        let pad = chunk.iter().rev().take_while(|&&c| c == b'=').count();
        if pad > 2 || (pad > 0 && !last) {
            return None;
        }
        let mut n = 0u32;
        for &c in &chunk[..4 - pad] {
            n = (n << 6) | u32::from(value(c)?);
        }
        n <<= 6 * pad as u32;
        let decoded = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&decoded[..3 - pad]);
    }
    // Canonical: encoding again gives the same text.
    (base64(&out) == text).then_some(out)
}

/// Reads a saved file, or the message for why it cannot be opened.
pub fn read(text: &str) -> Result<Saved, String> {
    let invalid = || "This is not a valid New Integration saved file.".to_string();
    if text.len() > MAX_FILE_BYTES || utf16_len(text) > MAX_FILE_BYTES {
        return Err("The saved file exceeds 16 MiB.".into());
    }
    let data = parse(text).map_err(|_| invalid())?;
    if data.get("kind").and_then(Json::as_str) != Some("new-integration") {
        return Err(invalid());
    }
    match data.get("version").and_then(Json::as_safe_integer) {
        Some(VERSION) => {}
        Some(v) if v < VERSION => return Err(OLDER_FILE.into()),
        _ => return Err(invalid()),
    }
    let keys: Vec<&str> = data
        .as_object()
        .unwrap_or_default()
        .iter()
        .map(|(k, _)| k.as_str())
        .collect();
    if keys != ["kind", "version", "request", "outcome", "proof"] {
        return Err(invalid());
    }
    let request = data.get("request").ok_or_else(invalid)?;
    let request_keys: Vec<&str> = request
        .as_object()
        .unwrap_or_default()
        .iter()
        .map(|(k, _)| k.as_str())
        .collect();
    if request_keys != ["source", "limits"] {
        return Err(invalid());
    }
    let source = request
        .get("source")
        .and_then(Json::as_str)
        .filter(|s| bounded_source(s))
        .ok_or_else(invalid)?;
    let limits = request.get("limits").and_then(read_limits).ok_or_else(invalid)?;
    let outcome = data.get("outcome").and_then(Json::as_str).ok_or_else(invalid)?;
    if !["antiderivative", "exponential-antiderivative", "non-elementary"].contains(&outcome) {
        return Err(invalid());
    }
    let proof = data
        .get("proof")
        .and_then(Json::as_str)
        .and_then(decode_base64)
        .ok_or_else(invalid)?;
    if proof.len() > DEFAULT_BOUNDS.bytes {
        return Err(invalid());
    }
    Ok(Saved {
        source: source.to_string(),
        limits,
        outcome: outcome.to_string(),
        proof,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_round_trips_and_older_or_broken_files_are_refused() {
        let text = write("\\int x\\,dx", (5, 7), "antiderivative", &base64(&[1, 2, 3, 250]));
        let saved = read(&text).expect("a version 4 file");
        assert_eq!(
            (saved.source.as_str(), saved.limits, saved.outcome.as_str(), saved.proof),
            ("\\int x\\,dx", (5, 7), "antiderivative", vec![1, 2, 3, 250])
        );
        let older = r#"{"kind":"new-integration","version":2,"request":{"source":"x","limits":{}},"normalization":{},"decision":{},"correspondence":null}"#;
        assert_eq!(read(older).err().unwrap(), OLDER_FILE);
        let third = text.replace("\"version\":4", "\"version\":3");
        assert_ne!(third, text);
        assert_eq!(read(&third).err().unwrap(), OLDER_FILE);
        assert!(read(&text.replace("\"proof\":\"AQID+g==\"", "\"proof\":\"AQID+g\"")).is_err());
        assert!(read(&text.replace("new-integration", "other")).is_err());
        assert!(read("not json").is_err());
        assert_eq!(decode_base64("AQID+g=="), Some(vec![1, 2, 3, 250]));
        assert_eq!(decode_base64("AQID+h=="), None);
    }
}
