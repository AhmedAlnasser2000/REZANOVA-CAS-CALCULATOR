// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::decision::integrate_rational;
use crate::execution::Limits;
use crate::normalize::{Node, NormalizationInput};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 44,
        allocation: 1 << 44,
    })
}

fn text(r: &Rational) -> String {
    if r.is_integer() {
        r.numerator().to_string_decimal()
    } else {
        format!(
            "{}/{}",
            r.numerator().to_string_decimal(),
            r.denominator().to_string_decimal()
        )
    }
}

fn quad(x: &Quad, d: &BigInt) -> String {
    let root = format!("√{}", d.to_string_decimal());
    match (x.a.is_zero(), x.b.is_zero()) {
        (_, true) => text(&x.a),
        (true, false) => format!("{}{root}", text(&x.b)),
        (false, false) => format!("({}+{}{root})", text(&x.a), text(&x.b)),
    }
}

fn poly(v: &[Quad], d: &BigInt) -> String {
    format!("[{}]", v.iter().map(|x| quad(x, d)).collect::<Vec<_>>().join(" "))
}

/// A compact rendering: groups separated by " ; ", pieces by " + ".
pub(super) fn render(r: &Readable) -> String {
    let groups: Vec<String> = r
        .groups
        .iter()
        .map(|g| {
            let pieces: Vec<String> = g
                .pieces
                .iter()
                .map(|p| match p {
                    Piece::Log {
                        coefficient,
                        numerator,
                        denominator,
                        absolute,
                    } => {
                        let arg = if denominator.len() == 1
                            && denominator[0].a == Rational::one()
                            && denominator[0].b.is_zero()
                        {
                            poly(numerator, &g.field)
                        } else {
                            format!("{}/{}", poly(numerator, &g.field), poly(denominator, &g.field))
                        };
                        if *absolute {
                            format!("{}·ln|{arg}|", quad(coefficient, &g.field))
                        } else {
                            format!("{}·ln({arg})", quad(coefficient, &g.field))
                        }
                    }
                    Piece::Atan { coefficient, argument } => {
                        format!("{}·atan({})", quad(coefficient, &g.field), poly(argument, &g.field))
                    }
                    Piece::RootSum { modulus, .. } => {
                        format!(
                            "rootsum({})",
                            modulus.coefficients().iter().map(text).collect::<Vec<_>>().join(" ")
                        )
                    }
                })
                .collect();
            format!("{}: {}", g.field.to_string_decimal(), pieces.join(" + "))
        })
        .collect();
    groups.join(" ; ")
}

/// The readable form of ∫ num/den dx (integer coefficients, low to high), checked by differentiation.
pub(super) fn readable_of(num: &[i64], den: &[i64]) -> (Readable, String) {
    let c = &mut ctx();
    let o = FormalDomain::new("x").unwrap();
    let p = |c: &mut Ctx, v: &[i64]| {
        o.x.make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
            .unwrap()
    };
    let (n, d) = (p(c, num), p(c, den));
    let f = o.fractions.make(c, &n, &d).unwrap();
    let input = NormalizationInput {
        nodes: Vec::from([Node::Rational(f)]),
        root: 0,
        supplied: Vec::new(),
    };
    let (normalization, candidate) = integrate_rational(c, &o, &input).unwrap();
    let readable = readable_rational(c, &o, &normalization, &candidate).unwrap();
    check_readable(c, &o, &normalization, &candidate, &readable).unwrap();
    let shown = render(&readable);
    (readable, shown)
}

