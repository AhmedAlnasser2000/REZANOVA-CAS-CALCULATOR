// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The engine module's build identity (W0C-1 PORT1, spec §6): the FNV-1a 64 hash of the sources it is built from (as
//! the input binder's, `rezanova-input-wasm/fingerprint.rs`), passed as `REQ_SOURCE_FNV`; and, for WebAssembly, the
//! module imports its memory so the loader sets the maximum (spec §7), and the preview listener `req_preview`
//! (PORT2b, spec §6).

const SOURCES: &[&str] = &[
    "rezanova-alloc/Cargo.toml",
    "rezanova-alloc/src",
    "rezanova-bigint/Cargo.toml",
    "rezanova-bigint/src",
    "rezanova-contract/Cargo.toml",
    "rezanova-contract/src",
    "rezanova-display/Cargo.toml",
    "rezanova-display/src",
    "rezanova-equation/Cargo.toml",
    "rezanova-equation/src",
    "rezanova-equation-wasm/Cargo.toml",
    "rezanova-equation-wasm/build.rs",
    "rezanova-equation-wasm/src",
];

fn fnv(hash: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

fn walk(dir: &std::path::Path, rel: &str, out: &mut Vec<(String, Vec<u8>)>) {
    for entry in std::fs::read_dir(dir).expect("a readable source tree") {
        let entry = entry.expect("a readable entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = format!("{rel}/{name}");
        if entry.file_type().expect("a file type").is_dir() {
            walk(&entry.path(), &rel, out);
        } else if name.ends_with(".rs") {
            out.push((rel, std::fs::read(entry.path()).expect("a readable source")));
        }
    }
}

fn main() {
    let manifest = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let crates = manifest.parent().expect("the crate sits in crates/").to_path_buf();
    let mut files = Vec::new();
    for source in SOURCES {
        let path = crates.join(source);
        println!("cargo::rerun-if-changed={}", path.display());
        if path.is_dir() {
            walk(&path, source, &mut files);
        } else {
            files.push(((*source).to_string(), std::fs::read(&path).expect("a readable source")));
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for (name, bytes) in &files {
        fnv(&mut hash, name.as_bytes());
        fnv(&mut hash, &[0]);
        // CR LF read as LF, so a Windows checkout hashes as a Linux one does.
        for (i, &b) in bytes.iter().enumerate() {
            if !(b == b'\r' && bytes.get(i + 1) == Some(&b'\n')) {
                fnv(&mut hash, &[b]);
            }
        }
        fnv(&mut hash, &[0]);
    }
    println!("cargo::rustc-env=REQ_SOURCE_FNV={hash:016x}");
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo::rustc-link-arg-cdylib=--import-memory");
    }
}
