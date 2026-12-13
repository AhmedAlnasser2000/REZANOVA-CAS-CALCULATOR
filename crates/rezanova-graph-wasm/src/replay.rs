// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A fixed replay of the kernel's rounding code (K1 specification G3), for one question: does the kernel return the
//! same bits natively and in both WebAssembly builds?
//!
//! The replay generates operands from a fixed seed, runs every rounding operation on them and folds every bit of
//! every result into one number. The native test pins that number (`tests/round-digest.txt`), and the check of the
//! WebAssembly modules compares theirs with it (`tools/graph-kernel-parity.mjs`). A second replay does the same for
//! the interval operations with their decorations (G4; `tests/interval-digest.txt`), and a third for tapes: loading,
//! evaluation, lists and shortening (G5; `tests/tape-digest.txt`). Each gate's number stays what that gate pinned. Whether the bounds are *right* is
//! not asked here: the kernel's own tests ask that, against the exact rationals.
//!
//! Nothing in the product module refers to this file, so it carries none of it; the export exists only in a build
//! with the test-only `harness` feature.

use core::ops::{Add, Div, Mul, Neg, Sub};

use rezanova_graph::base::evaluate::{Value, evaluate};
use rezanova_graph::base::shorten::shorten;
use rezanova_graph::base::tape::Tape;
use rezanova_graph::kernel::interval::{Decorated, Decoration, Interval};
use rezanova_graph::kernel::round::{self, Bounds};

/// The marker folded in for a result that is not defined.
const NOT_DEFINED: u64 = 0x6E6F_7420_6465_662E;

struct Replay {
    state: u64,
    digest: u64,
}

impl Replay {
    /// SplitMix64.
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// A whole number from `-reach` to `reach`.
    fn signed(&mut self, reach: u64) -> i64 {
        self.below(2 * reach + 1) as i64 - reach as i64
    }

    fn fold(&mut self, bits: u64) {
        self.digest = (self.digest ^ bits).wrapping_mul(0x0000_0100_0000_01B3).rotate_left(29);
    }

    fn value(&mut self, x: f64) {
        self.fold(x.to_bits());
    }

    fn bounds(&mut self, bounds: Bounds<f64>) {
        self.value(bounds.lo);
        self.value(bounds.hi);
    }

    fn optional(&mut self, bounds: Option<Bounds<f64>>) {
        match bounds {
            Some(bounds) => self.bounds(bounds),
            None => self.fold(NOT_DEFINED),
        }
    }

    /// A finite double: any bits, a subnormal, the top of the range, a small whole number, or a zero.
    fn double(&mut self) -> f64 {
        const SIGN_AND_FRACTION: u64 = 0x800F_FFFF_FFFF_FFFF;
        let bits = self.next();
        match self.below(8) {
            0..=3 => f64::from_bits(if (bits >> 52) & 0x7FF == 0x7FF {
                bits & !(1 << 62)
            } else {
                bits
            }),
            4 => f64::from_bits(bits & SIGN_AND_FRACTION),
            5 => f64::from_bits((bits & SIGN_AND_FRACTION) | (0x7FE << 52)),
            6 => self.signed(1000) as f64,
            _ => f64::from_bits(bits & (1 << 63)),
        }
    }

    /// `x` moved by up to two doubles.
    fn near(&mut self, x: f64) -> f64 {
        let moved = match self.below(5) {
            0 => round::pred(round::pred(x)),
            1 => round::pred(x),
            2 => x,
            3 => round::succ(x),
            _ => round::succ(round::succ(x)),
        };
        if moved.is_finite() { moved } else { x }
    }

    /// Two operands: any two, two next to each other, or two whose product or quotient is at one end of the range.
    fn pair(&mut self) -> (f64, f64) {
        const ENDS: [f64; 4] = [f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1), f64::from_bits(1 << 51)];
        let a = self.double();
        let end = ENDS[self.below(4) as usize];
        let b = match self.below(6) {
            0..=2 => self.double(),
            3 => a,
            4 => end / a,
            _ => end * a,
        };
        let b = if b.is_finite() { self.near(b) } else { self.double() };
        if self.below(2) == 0 {
            (a, b)
        } else {
            (a, round::negate(b))
        }
    }
}

