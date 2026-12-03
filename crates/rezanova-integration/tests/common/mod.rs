//! The canonical text of the differential vectors (`tools/integration-port/text.ts`), read and written in Rust.
#![allow(dead_code)]

use rezanova_bigint::BigInt;
use rezanova_integration::execution::{Ctx, Limits};
use rezanova_integration::field::RationalField;
use rezanova_integration::normalize::{Node as Expr, NormalizationInput, QFraction, Supplied};
use rezanova_integration::poly::{Poly, PolyRing};
use rezanova_integration::primitive::FormalDomain;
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

/// A canonical fraction from `[num]/[den]` text.
pub fn fraction(c: &mut Ctx, o: &FormalDomain, text: &str) -> QFraction {
    let (n, d) = text.split_once("]/[").expect("a fraction");
    let (n, d) = (
        qx(c, &o.x, &parse(&format!("{n}]"))),
        qx(c, &o.x, &parse(&format!("[{d}"))),
    );
    o.fractions.make(c, &n, &d).unwrap()
}

/// The text of a fraction.
pub fn show(f: &QFraction) -> String {
    format!("{}/{}", px(f.numerator()), px(f.denominator()))
}

fn pair(s: &str) -> (usize, usize) {
    let (l, r) = s.split_once(',').unwrap();
    (l.parse().unwrap(), r.parse().unwrap())
}

/// A lowered integrand from the vector's node, root and supplied-restriction fields.
pub fn input(c: &mut Ctx, o: &FormalDomain, nodes: &str, root: &str, supplied: &str) -> NormalizationInput {
    let nodes = nodes
        .split(';')
        .map(|token| {
            let (kind, rest) = token.split_once(':').unwrap();
            match kind {
                "q" => Expr::Rational(fraction(c, o, rest)),
                "exp" => Expr::Exponential(fraction(c, o, rest)),
                "add" => Expr::Add(pair(rest).0, pair(rest).1),
                "sub" => Expr::Subtract(pair(rest).0, pair(rest).1),
                "mul" => Expr::Multiply(pair(rest).0, pair(rest).1),
                "div" => Expr::Divide(pair(rest).0, pair(rest).1),
                "neg" => Expr::Negate(rest.parse().unwrap()),
                "pow" => {
                    let (v, e) = rest.split_once(',').unwrap();
                    Expr::Power(v.parse().unwrap(), BigInt::from_str_decimal(e).unwrap())
                }
                other => panic!("unknown node {other}"),
            }
        })
        .collect();
    let supplied = if supplied == "-" {
        Vec::new()
    } else {
        supplied
            .split(';')
            .map(|s| {
                let (root, provenance) = s.split_once(':').unwrap();
                Supplied {
                    root: root.parse().unwrap(),
                    provenance: provenance.into(),
                }
            })
            .collect()
    };
    NormalizationInput {
        nodes,
        root: root.parse().unwrap(),
        supplied,
    }
}
