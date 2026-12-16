// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A fixed replay of the kernel's rounding code (K1 specification G3), for one question: does the kernel return the
//! same bits natively and in both WebAssembly builds?
//!
//! The replay generates operands from a fixed seed, runs every rounding operation on them and folds every bit of
//! every result into one number. The native test pins that number (`tests/round-digest.txt`), and the check of the
//! WebAssembly modules compares theirs with it (`tools/graph-kernel-parity.mjs`). A second replay does the same for
//! the interval operations with their decorations (G4; `tests/interval-digest.txt`), and a third for tapes: loading,
//! evaluation, lists and shortening (G5; `tests/tape-digest.txt`), a fourth for the exact tier's prime fields (X1a;
//! `tests/x1a-digest.txt`), a fifth for its polynomials over Z (X1b; `tests/x1b-digest.txt`) and a sixth for its
//! polynomials in two variables over Z (X1c; `tests/x1c-digest.txt`). Each gate's number
//! stays what that gate pinned. Whether the bounds are *right* is
//! not asked here: the kernel's own tests ask that, against the exact rationals.
//!
//! Nothing in the product module refers to this file, so it carries none of it; the export exists only in a build
//! with the test-only `harness` feature.

use core::ops::{Add, Div, Mul, Neg, Sub};

use rezanova_graph::base::evaluate::{Value, evaluate};
use rezanova_graph::base::shorten::shorten;
use rezanova_graph::base::tape::Tape;
use rezanova_graph::exact::bigrid::CosetPoints;
use rezanova_graph::exact::chain::{principal_unsigned, resultant, signed_subresultants};
use rezanova_graph::exact::crt::{Combine, Moduli, symmetric};
use rezanova_graph::exact::degrees;
use rezanova_graph::exact::fastpoly::Fourier;
use rezanova_graph::exact::fault::Fault;
use rezanova_graph::exact::field::{Fp31, PrimeField, batch_inverse};
use rezanova_graph::exact::field62::Fp62;
use rezanova_graph::exact::ntt::Grid;
use rezanova_graph::exact::poly;
use rezanova_graph::exact::primes::{Prime, fourier_primes};
use rezanova_graph::exact::tft::{self, Tft};
use rezanova_graph::exact::tile::{TILE, principal_tile};
use rezanova_graph::exact::zbipoly::{self, ZBiPoly};
use rezanova_graph::exact::zpoly::{self, BigInt, ZPoly};
use rezanova_graph::exact::{halfgcd, intbasis, route, zbichain, zbigcd, zbisqfree, zchain, zgcd, zsqfree};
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

// ---- X1a: prime fields (X1 specification §2) ----
//
// The fourth replay runs every operation of the `exact` module's X1a on generated operands in three fields (a 31-bit
// Fourier prime, the prime 7, where degree sequences are often defective, and a 62-bit Fourier prime): the field
// operations, batch inversion, the coset grid's transform both ways, the truncated transform both ways, the
// resultant, the principal and the signed subresultants, the tiles (64 lanes and fewer, generic, defective and
// diverging), the gcd and Yun's split. In the SIMD build the 31-bit transform and generic tile run in four lanes, so
// this replay is what fixes their bits to the portable code's (`tests/x1a-digest.txt`). A tile that declines leaves
// its output unspecified: only its answer is folded then.

/// The largest transform of the replay: 2^10 points.
const X1A_LOG: u32 = 10;

/// A pair of polynomials over one field.
type Pair<E> = (Vec<E>, Vec<E>);

impl Replay {
    fn elements<F: PrimeField>(&mut self, f: &F, len: usize) -> Vec<F::Elem> {
        (0..len).map(|_| f.elem(self.next())).collect()
    }

    /// A polynomial of degree exactly `d`.
    fn polynomial<F: PrimeField>(&mut self, f: &F, d: usize) -> Vec<F::Elem> {
        let mut a = self.elements(f, d + 1);
        while f.is_zero(a[d]) {
            a[d] = f.elem(self.next());
        }
        a
    }

