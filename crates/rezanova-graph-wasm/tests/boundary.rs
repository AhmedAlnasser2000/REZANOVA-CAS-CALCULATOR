// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The boundary's store and batch call (K1 specification G6), natively: what a frame sends and receives, the
//! refusals, the limits, and the properties of the frame interface. The exports only pass bytes to this code.

use rezanova_graph::base::tape::MAX_INSTRUCTIONS;
use rezanova_graph_wasm::store::{
    BAD_BATCH, EVALUATION_REFUSED, MAX_TAPES, NO_SUCH_TAPE, NOT_MADE_FOR, NOT_UTF8, Refusal, SHORTEN, STORE_FULL,
    Store, TAPE_REFUSED,
};

/// The ring max(√(x²+y²) − 1, 0.5 − √(x²+y²)) plus the parameter a.
const RING: &str = r#"{"contract":"rezanova-graph/tape","version":1,"symbols":[{"name":"x","kind":"box"},{"name":"y","kind":"box"},{"name":"a","kind":"parameter"}],"code":[["symbol",0],["pown",0,2],["symbol",1],["pown",2,2],["add",1,3],["sqrt",4],["number","1"],["sub",5,6],["number","0.5"],["sub",8,5],["max",7,9],["symbol",2],["add",10,11]],"result":12}"#;
const ONE: &str = r#"{"contract":"rezanova-graph/tape","version":1,"symbols":[],"code":[["number","1"]],"result":0}"#;

fn batch(flags: u32, parameters: &[f64], boxes: &[&[f64]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&flags.to_le_bytes());
    bytes.extend_from_slice(&(boxes.len() as u32).to_le_bytes());
    parameters
        .iter()
        .chain(boxes.iter().flat_map(|bounds| bounds.iter()))
        .for_each(|x| bytes.extend_from_slice(&x.to_le_bytes()));
    bytes
}

/// One box of an answer: its elements as (lower, upper, decoration, differentiable), its shortened handle, its note.
#[derive(Debug, PartialEq)]
struct Answer {
    elements: Vec<(f64, f64, u32, u32)>,
    handle: u32,
    note: u32,
}

fn answers(bytes: &[u8]) -> (u32, Vec<Answer>) {
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let f64_at = |at: usize| f64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
    let (count, kind) = (u32_at(0), u32_at(4));
    let mut at = 8;
    let mut out = Vec::new();
    for _ in 0..count {
        let (length, handle, note) = (u32_at(at), u32_at(at + 4), u32_at(at + 8));
        assert_eq!(u32_at(at + 12), 0);
        at += 16;
        let elements = (0..length)
            .map(|k| at + 24 * k as usize)
            .map(|e| (f64_at(e), f64_at(e + 8), u32_at(e + 16), u32_at(e + 20)))
            .collect();
        at += 24 * length as usize;
        out.push(Answer { elements, handle, note });
    }
    assert_eq!(at, bytes.len(), "the answer has no bytes left over");
    (kind, out)
}

fn status<T: std::fmt::Debug>(result: Result<T, Refusal>) -> u32 {
    result.expect_err("a refusal").status
}

#[test]
fn a_frame_sends_boxes_and_receives_enclosures() {
    let mut store = Store::new();
    let ring = store.load(RING.as_bytes()).unwrap();
    assert_eq!((ring, store.held()), (1, 1));
    let boxes: [&[f64]; 3] = [&[2.0, 3.0, 2.0, 3.0], &[0.7, 0.75, 0.0, 0.05], &[0.9, 1.1, 0.0, 0.1]];
    let (kind, got) = answers(&store.evaluate(ring, &batch(0, &[0.0], &boxes)).unwrap());
    assert_eq!((kind, got.len()), (0, 3));
    // Outside the ring: positive, common, differentiable. Inside the band: negative. Across the circle: undecided.
    assert!(got[0].elements[0].0 > 0.0 && got[0].elements[0].2 == 4 && got[0].elements[0].3 == 1);
    assert!(got[1].elements[0].1 < 0.0);
    assert!(got[2].elements[0].0 < 0.0 && got[2].elements[0].1 > 0.0);
    // Without the flag no shortened tape is made.
    assert!(got.iter().all(|answer| answer.handle == 0 && answer.note == 0) && store.held() == 1);
    // A moving slider changes the parameter and nothing else: the enclosure moves by exactly that.
    let (_, moved) = answers(&store.evaluate(ring, &batch(0, &[0.5], &boxes)).unwrap());
    assert_eq!(moved[1].elements[0].1, got[1].elements[0].1 + 0.5);
    // No boxes: an answer of none.
    assert_eq!(
        answers(&store.evaluate(ring, &batch(0, &[0.0], &[])).unwrap()),
        (0, vec![])
    );
}