/// The digest of `count` rounds of the replay.
pub fn round_digest(count: u32) -> u64 {
    let mut replay = Replay {
        state: 0x6733_D16E_5700_0001,
        digest: 0xCBF2_9CE4_8422_2325,
    };
    for i in 0..count {
        let (a, b) = replay.pair();
        replay.bounds(round::add(a, b));
        replay.bounds(round::sub(a, b));
        replay.bounds(round::mul(a, b));
        replay.optional(round::div(a, b));
        replay.optional(round::sqrt(a));
        replay.optional(round::modulo(a, b));
        match round::rem(a, b) {
            Some(remainder) => replay.value(remainder),
            None => replay.fold(NOT_DEFINED),
        }
        for whole in [round::floor(a), round::ceil(a), round::trunc(a), round::round(a)] {
            replay.value(whole);
        }
        replay.value(round::succ(a));
        replay.value(round::pred(b));
        let n = replay.signed(24);
        replay.optional(round::pown(a, n));
        if i % 8 == 0 {
            // Next to 1, a large power stays in range, and its enclosure is many big-integer multiplications long.
            let base = f64::from_bits(1.0f64.to_bits().wrapping_add_signed(replay.signed(1 << 20)));
            let n = replay.signed(1 << 44);
            replay.optional(round::pown(if i % 16 == 0 { base } else { round::negate(base) }, n));
        }
    }
    replay.digest
}

impl Replay {
    /// An interval: two bounds in order, one value, a narrow one, one with an infinite bound, or the empty one.
    fn interval(&mut self) -> Interval<f64> {
        let a = self.double();
        let made = match self.below(16) {
            0 => return Interval::empty(),
            1..=3 => Interval::point(a),
            4..=6 => {
                let b = self.near(a);
                Interval::new(if a <= b { a } else { b }, if a <= b { b } else { a })
            }
            7 => Interval::new(f64::NEG_INFINITY, a),
            8 => Interval::new(a, f64::INFINITY),
            _ => {
                let b = self.double();
                Interval::new(if a <= b { a } else { b }, if a <= b { b } else { a })
            }
        };
        made.unwrap_or_else(Interval::entire)
    }

    fn decorated(&mut self, value: Decorated<f64>) {
        self.value(value.interval().lo());
        self.value(value.interval().hi());
        let decoration = match value.decoration() {
            Decoration::Ill => 0,
            Decoration::Trv => 1,
            Decoration::Def => 2,
            Decoration::Dac => 3,
            Decoration::Com => 4,
        };
        self.fold(decoration * 2 + u64::from(value.is_differentiable()));
    }
}

/// The digest of `count` rounds of the interval replay: every interval operation with its decoration and flag.
pub fn interval_digest(count: u32) -> u64 {
    let mut replay = Replay {
        state: 0x6734_D16E_5700_0001,
        digest: 0xCBF2_9CE4_8422_2325,
    };
    for _ in 0..count {
        let (x, y) = (Decorated::new(replay.interval()), Decorated::new(replay.interval()));
        for result in [x.add(y), x.sub(y), x.mul(y), x.div(y), x.min(y), x.max(y), x.modulo(y)] {
            replay.decorated(result);
        }
        for result in [
            x.neg(),
            x.sqrt(),
            x.abs(),
            x.floor(),
            x.ceil(),
            x.trunc(),
            x.round(),
            x.sign(),
        ] {
            replay.decorated(result);
        }
        let n = replay.signed(6);
        replay.decorated(x.pown(n));
        // A remainder by one value near the dividend's size, where it is exact inside one period.
        let divisor = Interval::point(replay.signed(9) as f64 + 0.5).unwrap_or_else(Interval::entire);
        replay.decorated(x.modulo(Decorated::new(divisor)));
        // A chain, so that weakened decorations travel.
        replay.decorated(x.abs().sqrt().add(y.floor()).div(y));
    }
    replay.digest
}