    /// A polynomial of a degree below `bound`.
    fn below_degree<F: PrimeField>(&mut self, f: &F, bound: u64) -> Vec<F::Elem> {
        let d = self.below(bound) as usize;
        self.polynomial(f, d)
    }

    fn residues<F: PrimeField>(&mut self, f: &F, x: &[F::Elem]) {
        self.fold(x.len() as u64);
        for &e in x {
            self.fold(f.value(e));
        }
    }

    /// One pair with the remainder degrees `degs` (built backwards, the last remainder their gcd).
    fn planted<F: PrimeField>(&mut self, f: &F, degs: &[usize]) -> Pair<F::Elem> {
        let l = degs.len() - 1;
        let mut later = self.polynomial(f, degs[l]);
        let first = self.polynomial(f, degs[l - 1] - degs[l]);
        let mut earlier = poly::mul(f, &first, &later);
        for i in (2..=l).rev() {
            let q = self.polynomial(f, degs[i - 2] - degs[i - 1]);
            let r = poly::add(f, &poly::mul(f, &q, &earlier), &later);
            later = earlier;
            earlier = r;
        }
        (earlier, later)
    }

    /// A decreasing degree sequence from `top` to `end`, with gaps sometimes.
    fn degrees(&mut self, top: usize, end: usize) -> Vec<usize> {
        let mut degs = vec![top];
        let mut d = top;
        while d > end {
            let step = if self.below(3) == 0 {
                2 + self.below(2) as usize
            } else {
                1
            };
            d = d.saturating_sub(step).max(end);
            degs.push(d);
        }
        degs
    }

    /// The field operations and batch inversion.
    fn x1a_field<F: PrimeField>(&mut self, f: &F) {
        let x = self.elements(f, 4);
        let e = self.next();
        let k = f.constant(x[1]);
        for v in [
            f.add(x[0], x[1]),
            f.sub(x[0], x[1]),
            f.mul(x[0], x[1]),
            f.mul_add(x[0], x[1], x[2], x[3]),
            f.mul_sub(x[0], x[1], x[2], x[3]),
            f.mul_const(x[2], k),
            f.pow(x[3], e),
        ] {
            self.fold(f.value(v));
        }
        match f.inv(x[0]) {
            Some(i) => self.fold(f.value(i)),
            None => self.fold(NOT_DEFINED),
        }
        let n = 1 + self.below(70) as usize;
        let mut xs = self.elements(f, n);
        if self.below(8) == 0 {
            let at = self.below(n as u64) as usize;
            xs[at] = f.zero();
        }
        let mut out = vec![f.zero(); n];
        match batch_inverse(f, &xs, &mut out) {
            Some(()) => self.residues(f, &out),
            None => self.fold(NOT_DEFINED),
        }
    }

    /// The coset grid and the truncated transform, both ways.
    fn x1a_transforms<F: PrimeField>(&mut self, f: &F, prime: Prime, tft_roots: &Tft<F>) {
        let n = 1usize << self.below(X1A_LOG as u64 + 1);
        let grid = Grid::with_t(*f, prime, n, 1 + self.below(4));
        let len = 1 + self.below(2 * n as u64) as usize;
        let a = self.elements(f, len);
        let mut v = grid.evaluate(&a);
        self.residues(f, &v);
        grid.interpolate(&mut v);
        self.residues(f, &v);
        let l = 1 + self.below(1 << X1A_LOG) as usize;
        let mut x = self.elements(f, l);
        tft::forward(f, &mut x, tft_roots);
        self.residues(f, &x);
        tft::inverse(f, &mut x, tft_roots);
        self.residues(f, &x);
    }

