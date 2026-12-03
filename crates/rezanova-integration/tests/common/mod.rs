//! The canonical text of the differential vectors (`tools/integration-port/text.ts`), read and written in Rust.
#![allow(dead_code)]

use rezanova_bigint::BigInt;
use rezanova_integration::execution::{Ctx, Limits};
use rezanova_integration::field::RationalField;
use rezanova_integration::poly::{Poly, PolyRing};
use rezanova_integration::rational::Rational;

/// A generous context for replaying vectors.
pub fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: u64::MAX / 4,
        allocation: u64::MAX / 4,
    })
}

/// A parsed value: an atom or a bracketed list.
pub enum Node {
    Atom(String),
    List(Vec<Node>),
}

/// Parses `[…]` text (nested lists of atoms).
pub fn parse(text: &str) -> Node {
    fn go(tokens: &[String], at: &mut usize) -> Node {
        let token = &tokens[*at];
        *at += 1;
        if token != "[" {
            return Node::Atom(token.clone());
        }
        let mut items = Vec::new();
        while tokens[*at] != "]" {
            items.push(go(tokens, at));
        }
        *at += 1;
        Node::List(items)
    }
    let spaced = text.replace('[', " [ ").replace(']', " ] ");
    let tokens: Vec<String> = spaced.split_whitespace().map(String::from).collect();
    go(&tokens, &mut 0)
}

/// `n` or `n/d`.
pub fn rational(c: &mut Ctx, node: &Node) -> Rational {
    let Node::Atom(s) = node else {
        panic!("expected a rational")
    };
    let (n, d) = s.split_once('/').unwrap_or((s, "1"));
    let (n, d) = (
        BigInt::from_str_decimal(n).unwrap(),
        BigInt::from_str_decimal(d).unwrap(),
    );
    Rational::new(c, &n, &d).unwrap()
}

/// A polynomial over Q.
pub fn qx(c: &mut Ctx, r: &PolyRing<RationalField>, node: &Node) -> Poly<Rational> {
    let Node::List(items) = node else {
        panic!("expected a polynomial")
    };
    let cs = items.iter().map(|n| rational(c, n)).collect();
    r.make(c, cs).unwrap()
}

/// Polynomials over Q[t].
pub type QT = PolyRing<PolyRing<RationalField>>;

/// A polynomial over Q[t].
pub fn qtx(c: &mut Ctx, r: &QT, node: &Node) -> Poly<Poly<Rational>> {
    let Node::List(items) = node else {
        panic!("expected a polynomial over Q[t]")
    };
    let cs = items.iter().map(|n| qx(c, &r.base, n)).collect();
    r.make(c, cs).unwrap()
}

/// The text of a rational.
pub fn q(v: &Rational) -> String {
    if v.is_integer() {
        v.numerator().to_string_decimal()
    } else {
        format!(
            "{}/{}",
            v.numerator().to_string_decimal(),
            v.denominator().to_string_decimal()
        )
    }
}

/// The text of a polynomial over Q.
pub fn px(p: &Poly<Rational>) -> String {
    format!("[{}]", p.coefficients().iter().map(q).collect::<Vec<_>>().join(" "))
}

/// The text of a polynomial over Q[t].
pub fn pxt(p: &Poly<Poly<Rational>>) -> String {
    format!("[{}]", p.coefficients().iter().map(px).collect::<Vec<_>>().join(" "))
}