#[test]
fn shortened_tapes_are_made_on_request_and_valid_only_where_they_were_made() {
    let mut store = Store::new();
    let ring = store.load(RING.as_bytes()).unwrap();
    let cell: &[f64] = &[2.0, 3.0, 2.0, 3.0];
    let undecided: &[f64] = &[0.7, 0.8, 0.0, 0.05];
    let (_, got) = answers(
        &store
            .evaluate(ring, &batch(SHORTEN, &[0.0], &[cell, undecided]))
            .unwrap(),
    );
    // The far cell has a shorter tape; where the two sides of the maximum meet, there is none.
    assert_eq!((got[0].handle, got[1].handle, store.held()), (2, 0, 2));
    // Inside its cell the shortened tape answers with the full tape's elements.
    let inner: [&[f64]; 2] = [&[2.0, 2.5, 2.5, 3.0], &[2.25, 2.25, 2.75, 2.75]];
    let (_, full) = answers(&store.evaluate(ring, &batch(0, &[0.0], &inner)).unwrap());
    let (_, short) = answers(&store.evaluate(2, &batch(0, &[0.0], &inner)).unwrap());
    assert_eq!(full, short);
    // Outside its cell, or for another parameter value, it is refused, and the store is as before.
    assert_eq!(
        status(store.evaluate(2, &batch(0, &[0.0], &[&[1.5, 2.5, 2.0, 3.0]]))),
        NOT_MADE_FOR
    );
    for outside in [
        [2.5, 3.5, 2.0, 3.0],
        [2.0, 3.0, 1.5, 2.5],
        [2.0, 3.0, 2.5, 3.5],
        [2.0, 3.0, 2.0, f64::INFINITY],
    ] {
        assert_eq!(
            status(store.evaluate(2, &batch(0, &[0.0], &[&outside]))),
            NOT_MADE_FOR,
            "{outside:?}"
        );
    }
    assert_eq!(status(store.evaluate(2, &batch(0, &[0.25], &inner))), NOT_MADE_FOR);
    assert_eq!(status(store.evaluate(2, &batch(0, &[-0.0], &inner))), NOT_MADE_FOR);
    assert_eq!(store.held(), 2);
    assert!(store.evaluate(2, &batch(0, &[0.0], &inner)).is_ok());
    // The full tape is released; the shortened one lives until it is released itself.
    store.release(ring).unwrap();
    assert_eq!(status(store.evaluate(ring, &batch(0, &[0.0], &inner))), NO_SUCH_TAPE);
    assert!(store.evaluate(2, &batch(0, &[0.0], &inner)).is_ok());
    store.release(2).unwrap();
    assert_eq!((store.held(), status(store.release(2))), (0, NO_SUCH_TAPE));
}