    /// The chain of one pair, the tiles, the gcd and Yun's split.
    fn x1a_chains<F: PrimeField>(&mut self, f: &F) {
        let p = 2 + self.below(13) as usize;
        let q = 1 + self.below(p as u64 - 1) as usize;
        let (a, b) = if self.below(2) == 0 {
            (self.polynomial(f, p), self.polynomial(f, q))
        } else {
            let end = self.below(q as u64) as usize;
            let mut degs = self.degrees(q, end);
            degs.insert(0, p);
            self.planted(f, &degs)
        };
        self.fold(f.value(resultant(f, &a, &b)));
        self.fold(f.value(resultant(f, &b, &a)));
        self.residues(f, &principal_unsigned(f, &a, &b));
        for s in signed_subresultants(f, &a, &b) {
            self.residues(f, &s);
        }
        // A tile: generic pairs (the SIMD kernel's), a common defective pattern, or generic pairs with one lane spoilt.
        let t = [TILE, 4, 8, 5, 1][self.below(5) as usize];
        let m = 2 + self.below(15) as usize;
        let kind = self.below(4);
        let n = if kind == 3 {
            m - 1 - self.below(m as u64 - 1).min(2) as usize
        } else {
            m - 1
        };
        let pairs: Vec<Pair<F::Elem>> = if kind == 1 {
            let end = self.below(2) as usize;
            let mut degs = self.degrees(m - 1, end);
            degs.insert(0, m);
            (0..t).map(|_| self.planted(f, &degs)).collect()
        } else {
            (0..t).map(|_| (self.polynomial(f, m), self.polynomial(f, n))).collect()
        };
        let mut ra = vec![f.zero(); (m + 1) * t];
        let mut rb = vec![f.zero(); (n + 1) * t];
        for (l, (pa, pb)) in pairs.iter().enumerate() {
            for (c, &v) in pa.iter().enumerate() {
                ra[c * t + l] = v;
            }
            for (c, &v) in pb.iter().enumerate() {
                rb[c * t + l] = v;
            }
        }
        if kind == 2 {
            let at = self.below((n * t) as u64) as usize;
            rb[at] = f.zero();
        }
        let mut out = vec![f.zero(); (n + 1) * t];
        if principal_tile(f, t, m, n, &ra, &rb, &mut out) {
            self.fold(1);
            self.residues(f, &out);
        } else {
            self.fold(0);
        }
        // gcd(A·G, B·G) and Yun's split of c·f₁·f₂²·f₃³ (degree below p).
        let g = self.below_degree(f, 4);
        let (x, y) = (self.below_degree(f, 6), self.below_degree(f, 6));
        self.residues(f, &poly::gcd(f, &poly::mul(f, &x, &g), &poly::mul(f, &y, &g)));
        let mut c = self.polynomial(f, 0);
        for i in 1..=3 {
            let fi = self.below_degree(f, 3);
            for _ in 0..i {
                c = poly::mul(f, &c, &fi);
            }
        }
        if (c.len() as u64) <= f.modulus() {
            for g in poly::square_free(f, &c) {
                self.residues(f, &g);
            }
        }
    }
}

/// The digest of `count` rounds of the X1a replay; each round runs in each of the three fields.
pub fn x1a_digest(count: u32) -> u64 {
    let mut replay = Replay {
        state: 0x581A_D16E_5700_0001,
        digest: 0xCBF2_9CE4_8422_2325,
    };
    let (p31, p62) = (fourier_primes(31, 20, 1)[0], fourier_primes(62, 30, 1)[0]);
    let (prime31, prime62) = (Prime::new(p31), Prime::new(p62));
    let (f31, f7, f62) = (Fp31::new(p31 as u32), Fp31::new(7), Fp62::new(p62));
    let tft31 = Tft::new(&f31, 1 << X1A_LOG, f31.pow(f31.elem(prime31.g), (p31 - 1) >> X1A_LOG));
    let tft62 = Tft::new(&f62, 1 << X1A_LOG, f62.pow(f62.elem(prime62.g), (p62 - 1) >> X1A_LOG));
    for _ in 0..count {
        replay.x1a_field(&f31);
        replay.x1a_field(&f7);
        replay.x1a_field(&f62);
        replay.x1a_transforms(&f31, prime31, &tft31);
        replay.x1a_transforms(&f62, prime62, &tft62);
        replay.x1a_chains(&f31);
        replay.x1a_chains(&f7);
        replay.x1a_chains(&f62);
    }
    replay.digest
}

