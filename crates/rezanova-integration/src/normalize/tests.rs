// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::poly::{Poly, PolyRing};

fn setup() -> (Ctx, FractionField<RationalField>) {
    (
        Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        }),
        FractionField::new(PolyRing::new(RationalField, "x").unwrap()),
    )
}

fn poly(c: &mut Ctx, k: &FractionField<RationalField>, v: &[i64]) -> Poly<Rational> {
    k.ring
        .make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
        .unwrap()
}

fn atom(c: &mut Ctx, k: &FractionField<RationalField>, n: &[i64], d: &[i64]) -> Node {
    let (n, d) = (poly(c, k, n), poly(c, k, d));
    Node::Rational(k.make(c, &n, &d).unwrap())
}

#[test]
fn values_and_restrictions_in_typescript_order() {
    let (mut c, k) = setup();
    let c = &mut c;
    // 1 / (x^2 + 1), visited as 1, x, x^2, 1, x^2 + 1, quotient; one supplied restriction x after it.
    let nodes = vec![
        atom(c, &k, &[1], &[1]),
        atom(c, &k, &[0, 1], &[1]),
        Node::Power(1, BigInt::from(2)),
        atom(c, &k, &[1], &[1]),
        Node::Add(2, 3),
        Node::Divide(0, 4),
        atom(c, &k, &[0, 1], &[1]),
    ];
    let input = NormalizationInput {
        nodes,
        root: 5,
        supplied: vec![Supplied {
            root: 6,
            provenance: "source.exclusion.0".into(),
        }],
    };
    let out = normalize(c, &k, &input).unwrap();
    let (one, sq) = (poly(c, &k, &[1]), poly(c, &k, &[1, 0, 1]));
    assert_eq!(out.integrand, k.make(c, &one, &sq).unwrap());
    let got: Vec<(usize, &str, &str)> = out
        .restrictions
        .iter()
        .map(|r| (r.node, r.kind.name(), r.provenance.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            (0, "rational-denominator", "atom:0"),
            (1, "rational-denominator", "atom:1"),
            (3, "rational-denominator", "atom:3"),
            (5, "division", "division:5"),
            (6, "rational-denominator", "atom:6"),
            (6, "supplied", "source.exclusion.0"),
        ]
    );
    assert_eq!(out.restrictions[3].value, k.from_poly(sq));
}

#[test]
fn powers_and_error_codes() {
    let (mut c, k) = setup();
    let c = &mut c;
    let x = || {
        Node::Rational(
            FractionField::new(PolyRing::new(RationalField, "x").unwrap()).from_poly(
                PolyRing::new(RationalField, "x")
                    .unwrap()
                    .x(&mut Ctx::new(Limits {
                        work: 99,
                        allocation: 99,
                    }))
                    .unwrap(),
            ),
        )
    };
    // (x − x)^e for e = 0 and −1, and x / (x − x).
    let zero_base = |e: i64| vec![x(), x(), Node::Subtract(0, 1), Node::Power(2, BigInt::from(e))];
    let run = |c: &mut Ctx, nodes: Vec<Node>| {
        let root = nodes.len() - 1;
        normalize(
            c,
            &k,
            &NormalizationInput {
                nodes,
                root,
                supplied: vec![],
            },
        )
    };
    assert_eq!(run(c, zero_base(0)).unwrap_err().code, Code::InvalidInput);
    assert_eq!(run(c, zero_base(-1)).unwrap_err().code, Code::DivisionByZero);
    let divide = vec![x(), x(), x(), Node::Subtract(1, 2), Node::Divide(0, 3)];
    assert_eq!(run(c, divide).unwrap_err().code, Code::DivisionByZero);
    // x^(−2) keeps the base as a nonpositive-power restriction; a huge exponent of 1 is still 1.
    let out = run(c, vec![x(), Node::Power(0, BigInt::from(-2))]).unwrap();
    assert_eq!(out.restrictions.last().unwrap().kind, RestrictionKind::NonpositivePower);
    let huge = BigInt::from_str_decimal("123456789012345678901234567890").unwrap();
    let one = atom(c, &k, &[1], &[1]);
    assert_eq!(run(c, vec![one, Node::Power(0, huge)]).unwrap().integrand, k.one());
    // Exponentials are PORT2's; malformed shapes are invalid input.
    let e = Node::Exponential(k.one());
    assert_eq!(run(c, vec![e]).unwrap_err().code, Code::Unsupported);
    assert_eq!(
        run(c, vec![x(), x(), Node::Add(0, 0)]).unwrap_err().code,
        Code::InvalidInput
    );
    let extra = NormalizationInput {
        nodes: vec![x(), x()],
        root: 0,
        supplied: vec![],
    };
    assert_eq!(normalize(c, &k, &extra).unwrap_err().code, Code::InvalidInput);
}
