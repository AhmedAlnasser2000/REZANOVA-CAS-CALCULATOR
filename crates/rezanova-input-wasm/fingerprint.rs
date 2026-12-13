// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The binder's build identity (W0B-2 CONTRACT1; docs/architecture/equation/w0b2-contract1-spec.md §4): one FNV-1a 64
// hash over the sources the binder is built from, so the same sources give the same identity on every machine and any
// change gives a new one. `build.rs` includes this file to compute it, and the crate's tests include it to test it.
// Plain functions only: no dependencies, usable from a build script.

/// The source trees and files whose contents make the binder, relative to `crates/` (the bigint crate reads numbers).
pub const SOURCES: &[&str] = &[
    "rezanova-bigint/Cargo.toml",
    "rezanova-bigint/src",
    "rezanova-input/Cargo.toml",
    "rezanova-input/src",
    "rezanova-input-wasm/Cargo.toml",
    "rezanova-input-wasm/build.rs",
    "rezanova-input-wasm/fingerprint.rs",
    "rezanova-input-wasm/src",
];

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn fnv(hash: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(FNV_PRIME);
    }
}

/// The hash of named files: sorted by name, each name and its contents with CR LF read as LF, so a Windows checkout
/// hashes as a Linux one does.
pub fn fingerprint(files: &[(String, Vec<u8>)]) -> u64 {
    let mut sorted: Vec<&(String, Vec<u8>)> = files.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let mut hash = FNV_OFFSET;
    for (name, bytes) in sorted {
        fnv(&mut hash, name.as_bytes());
        fnv(&mut hash, &[0]);
        let mut i = 0;
        while i < bytes.len() {
            if !(bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n')) {
                fnv(&mut hash, &bytes[i..=i]);
            }
            i += 1;
        }
        fnv(&mut hash, &[0]);
    }
    hash
}

/// Every source file under `crates_dir` that [`SOURCES`] names (`.rs` files in the trees), with its path relative to
/// `crates_dir` written with `/`.
pub fn collect(crates_dir: &std::path::Path) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    fn walk(dir: &std::path::Path, rel: &str, out: &mut Vec<(String, Vec<u8>)>) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let rel = format!("{rel}/{name}");
            if entry.file_type()?.is_dir() {
                walk(&entry.path(), &rel, out)?;
            } else if name.ends_with(".rs") {
                out.push((rel, std::fs::read(entry.path())?));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    for source in SOURCES {
        let path = crates_dir.join(source);
        if path.is_dir() {
            walk(&path, source, &mut out)?;
        } else {
            out.push(((*source).to_string(), std::fs::read(&path)?));
        }
    }
    Ok(out)
}