// ---- X1b: one variable over Z (X1 specification §2) ----
//
// The fifth replay runs X1b on generated polynomials over Z with signed coefficients of up to a few hundred bits:
// products by Kronecker substitution, contents and norms; the Chinese remainder trees both ways (with the matrix blocks
// of both directions now and then) and Garner's step; the resultant, the signed principal coefficients and a signed
// subresultant, and the check prime's fault under a bound too short; the certified gcd (planted common factors, equal
// leading coefficients) and square-free split (planted repeated factors). At a 31-bit and a 62-bit Fourier prime it runs
// the fast products, quotients and series inverses, the half-gcd's resultant, the interpolant bases' gcd with its
// cofactors, and the routes. Integers are folded as their bytes, so the 32-bit-digit build must give the same digest
// (`tests/x1b-digest.txt`).

impl Replay {
    /// A signed integer of up to `bits` bits.
    fn big(&mut self, bits: u64) -> BigInt {
        let bytes: Vec<u8> = (0..bits.div_ceil(8)).map(|_| self.next() as u8).collect();
        let x = BigInt::from_le_bytes(self.below(2) == 1, &bytes);
        x.shr_floor(bits.div_ceil(8) * 8 - bits)
    }

    /// A polynomial over Z of degree exactly `d`.
    fn zpoly(&mut self, d: usize, bits: u64) -> ZPoly {
        let mut a: ZPoly = (0..=d).map(|_| self.big(bits)).collect();
        while a[d].is_zero() {
            a[d] = self.big(bits.max(1));
        }
        a
    }

    fn integer(&mut self, x: &BigInt) {
        let (negative, bytes) = x.to_le_bytes();
        self.fold(u64::from(negative));
        self.fold(bytes.len() as u64);
        for chunk in bytes.chunks(8) {
            self.fold(chunk.iter().rev().fold(0u64, |v, &b| v << 8 | u64::from(b)));
        }
    }

    fn integers(&mut self, a: &[BigInt]) {
        self.fold(a.len() as u64);
        for x in a {
            self.integer(x);
        }
    }

    /// Folds a fault, or the value's marker before the caller folds the value.
    fn outcome<T>(&mut self, r: Result<T, Fault>) -> Option<T> {
        match r {
            Ok(v) => {
                self.fold(1);
                Some(v)
            }
            Err(Fault::CheckPrime) => {
                self.fold(2);
                None
            }
            Err(Fault::PrimesExhausted) => {
                self.fold(3);
                None
            }
        }
    }

    /// Polynomials over Z, the trees and Garner's step.
    fn x1b_integers(&mut self, round: u32, primes: &[u64]) {
        let (da, db) = (self.below(8) as usize, self.below(8) as usize);
        let (ba, bb) = (1 + self.below(300), 1 + self.below(300));
        let (a, b) = (self.zpoly(da, ba), self.zpoly(db, bb));
        let product = zpoly::mul(&a, &b);
        self.integers(&product);
        let (unit, pp) = zpoly::primitive(&a);
        self.integer(&unit);
        self.integers(&pp);
        self.integer(&zpoly::content(&b));
        self.integers(&zpoly::derivative(&a));
        for n in [zpoly::norm1(&a), zpoly::norm_inf(&a), zpoly::norm2_squared(&b)] {
            self.integer(&n);
        }
        // every 25th round a set past the reduction blocks (512 primes), else a short one
        let k = if round.is_multiple_of(25) {
            520 + self.below(80) as usize
        } else {
            1 + self.below(70) as usize
        };
        let moduli = Moduli::new(&primes[..k]);
        let m = moduli.product().clone();
        let x = self.big(m.bit_len() + 40);
        for r in moduli.reduce(&x) {
            self.fold(r);
        }
        let y = symmetric(x.checked_div_rem_euclid(&m).expect("M > 0").1, &m);
        let back = moduli.reconstruct(&moduli.reduce(&y));
        self.integer(&back);
        let split = 1 + self.below(k.min(60) as u64) as usize;
        if split < k {
            let (left, right) = (Moduli::new(&primes[..split]), Moduli::new(&primes[split..k]));
            let step = Combine::new(left.product(), right.product());
            let xl = symmetric(y.checked_div_rem_euclid(left.product()).expect("> 0").1, left.product());
            self.integer(&step.apply(&xl, &y));
        }
    }