/// The tapes of the third replay. Symbols: x and y of the box, and the parameter a.
const TAPES: [&str; 5] = [
    // A ring: max(√(x² + y²) − 1, 0.5 − √(x² + y²)).
    r#"["symbol",0],["pown",0,2],["symbol",1],["pown",2,2],["add",1,3],["sqrt",4],["number","1"],["sub",5,6],
       ["number","0.5"],["sub",8,5],["max",7,9]"#,
    // min(|x| − a, ⌊y⌋ + mod(x, 2)) / (x² + 0.1)
    r#"["symbol",0],["abs",0],["symbol",2],["sub",1,2],["symbol",1],["floor",4],["number","2"],["mod",0,6],
       ["add",5,7],["min",3,8],["pown",0,2],["number","0.1"],["add",10,11],["div",9,12]"#,
    // √(x − a) · sign(y) + round(x) / y
    r#"["symbol",0],["symbol",2],["sub",0,1],["sqrt",2],["symbol",1],["sign",4],["mul",3,5],["round",0],
       ["div",7,4],["add",6,8]"#,
    // x · [0, 0.1, …, 1] − a: a list.
    r#"["number","0"],["number","0.1"],["number","1"],["range",0,1,2],["symbol",0],["mul",3,4],["symbol",2],
       ["sub",5,6]"#,
    // [10, 20, 30][a] + π · y: an element by a position that may not be whole or in range.
    r#"["numbers",["10","20","30"]],["symbol",2],["index",0,1],["constant","pi"],["symbol",1],["mul",3,4],
       ["add",2,5]"#,
];

fn load(code: &str, result: usize) -> Tape {
    let symbols = r#"{"name":"x","kind":"box"},{"name":"y","kind":"box"},{"name":"a","kind":"parameter"}"#;
    let text = tape_text(symbols, code, result);
    Tape::load(&text).expect("the replay's tapes are well formed")
}

fn tape_text(symbols: &str, code: &str, result: usize) -> String {
    format!(
        r#"{{"contract":"rezanova-graph/tape","version":1,"symbols":[{symbols}],"code":[{code}],"result":{result}}}"#
    )
}

impl Replay {
    /// A cell as a view of a graph has them: a centre within ±10 and a half-width from nothing to a few units.
    fn cell(&mut self) -> Decorated<f64> {
        let centre = self.signed(640) as f64 / 64.0;
        let half = [0.0, 0.015625, 0.25, 1.0, 4.0][self.below(5) as usize];
        Decorated::new(Interval::new(centre - half, centre + half).unwrap_or_else(Interval::entire))
    }

    fn result(&mut self, value: &Value<Decorated<f64>>) {
        match value {
            Value::Scalar(x) => self.decorated(*x),
            Value::List(elements) => {
                self.fold(elements.len() as u64);
                for element in elements {
                    self.decorated(*element);
                }
            }
        }
    }
}

/// The digest of `count` rounds of the tape replay: each tape evaluated on a generated cell, shortened there, and
/// the shortened tape evaluated on the same cell.
pub fn tape_digest(count: u32) -> u64 {
    let results = [10, 13, 9, 7, 6];
    let tapes: Vec<Tape> = TAPES
        .iter()
        .zip(results)
        .map(|(code, result)| load(code, result))
        .collect();
    let mut replay = Replay {
        state: 0x6735_D16E_5700_0001,
        digest: 0xCBF2_9CE4_8422_2325,
    };
    for _ in 0..count {
        let boxes = [replay.cell(), replay.cell()];
        let parameter = replay.signed(40) as f64 / 8.0;
        for tape in &tapes {
            let evaluation = evaluate(tape, &boxes, &[parameter]).expect("the replay's inputs fit its tapes");
            replay.result(evaluation.result(tape));
            replay.fold(evaluation.notes.len() as u64);
            let short = shorten(tape, &evaluation);
            replay.fold(short.code().len() as u64);
            let again = evaluate(&short, &boxes, &[parameter]).expect("a shortened tape takes the same inputs");
            replay.result(again.result(&short));
        }
    }
    replay.digest
}