#[test]
fn refusals_have_a_status_and_a_reason_and_leave_the_store_usable() {
    let mut store = Store::new();
    let ring = store.load(RING.as_bytes()).unwrap();
    let cell: &[f64] = &[0.0, 1.0, 0.0, 1.0];
    let reason = |result: Result<Vec<u8>, Refusal>| {
        let refusal = result.expect_err("a refusal");
        (refusal.status, refusal.reason)
    };
    assert_eq!(status(store.load(&[0xFF, 0xFE])), NOT_UTF8);
    let not_yet = store
        .load(
            ONE.replace(r#"["number","1"]"#, r#"["number","1"],["sin",0]"#)
                .as_bytes(),
        )
        .unwrap_err();
    assert_eq!(
        (not_yet.status, not_yet.reason.as_str()),
        (
            TAPE_REFUSED,
            r#"{"reason":"tape","detail":"not-yet","instruction":1,"part":"K2"}"#
        )
    );
    assert_eq!(status(store.load(b"[1,")), TAPE_REFUSED);
    assert_eq!(
        reason(store.evaluate(99, &batch(0, &[0.0], &[cell]))),
        (NO_SUCH_TAPE, r#"{"reason":"no-such-tape","handle":99}"#.into())
    );
    assert_eq!(status(store.evaluate(0, &batch(0, &[0.0], &[cell]))), NO_SUCH_TAPE);
    // A batch of the wrong length, with an unknown flag, or with a box that is not an interval.
    assert_eq!(status(store.evaluate(ring, &[0, 0])), BAD_BATCH);
    assert_eq!(
        status(store.evaluate(ring, &batch(0, &[0.0], &[&[0.0, 1.0]]))),
        BAD_BATCH
    );
    // Bytes left over after the boxes.
    let mut longer = batch(0, &[0.0], &[cell]);
    longer.extend_from_slice(&[0; 8]);
    assert_eq!(status(store.evaluate(ring, &longer)), BAD_BATCH);
    assert_eq!(status(store.evaluate(ring, &batch(0, &[], &[cell]))), BAD_BATCH);
    assert_eq!(status(store.evaluate(ring, &batch(2, &[0.0], &[cell]))), BAD_BATCH);
    assert_eq!(
        reason(store.evaluate(ring, &batch(0, &[0.0], &[cell, &[1.0, 0.0, 0.0, 1.0]]))),
        (BAD_BATCH, r#"{"reason":"batch","detail":"box","box":1}"#.into())
    );
    assert_eq!(
        status(store.evaluate(ring, &batch(0, &[0.0], &[&[f64::NAN, 1.0, 0.0, 1.0]]))),
        BAD_BATCH
    );
    // A count that does not fit the bytes, however large.
    let mut lying = batch(0, &[0.0], &[cell]);
    lying[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(status(store.evaluate(ring, &lying)), BAD_BATCH);
    // A parameter that is not a number.
    assert_eq!(
        reason(store.evaluate(ring, &batch(0, &[f64::NAN], &[cell]))),
        (
            EVALUATION_REFUSED,
            r#"{"reason":"evaluation","detail":"parameter","parameter":0}"#.into()
        )
    );
    // After all of it the store holds what it held and answers.
    assert_eq!(store.held(), 1);
    assert!(store.evaluate(ring, &batch(0, &[0.0], &[cell])).is_ok());
    // A tape at the limit of instructions is loaded; the limit is read from the constant.
    let many = vec![r#"["number","1"]"#; MAX_INSTRUCTIONS + 1].join(",");
    assert_eq!(
        status(store.load(ONE.replace(r#"["number","1"]"#, &many).as_bytes())),
        TAPE_REFUSED
    );
}

#[test]
fn a_full_store_refuses_and_evicts_nothing() {
    let mut store = Store::new();
    let ring = store.load(RING.as_bytes()).unwrap();
    for _ in 1..MAX_TAPES - 1 {
        store.load(ONE.as_bytes()).unwrap();
    }
    assert_eq!(store.held(), MAX_TAPES - 1);
    // Room for one shortened tape: a batch that would make two is refused whole, and nothing is added.
    let cell: &[f64] = &[2.0, 3.0, 2.0, 3.0];
    assert_eq!(
        status(store.evaluate(ring, &batch(SHORTEN, &[0.0], &[cell, cell]))),
        STORE_FULL
    );
    assert_eq!(store.held(), MAX_TAPES - 1);
    // A batch that makes one fits; then the store is full, for a load too.
    let (_, got) = answers(&store.evaluate(ring, &batch(SHORTEN, &[0.0], &[cell])).unwrap());
    assert_eq!((got[0].handle as usize, store.held()), (MAX_TAPES, MAX_TAPES));
    assert_eq!(status(store.load(ONE.as_bytes())), STORE_FULL);
    assert_eq!(
        status(store.evaluate(ring, &batch(SHORTEN, &[0.0], &[cell]))),
        STORE_FULL
    );
    // Without the flag the full store still answers, and the first tape is still the ring.
    assert!(store.evaluate(ring, &batch(0, &[0.0], &[cell])).is_ok());
    // Releasing one makes room for one, at the released place.
    store.release(5).unwrap();
    assert_eq!(store.load(ONE.as_bytes()), Ok(5));
}

/// The calls of a moving picture, each as (parameter, boxes).
fn frames() -> Vec<(f64, Vec<[f64; 4]>)> {
    let cells = |shift: f64| {
        vec![
            [2.0 + shift, 3.0 + shift, 2.0, 3.0],
            [0.7 + shift, 0.75 + shift, 0.0, 0.05],
            [-1.0, 1.0 + shift, -1.0, 1.0],
        ]
    };
    vec![
        (0.0, cells(0.0)),
        (0.125, cells(0.0)),
        (-3.5, cells(0.0)),
        (-3.5, cells(0.25)),
        (-3.5, cells(-1.5)),
        (1e300, cells(2.0)),
    ]
}

fn call(store: &mut Store, handle: u32, flags: u32, frame: &(f64, Vec<[f64; 4]>)) -> Vec<u8> {
    let boxes: Vec<&[f64]> = frame.1.iter().map(|cell| &cell[..]).collect();
    let answer = store.evaluate(handle, &batch(flags, &[frame.0], &boxes)).unwrap();
    // The caller releases the shortened tapes of a frame before the next one.
    for made in answers(&answer).1.iter().filter(|a| a.handle != 0) {
        store.release(made.handle).unwrap();
    }
    answer
}

#[test]
fn a_long_lived_instance_answers_as_a_fresh_one() {
    for flags in [0, SHORTEN] {
        let mut lived = Store::new();
        let ring = lived.load(RING.as_bytes()).unwrap();
        for frame in frames() {
            let from_lived = call(&mut lived, ring, flags, &frame);
            let mut fresh = Store::new();
            let ring = fresh.load(RING.as_bytes()).unwrap();
            assert_eq!(from_lived, call(&mut fresh, ring, flags, &frame), "frame {frame:?}");
        }
        assert_eq!(lived.held(), 1);
    }
}

#[test]
fn two_instances_answer_an_interleaved_sequence_alike() {
    let (mut first, mut second) = (Store::new(), Store::new());
    let (ring_1, ring_2) = (
        first.load(RING.as_bytes()).unwrap(),
        second.load(RING.as_bytes()).unwrap(),
    );
    let frames = frames();
    let mut from_first = Vec::new();
    // The first instance runs ahead by one frame; the second follows.
    for (k, frame) in frames.iter().enumerate() {
        from_first.push(call(&mut first, ring_1, SHORTEN, frame));
        if k > 0 {
            assert_eq!(call(&mut second, ring_2, SHORTEN, &frames[k - 1]), from_first[k - 1]);
        }
    }
}

#[test]
fn a_list_and_its_notes_are_answered() {
    let mut store = Store::new();
    let list = r#"{"contract":"rezanova-graph/tape","version":1,"symbols":[{"name":"x","kind":"box"},{"name":"n","kind":"parameter"}],"code":[["number","0"],["number","0.5"],["symbol",1],["range",0,1,2],["symbol",0],["mul",3,4]],"result":5}"#;
    let handle = store.load(list.as_bytes()).unwrap();
    let (kind, got) = answers(
        &store
            .evaluate(handle, &batch(0, &[1.0], &[&[2.0, 2.0], &[-1.0, 1.0]]))
            .unwrap(),
    );
    assert_eq!(kind, 1);
    assert_eq!(got[0].elements, [(0.0, 0.0, 4, 1), (1.0, 1.0, 4, 1), (2.0, 2.0, 4, 1)]);
    assert_eq!(
        got[1].elements,
        [(0.0, 0.0, 4, 1), (-0.5, 0.5, 4, 1), (-1.0, 1.0, 4, 1)]
    );
    // A range that goes the other way: a list of no elements.
    assert_eq!(
        answers(&store.evaluate(handle, &batch(0, &[-1.0], &[&[2.0, 2.0]])).unwrap()).1[0].elements,
        []
    );
    // A range of too many elements is refused for these parameter values only.
    assert_eq!(
        status(store.evaluate(handle, &batch(0, &[1e9], &[&[2.0, 2.0]]))),
        EVALUATION_REFUSED
    );
    let index = r#"{"contract":"rezanova-graph/tape","version":1,"symbols":[{"name":"n","kind":"parameter"}],"code":[["numbers",["10","20","30"]],["symbol",0],["index",0,1]],"result":2}"#;
    let handle = store.load(index.as_bytes()).unwrap();
    let at = |store: &mut Store, n: f64| {
        answers(&store.evaluate(handle, &batch(0, &[n], &[&[]])).unwrap())
            .1
            .remove(0)
    };
    assert_eq!(
        at(&mut store, 2.0),
        Answer {
            elements: vec![(20.0, 20.0, 4, 1)],
            handle: 0,
            note: 0
        }
    );
    // No value: the bounds +∞ and −∞, nothing claimed, and the note says which case it is.
    assert_eq!(
        at(&mut store, 2.5),
        Answer {
            elements: vec![(f64::INFINITY, f64::NEG_INFINITY, 1, 0)],
            handle: 0,
            note: 1
        }
    );
    assert_eq!(
        at(&mut store, 4.0),
        Answer {
            elements: vec![(f64::INFINITY, f64::NEG_INFINITY, 1, 0)],
            handle: 0,
            note: 2
        }
    );
}