    /// The resultant and the chain over Z, and the check prime's fault.
    fn x1b_chains(&mut self) {
        let q = 1 + self.below(5) as usize;
        let p = q + 1 + self.below(4) as usize;
        let (bits_p, bits_q) = (1 + self.below(120), 1 + self.below(120));
        let (a, b) = (self.zpoly(p, bits_p), self.zpoly(q, bits_q));
        if let Some(r) = self.outcome(zchain::resultant(&a, &b)) {
            self.integer(&r);
        }
        if let Some(s) = self.outcome(zchain::signed_principal_coefficients(&a, &b)) {
            self.integers(&s);
        }
        let j = self.below(q as u64 + 1) as usize;
        if let Some(s) = self.outcome(zchain::signed_subresultant(&a, &b, j)) {
            self.integers(&s);
        }
        let short = 1 + self.below(20);
        if let Some(r) = self.outcome(zchain::resultant_assuming_bits(&a, &b, short)) {
            self.integer(&r);
        }
    }

    /// The certified gcd and square-free split.
    fn x1b_gcds(&mut self) {
        let dg = 1 + self.below(4) as usize;
        let g = self.zpoly(dg, 60);
        let (da, db) = (self.below(5) as usize, self.below(5) as usize);
        let (mut ca, mut cb) = (self.zpoly(da, 60), self.zpoly(db, 60));
        if self.below(3) == 0 {
            let k = self.big(200);
            if !k.is_zero() {
                ca[da] = k.clone();
                cb[db] = k;
            }
        }
        let (a, b) = (zpoly::mul(&ca, &g), zpoly::mul(&cb, &g));
        if let Some(h) = self.outcome(zgcd::gcd(&a, &b)) {
            self.integers(&h);
        }
        let mut c = vec![self.big(30)];
        if c[0].is_zero() {
            c[0] = BigInt::ONE;
        }
        for i in 1..=3 {
            let d = self.below(4) as usize;
            let fi = self.zpoly(d, 40);
            for _ in 0..i {
                c = zpoly::mul(&c, &fi);
            }
        }
        if let Some(split) = self.outcome(zsqfree::square_free(&c)) {
            self.integer(&split.unit);
            self.fold(split.factors.len() as u64);
            for f in &split.factors {
                self.integers(f);
            }
        }
    }

    /// The fast per-prime algorithms at degrees past their small-size cutoffs, and the routes.
    fn x1b_fast<F: PrimeField>(&mut self, c: &mut Fourier<F>) {
        let f = c.field;
        let n = 60 + self.below(140) as usize;
        let m = 1 + self.below(n as u64) as usize;
        let (a, b) = (self.polynomial(&f, n), self.polynomial(&f, m));
        let product = c.mul(&a, &b);
        self.residues(&f, &product);
        let q = c.quotient(&a, &b);
        self.residues(&f, &q);
        let k = 1 + self.below(n as u64 + 1) as usize;
        let inv = c.series_inverse(&a, k);
        self.residues(&f, &inv);
        self.fold(f.value(halfgcd::resultant(c, &a, &b)));
        self.fold(f.value(route::resultant(c, &a, &b)));
        // a planted common factor for the interpolant bases
        let dg = 1 + self.below(40) as usize;
        let g = self.polynomial(&f, dg);
        let (x, y) = (poly::mul(&f, &a, &g), poly::mul(&f, &b, &g));
        let (h, cx, cy) = intbasis::gcd_cofactors(c, &x, &y);
        for v in [&h, &cx, &cy] {
            self.residues(&f, v);
        }
        let (h, cx, cy) = route::gcd_cofactors(c, &y, &x);
        for v in [&h, &cx, &cy] {
            self.residues(&f, v);
        }
        let mut s = self.polynomial(&f, 0);
        for i in 1..=3 {
            let fi = self.below_degree(&f, 6);
            for _ in 0..i {
                s = poly::mul(&f, &s, &fi);
            }
        }
        if (s.len() as u64) <= f.modulus() {
            for h in route::square_free(c, &s) {
                self.residues(&f, &h);
            }
        }
    }
}