/// The familiar forms, each also proved by `check_readable` inside `readable_of`.
#[test]
fn classic_integrals_read_as_in_textbooks() {
    for (n, d, expected) in [
        (&[1][..], &[1, 0, 1][..], "1: 1·atan([0 1])"),
        (&[1], &[-1, 0, 1], "1: 1/2·ln|[-1 1]/[1 1]|"),
        (&[1], &[2, 0, 1], "2: 1/2√2·atan([0 1/2√2])"),
        (&[1], &[-2, 0, 1], "2: 1/4√2·ln|[-1√2 1]/[1√2 1]|"),
        (
            &[1],
            &[1, 0, 0, 1],
            "1: 1/3·ln|[1 1]| ; 3: -1/6·ln([1 -1 1]) + 1/3√3·atan([-1/3√3 2/3√3])",
        ),
        (
            &[1],
            &[1, 0, 0, 0, 1],
            "2: 1/8√2·ln([1 1√2 1]/[1 -1√2 1]) + 1/4√2·atan([1 1√2]) + 1/4√2·atan([-1 1√2])",
        ),
        (
            &[1],
            &[-1, -1, 0, 0, 0, 1],
            "0: rootsum(-1/2869 15/2869 -80/2869 160/2869 0 1)",
        ),
        (&[0, 1], &[5, 2, 1], "1: 1/2·ln([5 2 1]) + -1/2·atan([1/2 1/2])"),
        (&[1], &[-1, -2, 1], "2: 1/4√2·ln|[(-1+-1√2) 1]/[(-1+1√2) 1]|"),
        (
            &[1, 0, 0, 1],
            &[-2, 1, -4, 2, -2, 1],
            "1: 9/25·ln|[-2 1]| + -9/50·ln([1 0 1]) + -1/50·atan([0 1])",
        ),
    ] {
        assert_eq!(readable_of(n, d).1, expected);
    }
}

#[test]
fn always_true_conditions_are_proved() {
    // ∫1/(x²+1): both conditions (x²+1 ≠ 0 twice over) can never fail.
    let (r, _) = readable_of(&[1], &[1, 0, 1]);
    assert!(r.conditions.iter().all(|c| c.always_true));
    // ∫1/(x²−1): x²−1 ≠ 0 can fail.
    let (r, _) = readable_of(&[1], &[-1, 0, 1]);
    assert!(r.conditions.iter().any(|c| !c.always_true));
}

/// Changes one value of a readable form at a time; every change must be rejected.
#[test]
fn tampered_readable_forms_are_rejected() {
    let c = &mut ctx();
    let o = FormalDomain::new("x").unwrap();
    for (num, den) in [
        (&[1][..], &[1, 0, 0, 1][..]),
        (&[1], &[1, 0, 0, 0, 1]),
        (&[1, 0, 0, 1], &[-2, 1, -4, 2, -2, 1]),
    ] {
        let p = |c: &mut Ctx, v: &[i64]| {
            o.x.make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
                .unwrap()
        };
        let (n, d) = (p(c, num), p(c, den));
        let f = o.fractions.make(c, &n, &d).unwrap();
        let input = NormalizationInput {
            nodes: Vec::from([Node::Rational(f)]),
            root: 0,
            supplied: Vec::new(),
        };
        let (normalization, candidate) = integrate_rational(c, &o, &input).unwrap();
        let good = readable_rational(c, &o, &normalization, &candidate).unwrap();
        let one = Rational::one();
        let mut mutants: Vec<Readable> = Vec::new();
        let gi = good.groups.iter().position(|g| !g.field.is_zero()).unwrap();
        for (k, piece) in good.groups[gi].pieces.iter().enumerate() {
            let mut changed = piece.clone();
            match &mut changed {
                Piece::Log { coefficient, .. } | Piece::Atan { coefficient, .. } => {
                    coefficient.a = coefficient.a.add(c, &one).unwrap()
                }
                Piece::RootSum { .. } => continue,
            }
            let mut m = good.clone();
            m.groups[gi].pieces[k] = changed;
            mutants.push(m);
            let mut changed = piece.clone();
            match &mut changed {
                Piece::Log { numerator, .. } => numerator[0].a = numerator[0].a.add(c, &one).unwrap(),
                Piece::Atan { argument, .. } => argument[0].a = argument[0].a.add(c, &one).unwrap(),
                Piece::RootSum { .. } => continue,
            }
            let mut m = good.clone();
            m.groups[gi].pieces[k] = changed;
            mutants.push(m);
            if let Piece::Log { absolute: true, .. } = piece {
                let mut m = good.clone();
                if let Piece::Log { absolute, .. } = &mut m.groups[gi].pieces[k] {
                    *absolute = false;
                }
                mutants.push(m);
            }
        }
        let mut m = good.clone();
        m.groups[gi].pieces.pop();
        mutants.push(m);
        let mut m = good.clone();
        m.conditions[0].always_true = !m.conditions[0].always_true;
        mutants.push(m);
        let mut m = good.clone();
        m.groups.remove(gi);
        mutants.push(m);
        for (i, m) in mutants.iter().enumerate() {
            let result = check_readable(c, &o, &normalization, &candidate, m);
            assert!(
                result.is_err(),
                "mutant {i} of ∫{num:?}/{den:?} was accepted: {}",
                render(m)
            );
        }
    }
}
