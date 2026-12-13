// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

extern crate std;

use super::*;
use crate::execution::Limits;
use crate::execution_input::{ExecutionInput, construct_execution_input};
use crate::exp_decision::{ExpKind, exp_candidate};
use crate::normalize::{Node, NormalizationInput, normalize_exponential};
use crate::quadratic::Quad;
use crate::readable::Piece;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 44,
        allocation: 1 << 44,
    })
}

struct Run {
    o: FormalDomain,
    normalization: ExpNormalization,
    e: ExponentialInput,
    primitive: FirstPrimitive,
    conditions: Vec<FirstCondition>,
    readable: ExpReadable,
}

/// x^k·c as an element of Q(x).
fn x(c: &mut Ctx, o: &FormalDomain, coefficients: &[i64]) -> QxElement {
    let p =
        o.x.make(
            c,
            coefficients
                .iter()
                .map(|&v| Rational::integer(BigInt::from(v)))
                .collect(),
        )
        .unwrap();
    o.fractions.from_poly(p)
}

/// The readable form of the integrand built by `nodes` (in post-order, root last), checked.
fn run(build: impl Fn(&mut Ctx, &FormalDomain) -> Vec<Node>) -> Run {
    let c = &mut ctx();
    let o = FormalDomain::new("x").unwrap();
    let nodes = build(c, &o);
    let input = NormalizationInput {
        root: nodes.len() - 1,
        nodes,
        supplied: Vec::new(),
    };
    let normalization = normalize_exponential(c, &o.fractions, &input).unwrap();
    let ExecutionInput::Exponential(e) =
        construct_execution_input(c, &o.fractions, "x", &normalization.classification).unwrap()
    else {
        panic!("not exponential")
    };
    let candidate = exp_candidate(c, &o, &e).unwrap();
    assert_eq!(candidate.kind, ExpKind::Elementary);
    let primitive = candidate.primitive.unwrap();
    let readable = readable_exponential(c, &o, &normalization, &e, &primitive, &candidate.conditions).unwrap();
    check_readable_exponential(c, &o, &normalization, &e, &primitive, &candidate.conditions, &readable).unwrap();
    Run {
        o,
        normalization,
        e: *e,
        primitive,
        conditions: candidate.conditions,
        readable,
    }
}

fn q(n: i64, d: i64) -> Quad {
    Quad {
        a: Rational::new(&mut ctx(), &BigInt::from(n), &BigInt::from(d)).unwrap(),
        b: Rational::zero(),
    }
}

fn pieces(r: &Run) -> Vec<Piece> {
    r.readable.t_groups.iter().flat_map(|g| g.pieces.clone()).collect()
}

/// e^x / (e^{2x} + 1).
fn arctan_e(c: &mut Ctx, o: &FormalDomain) -> Vec<Node> {
    alloc::vec![
        Node::Exponential(x(c, o, &[0, 1])),
        Node::Exponential(x(c, o, &[0, 2])),
        Node::Rational(x(c, o, &[1])),
        Node::Add(1, 2),
        Node::Divide(0, 3),
    ]
}