/// The digest of `count` rounds of the X1b replay.
pub fn x1b_digest(count: u32) -> u64 {
    let mut replay = Replay {
        state: 0x581B_D16E_5700_0001,
        digest: 0xCBF2_9CE4_8422_2325,
    };
    let primes = fourier_primes(31, 11, 600);
    let (p31, p62) = (fourier_primes(31, 20, 1)[0], fourier_primes(62, 30, 1)[0]);
    let mut c31 = Fourier::new(Fp31::new(p31 as u32), Prime::new(p31));
    let mut c62 = Fourier::new(Fp62::new(p62), Prime::new(p62));
    for round in 0..count {
        replay.x1b_integers(round, &primes);
        replay.x1b_chains();
        replay.x1b_gcds();
        replay.x1b_fast(&mut c31);
        replay.x1b_fast(&mut c62);
    }
    replay.digest
}

// The X1c replay (`rg_x1c_digest`): polynomials in two variables over Z — products, the exchange of the variables,
// derivatives, contents, truncations — the coset points of the truncated transform at a 31-bit and a 62-bit prime, the
// ranges in x, the resultant in y and in x, the signed chain, a subresultant polynomial, the truncation chains, the check
// prime's fault under a bound too short, the certified gcd (planted common factors) and square-free split (planted
// repeated factors). Integers are folded as their bytes, so the 32-bit-digit build must give the same digest
// (`tests/x1c-digest.txt`).

impl Replay {
    /// A polynomial in two variables of `y`-degree exactly `m`, `x`-degrees up to `dx`, some coefficients zero.
    fn bipoly(&mut self, m: usize, dx: usize, bits: u64) -> ZBiPoly {
        let mut f: ZBiPoly = (0..=m)
            .map(|_| {
                let d = self.below(dx as u64 + 1) as usize;
                let c = self.zpoly(d, bits);
                if self.below(4) == 0 { Vec::new() } else { c }
            })
            .collect();
        if f[m].is_empty() {
            let d = self.below(dx as u64 + 1) as usize;
            f[m] = self.zpoly(d, bits);
        }
        zbipoly::trim(&mut f);
        f
    }

    fn bi(&mut self, a: &[ZPoly]) {
        self.fold(a.len() as u64);
        for c in a {
            self.integers(c);
        }
    }

    /// Polynomials in two variables, the coset points and the ranges.
    fn x1c_basics<F: PrimeField>(&mut self, f: &F, prime: Prime) {
        let (m, n) = (self.below(4) as usize, self.below(4) as usize);
        let (a, b) = (self.bipoly(m, 3, 50), self.bipoly(n, 3, 50));
        let ab = zbipoly::mul(&a, &b);
        self.bi(&ab);
        self.bi(&zbipoly::swap(&ab));
        self.bi(&zbipoly::derivative_x(&ab));
        self.bi(&zbipoly::derivative_y(&ab));
        let cut = self.below(m as u64 + n as u64 + 1) as usize;
        self.bi(&zbipoly::truncate_y(&ab, cut));
        if let Some((c, pp)) = self.outcome(zbipoly::primitive_y(&ab)) {
            self.integers(&c);
            self.bi(&pp);
        }
        if let Some(c) = self.outcome(zbipoly::content_x(&ab)) {
            self.integers(&c);
        }
        let l = 1 + self.below(200) as usize;
        let pts = CosetPoints::with_t(*f, prime, l, 1 + self.below(4));
        let len = 1 + self.below(3 * l as u64) as usize;
        let poly = self.polynomial(f, len - 1);
        let values = pts.evaluate(&poly);
        self.residues(f, &values);
        let k = 1 + self.below(l as u64) as usize;
        let mut v = self.elements(f, k);
        pts.interpolate(&mut v);
        self.residues(f, &v);
        if a.len() >= 2 && b.len() >= 2 {
            let j = self.below(a.len().min(b.len()) as u64) as usize;
            match degrees::subresultant_range(&a, &b, j, j) {
                Some(r) => {
                    self.fold(r.low as u64);
                    self.fold(r.high as u64);
                }
                None => self.fold(NOT_DEFINED),
            }
        }
    }

