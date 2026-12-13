// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Computes the binder's build identity (W0B-2 CONTRACT1, spec §4): the FNV-1a 64 hash of its sources and the input
//! crate's version, passed to the crate as `RI_SOURCE_FNV` and `RI_INPUT_VERSION`.

include!("fingerprint.rs");

fn main() {
    let manifest =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let crates = manifest.parent().expect("the crate sits in crates/").to_path_buf();
    for source in SOURCES {
        println!("cargo::rerun-if-changed={}", crates.join(source).display());
    }
    let files = collect(&crates).expect("the binder's sources are readable");
    println!("cargo::rustc-env=RI_SOURCE_FNV={:016x}", fingerprint(&files));
    let toml =
        String::from_utf8(std::fs::read(crates.join("rezanova-input/Cargo.toml")).expect("the input crate's manifest"))
            .expect("the manifest is UTF-8");
    let version = toml
        .lines()
        .find_map(|l| l.strip_prefix("version = \"").and_then(|v| v.strip_suffix('"')))
        .expect("the input crate's manifest names its version");
    println!("cargo::rustc-env=RI_INPUT_VERSION={version}");
}