#[test]
fn textbook_forms() {
    // ∫ e^x/(e^{2x}+1) = arctan(e^x).
    let r = run(arctan_e);
    assert_eq!(
        pieces(&r),
        [Piece::Atan {
            coefficient: q(1, 1),
            argument: alloc::vec![q(0, 1), q(1, 1)]
        }]
    );
    // ∫ 1/(1+e^x) = x − ln(e^x + 1), without |·|.
    let r = run(|c, o| {
        alloc::vec![
            Node::Rational(x(c, o, &[1])),
            Node::Rational(x(c, o, &[1])),
            Node::Exponential(x(c, o, &[0, 1])),
            Node::Add(1, 2),
            Node::Divide(0, 3),
        ]
    });
    assert_eq!(
        pieces(&r),
        [Piece::Log {
            coefficient: q(-1, 1),
            numerator: alloc::vec![q(1, 1), q(1, 1)],
            denominator: alloc::vec![q(1, 1)],
            absolute: false,
        }]
    );
    // ∫ e^x/(e^{2x}+2e^x+5) = ½·arctan((e^x+1)/2).
    let r = run(|c, o| {
        alloc::vec![
            Node::Exponential(x(c, o, &[0, 1])),
            Node::Exponential(x(c, o, &[0, 2])),
            Node::Rational(x(c, o, &[2])),
            Node::Exponential(x(c, o, &[0, 1])),
            Node::Multiply(2, 3),
            Node::Add(1, 4),
            Node::Rational(x(c, o, &[5])),
            Node::Add(5, 6),
            Node::Divide(0, 7),
        ]
    });
    assert_eq!(
        pieces(&r),
        [Piece::Atan {
            coefficient: q(1, 2),
            argument: alloc::vec![q(1, 2), q(1, 2)]
        }]
    );
    // ∫ 1/(e^x + e^{−x}) = arctan(e^x).
    let r = run(|c, o| {
        alloc::vec![
            Node::Rational(x(c, o, &[1])),
            Node::Exponential(x(c, o, &[0, 1])),
            Node::Exponential(x(c, o, &[0, -1])),
            Node::Add(1, 2),
            Node::Divide(0, 3),
        ]
    });
    assert_eq!(
        pieces(&r),
        [Piece::Atan {
            coefficient: q(1, 1),
            argument: alloc::vec![q(0, 1), q(1, 1)]
        }]
    );
    // ∫ e^x/(e^{2x} − 2) = (√2/4)·ln|(e^x − √2)/(e^x + √2)|: one group over Q(√2).
    let r = run(|c, o| {
        alloc::vec![
            Node::Exponential(x(c, o, &[0, 1])),
            Node::Exponential(x(c, o, &[0, 2])),
            Node::Rational(x(c, o, &[2])),
            Node::Subtract(1, 2),
            Node::Divide(0, 3),
        ]
    });
    assert_eq!(r.readable.t_groups.len(), 1);
    assert_eq!(r.readable.t_groups[0].field, BigInt::from(2));
}

#[test]
fn x_next_to_e_stays_exact_and_conditions_are_flagged() {
    // ∫ (e^x + 1)/(e^x + x) = ln|e^x + x|: x next to e^x stays an exact root sum (owner's scope).
    let r = run(|c, o| {
        alloc::vec![
            Node::Exponential(x(c, o, &[0, 1])),
            Node::Rational(x(c, o, &[1])),
            Node::Add(0, 1),
            Node::Exponential(x(c, o, &[0, 1])),
            Node::Rational(x(c, o, &[0, 1])),
            Node::Add(3, 4),
            Node::Divide(2, 5),
        ]
    });
    assert_eq!(r.readable.exact.len(), 1);
    assert!(r.readable.t_groups.is_empty() && r.readable.x_groups.is_empty());
    // e^x + x ≠ 0 is not always true (it fails near x = −0.57); e^{2x} + 1 ≠ 0 is.
    let field = &r.e.field;
    let t = field.ring().x(&mut ctx()).unwrap();
    let xt = field.ring().constant(&mut ctx(), x(&mut ctx(), &r.o, &[0, 1])).unwrap();
    let e_plus_x = field.ring().add(&mut ctx(), &t, &xt).unwrap();
    let flagged = |run: &Run, p: &Poly<QxElement>| {
        run.readable
            .conditions
            .iter()
            .find(|c| c.polynomial.as_ref() == Some(p))
            .map(|c| c.always_true)
    };
    assert_eq!(flagged(&r, &e_plus_x), Some(false));
    let s = run(arctan_e);
    let one = s.e.field.base().one();
    let t2 =
        s.e.field
            .ring()
            .make(&mut ctx(), alloc::vec![one.clone(), s.e.field.base().zero(), one])
            .unwrap();
    assert_eq!(flagged(&s, &t2), Some(true));
}

#[test]
fn tampered_readable_forms_are_rejected() {
    let r = run(arctan_e);
    let check = |readable: &ExpReadable| {
        check_readable_exponential(
            &mut ctx(),
            &r.o,
            &r.normalization,
            &r.e,
            &r.primitive,
            &r.conditions,
            readable,
        )
    };
    let mut m = r.readable.clone();
    if let Piece::Atan { argument, .. } = &mut m.t_groups[0].pieces[0] {
        argument[0] = q(1, 1);
    }
    assert!(check(&m).is_err(), "atan argument");
    let mut m = r.readable.clone();
    if let Piece::Atan { coefficient, .. } = &mut m.t_groups[0].pieces[0] {
        *coefficient = q(2, 1);
    }
    assert!(check(&m).is_err(), "atan coefficient");
    let mut m = r.readable.clone();
    m.conditions[0].always_true = !m.conditions[0].always_true;
    assert!(check(&m).is_err(), "condition flag");
    let mut m = r.readable.clone();
    m.t_groups.clear();
    assert!(check(&m).is_err(), "dropped group");
    let mut m = r.readable.clone();
    m.field_part = r.e.field.one();
    assert!(check(&m).is_err(), "field part");
}