    /// The resultants, chains and truncation chains in two variables, and the check prime's fault.
    fn x1c_chains(&mut self) {
        let n = 1 + self.below(3) as usize;
        let m = n + 1 + self.below(3) as usize;
        let (dx, bits) = (self.below(3) as usize, 1 + self.below(80));
        let (p, q) = (self.bipoly(m, dx, bits), self.bipoly(n, dx, bits));
        if let Some(r) = self.outcome(zbichain::resultant_y(&p, &q)) {
            self.integers(&r);
        }
        if let Some(r) = self.outcome(zbichain::resultant_x(&p, &q)) {
            self.integers(&r);
        }
        if let Some(s) = self.outcome(zbichain::signed_principal_coefficients(&p, &q)) {
            for c in &s {
                self.integers(c);
            }
        }
        let j = self.below(n as u64 + 1) as usize;
        if let Some(s) = self.outcome(zbichain::signed_subresultant(&p, &q, j)) {
            self.bi(&s);
        }
        let ells: Vec<usize> = (1..=m).filter(|&l| !p[l].is_empty()).collect();
        if let Some(chains) = self.outcome(zbichain::truncation_chains(&p, &ells)) {
            for s in &chains {
                for c in s {
                    self.integers(c);
                }
            }
        }
        let short = 1 + self.below(20);
        if let Some(r) = self.outcome(zbichain::resultant_y_assuming_bits(&p, &q, short)) {
            self.integers(&r);
        }
    }

    /// The certified gcd and square-free split in two variables.
    fn x1c_gcds(&mut self) {
        let dg = 1 + self.below(2) as usize;
        let g = self.bipoly(dg, 2, 30);
        let (du, dv) = (self.below(3) as usize, self.below(3) as usize);
        let (u, v) = (self.bipoly(du, 2, 30), self.bipoly(dv, 2, 30));
        let (a, b) = (zbipoly::mul(&g, &u), zbipoly::mul(&g, &v));
        if let Some(h) = self.outcome(zbigcd::gcd(&a, &b)) {
            self.bi(&h);
        }
        let mut s = self.bipoly(0, 2, 10);
        for i in 1..=3 {
            let d = self.below(2) as usize;
            let fi = self.bipoly(d, 2, 20);
            for _ in 0..i {
                s = zbipoly::mul(&s, &fi);
            }
        }
        if let Some(split) = self.outcome(zbisqfree::square_free(&s)) {
            self.integer(&split.unit);
            self.fold(split.factors.len() as u64);
            for f in &split.factors {
                self.bi(f);
            }
        }
    }
}

/// The digest of `count` rounds of the X1c replay.
pub fn x1c_digest(count: u32) -> u64 {
    let mut replay = Replay {
        state: 0x581C_D16E_5700_0001,
        digest: 0xCBF2_9CE4_8422_2325,
    };
    let (p31, p62) = (fourier_primes(31, 20, 1)[0], fourier_primes(62, 30, 1)[0]);
    let (f31, f62) = (Fp31::new(p31 as u32), Fp62::new(p62));
    for _ in 0..count {
        replay.x1c_basics(&f31, Prime::new(p31));
        replay.x1c_basics(&f62, Prime::new(p62));
        replay.x1c_chains();
        replay.x1c_gcds();
    }
    replay.digest
}
