// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The corpus of the repository's formulas through the boundary, natively (K1 specification G7a): every tape of
//! `rezanova-graph/tests/vectors/corpus/k1-corpus.json`, in both readings, is loaded, evaluated on its boxes in one
//! batch per parameter value, and released; the statuses and the output bytes of all calls give one digest, pinned
//! in `tests/corpus-digest.txt`. `tools/graph-kernel-parity.mjs` makes the same calls through the WebAssembly
//! module's exports against the same line, so the kernel answers the whole corpus with identical bytes natively,
//! for both digit sizes, and in both WebAssembly builds.

use rezanova_graph::base::json::{self, Json};
use rezanova_graph_wasm::store::{OK, Refusal, Store};

const CORPUS: &str = include_str!("../../rezanova-graph/tests/vectors/corpus/k1-corpus.json");
const PINNED: &str = include_str!("corpus-digest.txt");

/// FNV-1a, 64 bits, continued over several pieces.
fn digest(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

fn bits(hex: &str) -> [u8; 8] {
    u64::from_str_radix(hex, 16)
        .unwrap_or_else(|_| panic!("{hex} is not a double's bits"))
        .to_le_bytes()
}

fn texts<'a>(value: &'a Json, key: &str) -> Vec<&'a str> {
    value
        .get(key)
        .and_then(Json::as_array)
        .unwrap_or_else(|| panic!("no array member {key}"))
        .iter()
        .map(|entry| entry.as_str().unwrap())
        .collect()
}

/// One call's part of the digest: its status as four bytes, then its output.
fn call(hash: &mut u64, calls: &mut usize, result: Result<Vec<u8>, Refusal>) -> bool {
    let (status, out) = match result {
        Ok(out) => (OK, out),
        Err(refusal) => (refusal.status, refusal.reason.into_bytes()),
    };
    *hash = digest(digest(*hash, &status.to_le_bytes()), &out);
    *calls += 1;
    status == OK
}

/// Loads a tape, evaluates it on the boxes once per parameter value, and releases it.
fn replay(
    store: &mut Store,
    hash: &mut u64,
    calls: &mut usize,
    tape: &str,
    symbols: &[(String, bool)],
    boxes: &[&str],
    parameters: &[&str],
) {
    let loaded = store.load(tape.as_bytes());
    let handle = loaded.as_ref().ok().copied();
    if !call(hash, calls, loaded.map(|handle| handle.to_le_bytes().to_vec())) {
        return;
    }
    let handle = handle.expect("a loaded tape has a handle");
    let box_names: Vec<&str> = symbols.iter().filter(|s| s.1).map(|s| s.0.as_str()).collect();
    let parameter_count = symbols.len() - box_names.len();
    let boxes = if box_names.is_empty() { &boxes[..1] } else { boxes };
    let values = if parameter_count > 0 {
        parameters
    } else {
        &parameters[..1]
    };
    for value in values {
        let mut batch = Vec::new();
        batch.extend_from_slice(&0u32.to_le_bytes());
        batch.extend_from_slice(&(boxes.len() as u32).to_le_bytes());
        for _ in 0..parameter_count {
            batch.extend_from_slice(&bits(value));
        }
        for cell in boxes {
            let bounds: Vec<&str> = cell.split(' ').collect();
            for name in &box_names {
                // `x` and `t` take a box's first range, every other variable its second.
                let first = if *name == "x" || *name == "t" { 0 } else { 2 };
                batch.extend_from_slice(&bits(bounds[first]));
                batch.extend_from_slice(&bits(bounds[first + 1]));
            }
        }
        call(hash, calls, store.evaluate(handle, &batch));
    }
    call(hash, calls, store.release(handle).map(|()| Vec::new()));
}

fn symbols_of(entry: &Json) -> Vec<(String, bool)> {
    entry
        .get("symbols")
        .and_then(Json::as_array)
        .expect("symbols")
        .iter()
        .map(|symbol| {
            let name = symbol.get("name").and_then(Json::as_str).expect("a symbol's name");
            let kind = symbol.get("kind").and_then(Json::as_str).expect("a symbol's kind");
            (name.to_string(), kind == "box")
        })
        .collect()
}

#[test]
fn the_corpus_through_the_boundary_gives_the_pinned_digest() {
    let corpus = json::read(CORPUS).expect("the corpus is JSON");
    let shared = texts(&corpus, "boxes");
    let parameters = texts(&corpus, "parameters");
    let mut store = Store::new();
    let (mut hash, mut calls) = (0xCBF2_9CE4_8422_2325u64, 0usize);
    for list in corpus.get("lists").and_then(Json::as_array).expect("lists") {
        let tape = list.get("tape").and_then(Json::as_str).expect("a list's tape");
        replay(
            &mut store,
            &mut hash,
            &mut calls,
            tape,
            &symbols_of(list),
            &shared,
            &parameters,
        );
    }
    for case in corpus.get("cases").and_then(Json::as_array).expect("cases") {
        let symbols = symbols_of(case);
        let boxes: Vec<&str> = shared.iter().copied().chain(texts(case, "boxes")).collect();
        for reading in ["typescript", "true"] {
            let tape = case.get(reading).and_then(Json::as_str).expect("a case's tape");
            replay(&mut store, &mut hash, &mut calls, tape, &symbols, &boxes, &parameters);
        }
    }
    assert_eq!(store.held(), 0, "every tape was released");
    assert_eq!(format!("{calls} {hash:016x}"), PINNED.trim());
}
