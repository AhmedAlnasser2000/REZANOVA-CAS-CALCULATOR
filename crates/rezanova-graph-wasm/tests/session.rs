// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The scripted session of `tests/session.txt`, replayed natively (K1 specification G6): every call's status and the
//! digest of its output equal the pinned lines of `tests/session-expected.txt`. `tools/graph-kernel-parity.mjs`
//! replays the same script through the WebAssembly module's exports against the same lines, so the boundary answers
//! with identical bytes natively and in both WebAssembly builds.

use rezanova_graph_wasm::store::{OK, Refusal, Store};

const SCRIPT: &str = include_str!("session.txt");
const EXPECTED: &str = include_str!("session-expected.txt");

/// FNV-1a, 64 bits.
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

fn number(text: &str) -> f64 {
    match text {
        "inf" => f64::INFINITY,
        "-inf" => f64::NEG_INFINITY,
        "nan" => f64::NAN,
        other => other.parse().unwrap_or_else(|_| panic!("{other} is not a number")),
    }
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(',').filter(|part| !part.is_empty()).map(number).collect()
}

/// The bytes of one `evaluate` line's batch.
fn batch(flags: &str, parameters: &str, boxes: &str) -> Vec<u8> {
    let boxes: Vec<Vec<f64>> = boxes.split(';').map(numbers).collect();
    // "a;b" is two boxes and ";" is one box without bounds; no text at all is no box.
    let count = if boxes.len() == 1 && boxes[0].is_empty() {
        0
    } else if boxes.iter().all(Vec::is_empty) {
        1
    } else {
        boxes.len()
    };
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&flags.parse::<u32>().unwrap().to_le_bytes());
    bytes.extend_from_slice(&(count as u32).to_le_bytes());
    let parameters = if parameters == "-" {
        Vec::new()
    } else {
        numbers(parameters)
    };
    parameters
        .iter()
        .chain(boxes.iter().flatten())
        .for_each(|x| bytes.extend_from_slice(&x.to_le_bytes()));
    bytes
}

fn hexadecimal(text: &str) -> Vec<u8> {
    (0..text.len() / 2)
        .map(|k| u8::from_str_radix(&text[2 * k..2 * k + 2], 16).unwrap())
        .collect()
}

fn outcome(result: Result<Vec<u8>, Refusal>) -> String {
    let (status, out) = match result {
        Ok(out) => (OK, out),
        Err(refusal) => (refusal.status, refusal.reason.into_bytes()),
    };
    format!("{status} {:016x}", digest(&out))
}

#[test]
fn the_session_gives_the_pinned_answers() {
    let mut store = Store::new();
    let mut lines = Vec::new();
    for line in SCRIPT.lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let (call, rest) = line.split_once(' ').unwrap_or((line, ""));
        let words: Vec<&str> = rest.split(' ').collect();
        lines.push(match call {
            "load" => outcome(store.load(rest.as_bytes()).map(|handle| handle.to_le_bytes().to_vec())),
            "release" => outcome(store.release(rest.parse().unwrap()).map(|()| Vec::new())),
            "evaluate" => outcome(store.evaluate(words[0].parse().unwrap(), &batch(words[1], words[2], words[3]))),
            "raw" => outcome(store.evaluate(words[0].parse().unwrap(), &hexadecimal(words[1]))),
            other => panic!("{other} is not a call of the session"),
        });
    }
    let expected: Vec<&str> = EXPECTED.lines().collect();
    assert!(lines == expected, "the session's answers are:\n{}", lines.join("\n"));
}
