// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2c test support: polynomials in several variables written as text, for the unit tests and the measurement
//! (`tests/multivariate_measure.rs`). Compiled only for tests and the `profile` feature; it panics on malformed text.

use rezanova_bigint::BigInt;

use crate::core::algebra::recursive::{RPoly, add, constant, multiply, power, subtract, variable};
use crate::core::execution::Ctx;

/// A polynomial at level n from a string over x, y, z, w, v (x₁ … x₅), integers, + − * ^ and parentheses.
pub fn parse(ctx: &mut Ctx, n: usize, src: &str) -> RPoly {
    struct P<'a> {
        s: &'a [u8],
        i: usize,
        n: usize,
    }
    impl P<'_> {
        fn ws(&mut self) {
            while self.i < self.s.len() && self.s[self.i] == b' ' {
                self.i += 1;
            }
        }
        fn peek(&mut self) -> Option<u8> {
            self.ws();
            self.s.get(self.i).copied()
        }
        fn sum(&mut self, c: &mut Ctx) -> RPoly {
            let mut neg = false;
            if self.peek() == Some(b'-') {
                self.i += 1;
                neg = true;
            }
            let mut acc = self.prod(c);
            if neg {
                acc = subtract(c, &constant(BigInt::ZERO, self.n), &acc, self.n).unwrap();
            }
            while let Some(op) = self.peek() {
                if op != b'+' && op != b'-' {
                    break;
                }
                self.i += 1;
                let t = self.prod(c);
                acc = if op == b'+' {
                    add(c, &acc, &t, self.n).unwrap()
                } else {
                    subtract(c, &acc, &t, self.n).unwrap()
                };
            }
            acc
        }
        fn prod(&mut self, c: &mut Ctx) -> RPoly {
            let mut acc = self.pow(c);
            loop {
                match self.peek() {
                    Some(b'*') => {
                        self.i += 1;
                        let t = self.pow(c);
                        acc = multiply(c, &acc, &t, self.n).unwrap();
                    }
                    Some(b'(') | Some(b'x'..=b'z') | Some(b'v') | Some(b'w') => {
                        let t = self.pow(c);
                        acc = multiply(c, &acc, &t, self.n).unwrap();
                    }
                    _ => return acc,
                }
            }
        }
        fn pow(&mut self, c: &mut Ctx) -> RPoly {
            let base = self.atom(c);
            if self.peek() == Some(b'^') {
                self.i += 1;
                self.ws();
                let start = self.i;
                while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                    self.i += 1;
                }
                let e: u64 = std::str::from_utf8(&self.s[start..self.i]).unwrap().parse().unwrap();
                return power(c, &base, e, self.n).unwrap();
            }
            base
        }
        fn atom(&mut self, c: &mut Ctx) -> RPoly {
            match self.peek() {
                Some(b'(') => {
                    self.i += 1;
                    let v = self.sum(c);
                    assert_eq!(self.peek(), Some(b')'));
                    self.i += 1;
                    v
                }
                Some(d) if d.is_ascii_digit() => {
                    let start = self.i;
                    while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                        self.i += 1;
                    }
                    let k: BigInt = std::str::from_utf8(&self.s[start..self.i]).unwrap().parse().unwrap();
                    constant(k, self.n)
                }
                Some(ch) => {
                    self.i += 1;
                    let j = match ch {
                        b'x' => 1,
                        b'y' => 2,
                        b'z' => 3,
                        b'w' => 4,
                        b'v' => 5,
                        _ => panic!("unexpected {}", ch as char),
                    };
                    assert!(j <= self.n, "variable beyond the level");
                    variable(j, self.n)
                }
                None => panic!("unexpected end"),
            }
        }
    }
    let mut p = P {
        s: src.as_bytes(),
        i: 0,
        n,
    };
    let v = p.sum(ctx);
    assert_eq!(p.peek(), None, "trailing input in {src}");
    v
}
