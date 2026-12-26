// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::execution::Limits;
use crate::multivariate::Term;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn mv(c: &mut Ctx, r: &MvRing<RationalField>, terms: &[(i64, &[u64])]) -> Mv<Rational> {
    let terms = terms.iter().map(|&(k, p)| Term {
        powers: p.into(),
        coefficient: Rational::integer(BigInt::from(k)),
    });
    r.make(c, terms.collect()).unwrap()
}

fn summary(choice: &FactorChoice) -> (Vec<i64>, u64, Vec<Vec<u64>>) {
    (
        choice.point.iter().map(|v| v.to_i64().unwrap()).collect(),
        choice.prime,
        choice.modular.iter().map(|f| f.coefficients().to_vec()).collect(),
    )
}

#[test]
fn the_first_point_keeps_degree_and_square_freeness() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    // x^2 − y: z^2 at y = 0 is not square-free; y = −1 gives z^2 + 1, a square mod 2 and irreducible mod 3.
    let p = mv(c, &r, &[(1, &[2, 0]), (-1, &[0, 1])]);
    assert_eq!(summary(&choose(c, &r, &p).unwrap()), (vec![-1], 3, vec![vec![1, 0, 1]]));
    // (x − y)(x + y + 1): z(z + 1) at the origin, split mod 2, factors by coefficients from the top down.
    let p = mv(c, &r, &[(1, &[2, 0]), (1, &[1, 0]), (-1, &[0, 2]), (-1, &[0, 1])]);
    let choice = choose(c, &r, &p).unwrap();
    assert_eq!(summary(&choice), (vec![0], 2, vec![vec![0, 1], vec![1, 1]]));
    assert_eq!(choice.image, [BigInt::ZERO, BigInt::ONE, BigInt::ONE]);
    // y·x^2 + x + 1 loses its degree at y = 0.
    let p = mv(c, &r, &[(1, &[2, 1]), (1, &[1, 0]), (1, &[0, 0])]);
    let choice = choose(c, &r, &p).unwrap();
    assert_eq!(summary(&choice), (vec![-1], 2, vec![vec![1, 1, 1]]));
    assert_eq!(choice.raw.last(), Some(&BigInt::from(-1)));
}

/// The leading coefficient of the specialization itself, not only of its primitive part, must be a unit.
#[test]
fn the_prime_must_not_divide_the_original_leading_coefficient() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    // 2x^2 + (y + 2)x + 2: the image 2(z^2 + z + 1) is square-free mod 2 but its leading coefficient is not a unit
    // there; mod 3 it is (z − 1)^2; mod 5 it is irreducible.
    let p = mv(c, &r, &[(2, &[2, 0]), (1, &[1, 1]), (2, &[1, 0]), (2, &[0, 0])]);
    let choice = choose(c, &r, &p).unwrap();
    assert_eq!(summary(&choice), (vec![0], 5, vec![vec![1, 1, 1]]));
    assert_eq!(choice.raw, [BigInt::from(2), BigInt::from(2), BigInt::from(2)]);
}

#[test]
fn three_variables_walk_the_first_shell() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 3));
    // x^2 − yz: at (y, z) = (−1, −1), x^2 − 1 splits mod 3 into z + 1 and z + 2.
    let p = mv(c, &r, &[(1, &[2, 0, 0]), (-1, &[0, 1, 1])]);
    let choice = choose(c, &r, &p).unwrap();
    assert_eq!(summary(&choice), (vec![-1, -1], 3, vec![vec![1, 1], vec![2, 1]]));
    let constant = mv(c, &r, &[(1, &[0, 1, 0])]);
    assert_eq!(choose(c, &r, &constant).unwrap_err().code, Code::InvalidInput);
}

#[test]
fn a_univariate_input_has_only_the_empty_point() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 1));
    let p = mv(c, &r, &[(1, &[4]), (-1, &[0])]);
    let choice = choose(c, &r, &p).unwrap();
    // x^4 − 1 is square-free mod 3 (mod 2 it is (x + 1)^4): (x + 1)(x + 2)(x^2 + 1).
    assert_eq!(
        summary(&choice),
        (vec![], 3, vec![vec![1, 1], vec![2, 1], vec![1, 0, 1]])
    );
    let square = mv(c, &r, &[(1, &[2]), (2, &[1]), (1, &[0])]);
    assert_eq!(choose(c, &r, &square).unwrap_err().code, Code::VerificationFailed);
}

/// TypeScript's leaves for (x − y)(x + y + 1): at the origin modulo 2 the images are z and z + 1, masks 1 and 2.
#[test]
fn factors_come_in_typescript_order() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    let a = mv(c, &r, &[(1, &[1, 0]), (-1, &[0, 1])]);
    let b = mv(c, &r, &[(1, &[1, 0]), (1, &[0, 1]), (1, &[0, 0])]);
    let ab = r.mul(c, &a, &b).unwrap();
    assert_eq!(factor_multivariate(c, &r, &ab).unwrap(), [a.clone(), b.clone()]);
    // The order depends only on the masks, not on the order the factors were found in.
    let swapped = typescript_order(c, &r, &ab, vec![b.clone(), a.clone()]).unwrap();
    assert_eq!(swapped, [a, b]);
}

#[test]
fn absent_variables_are_dropped_and_restored() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 4));
    // (x^2 − w − 1)(x + w) in Q[x, y, z, w]: y and z do not occur.
    let a = mv(c, &r, &[(1, &[2, 0, 0, 0]), (-1, &[0, 0, 0, 1]), (-1, &[0, 0, 0, 0])]);
    let b = mv(c, &r, &[(1, &[1, 0, 0, 0]), (1, &[0, 0, 0, 1])]);
    let ab = r.mul(c, &a, &b).unwrap();
    let leaves = factor_multivariate(c, &r, &ab).unwrap();
    assert_eq!(leaves.len(), 2);
    assert!(leaves.contains(&a) && leaves.contains(&b));
    // Univariate in disguise: (x^2 − 2)(x + 3) with three absent inner variables.
    let u = mv(c, &r, &[(1, &[2, 0, 0, 0]), (-2, &[0, 0, 0, 0])]);
    let v = mv(c, &r, &[(1, &[1, 0, 0, 0]), (3, &[0, 0, 0, 0])]);
    let uv = r.mul(c, &u, &v).unwrap();
    let leaves = factor_multivariate(c, &r, &uv).unwrap();
    assert!(leaves.len() == 2 && leaves.contains(&u) && leaves.contains(&v));
    // An irreducible input is its own leaf.
    assert_eq!(factor_multivariate(c, &r, &a).unwrap(), [a]);
}

#[test]
fn certified_factorizations_verify_and_wrong_claims_fail() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 3));
    // Bivariate after dropping z, multivariate, univariate and linear inputs.
    let a = mv(c, &r, &[(1, &[2, 0, 0]), (-1, &[0, 1, 0]), (-1, &[0, 0, 0])]);
    let b = mv(c, &r, &[(1, &[1, 0, 0]), (1, &[0, 1, 0])]);
    let m = mv(c, &r, &[(1, &[2, 0, 0]), (-1, &[0, 1, 1]), (-1, &[0, 0, 0])]);
    let n = mv(c, &r, &[(1, &[1, 0, 0]), (1, &[0, 1, 0]), (-2, &[0, 0, 1])]);
    let u = mv(c, &r, &[(1, &[2, 0, 0]), (-2, &[0, 0, 0])]);
    let w = mv(c, &r, &[(1, &[1, 0, 0]), (3, &[0, 0, 0])]);
    let inputs = [
        r.mul(c, &a, &b).unwrap(),
        r.mul(c, &m, &n).unwrap(),
        r.mul(c, &u, &w).unwrap(),
        b.clone(),
    ];
    for input in &inputs {
        let claim = factor_certified_multivariate(c, &r, input).unwrap();
        verify_factored(c, &r, input, &claim).unwrap();
        if claim.factors.len() > 1 {
            // The same evidence cannot certify the input itself as irreducible.
            let coarse = Factored {
                factors: vec![input.clone()],
                evidence: claim.evidence.clone(),
            };
            assert_eq!(
                verify_factored(c, &r, input, &coarse).unwrap_err().code,
                Code::VerificationFailed
            );
        }
    }
    let claim = factor_certified_multivariate(c, &r, &inputs[1]).unwrap();
    assert!(matches!(claim.evidence, Evidence::Line { .. }));
    let claim = factor_certified_multivariate(c, &r, &inputs[0]).unwrap();
    assert!(matches!(claim.evidence, Evidence::Bivariate { .. }));
}

/// The same factors as PORT1's `factor_rational`, possibly in another order; leaves come in TypeScript's order.
#[test]
fn rational_factors_in_typescript_order() {
    let c = &mut ctx();
    let q = PolyRing::new(RationalField, "x").unwrap();
    let make = |c: &mut Ctx, cs: &[i64]| {
        q.make(c, cs.iter().map(|&v| Rational::integer(BigInt::from(v))).collect())
            .unwrap()
    };
    // (x^2 + 1)(x − 3)(x + 2)^2 (2x − 1).
    let parts = [
        make(c, &[1, 0, 1]),
        make(c, &[-3, 1]),
        make(c, &[2, 1]),
        make(c, &[2, 1]),
        make(c, &[-1, 2]),
    ];
    let mut p = q.one();
    for f in &parts {
        p = q.mul(c, &p, f).unwrap();
    }
    let ordered = factor_rational_ordered(c, &q, &p).unwrap().unwrap();
    let port1 = crate::factor::factor_rational(c, &q, &p).unwrap().unwrap();
    assert_eq!(ordered.unit, port1.unit);
    let mut a = ordered.factors.clone();
    let mut b = port1.factors.clone();
    a.sort_by_key(|(g, m)| {
        (
            *m,
            g.coefficients()
                .iter()
                .map(|v| v.numerator().to_i64().unwrap())
                .collect::<Vec<_>>(),
        )
    });
    b.sort_by_key(|(g, m)| {
        (
            *m,
            g.coefficients()
                .iter()
                .map(|v| v.numerator().to_i64().unwrap())
                .collect::<Vec<_>>(),
        )
    });
    assert_eq!(a, b);
    // Multiplicity 1 first, then 2.
    assert_eq!(ordered.factors.last().unwrap().1, 2);
    assert!(factor_rational_ordered(c, &q, &q.zero()).unwrap().is_none());
}

fn replay() -> Ctx {
    let mut c = ctx();
    c.forbid_producers();
    c
}

/// Evidence encoded, written to bytes, read back and decoded with factors at `arity` and multivariate lifts at
/// `compressed`.
fn wire(c: &mut Ctx, claim: &Factored, arity: usize, compressed: usize) -> Res<Factored> {
    use crate::proof::tree::{self, TREE_BOUNDS};
    let bytes = tree::encode(c, 0x9A02, &crate::proof::encode::factored(claim))?;
    let back = tree::decode(c, 0x9A02, &bytes, TREE_BOUNDS)?;
    crate::proof::decode::factored(c, &back, arity, compressed)
}

/// 9A G2a: Lecerf's (z)^{2d} certificate for F = (x₀² + z₁ + 2z₂)(x₀ + z₁ − z₂ + 3) in Q[x₀, z₁, z₂, z₃], where z₃
/// does not occur: the lifts live in the compressed ring of three variables. With its rank witness it is checked
/// with every producer refused, it is read back at the compressed arity, and lifts of another ring are refused.
#[test]
fn multivariate_evidence_with_a_dropped_variable() {
    let (c, full, small) = (&mut ctx(), MvRing::new(RationalField, 4), MvRing::new(RationalField, 3));
    let a = mv(c, &small, &[(1, &[2, 0, 0]), (1, &[0, 1, 0]), (2, &[0, 0, 1])]);
    let b = mv(
        c,
        &small,
        &[(1, &[1, 0, 0]), (1, &[0, 1, 0]), (-1, &[0, 0, 1]), (3, &[0, 0, 0])],
    );
    let f = small.mul(c, &a, &b).unwrap();
    let mut stash = None;
    let mut univariate = |ctx: &mut Ctx, cs: &[BigInt]| -> Res<Vec<Poly<Rational>>> {
        let certified = factor_certified(ctx, cs)?;
        let out = seeds(ctx, &certified)?;
        stash = Some(certified);
        Ok(out)
    };
    let m = multivariate(c, &small, &f, &mut univariate).unwrap();
    let image = stash.unwrap();
    let used = [0, 1, 2];
    let ff = expand(c, &full, &used, &f).unwrap();
    let factors = m
        .factors
        .iter()
        .map(|g| expand(c, &full, &used, g))
        .collect::<Res<Vec<_>>>()
        .unwrap();
    let claim = Factored {
        factors: typescript_order(c, &full, &ff, factors).unwrap(),
        evidence: Evidence::Multivariate {
            slopes: m.slopes.clone(),
            shifts: m.shifts.clone(),
            image: image.clone(),
            lifted: m.lifted.clone(),
            witness: Some(m.witness.clone()),
        },
    };
    verify_factored(&mut replay(), &full, &ff, &claim).unwrap();
    assert_eq!(compressed_arity(c, 4, &ff).unwrap(), 3);
    assert_eq!(wire(c, &claim, 4, 3).unwrap(), claim);
    // The full arity is refused at decoding, and lifts expanded to it are refused by the checker.
    assert!(wire(c, &claim, 4, 4).is_err());
    let mut wide = claim.clone();
    if let Evidence::Multivariate { lifted, .. } = &mut wide.evidence {
        *lifted = lifted
            .iter()
            .map(|l| expand(c, &full, &used, l))
            .collect::<Res<Vec<_>>>()
            .unwrap();
    }
    let e = verify_factored(c, &full, &ff, &wide).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::VerificationFailed, "multivariate lift arity")
    );
    // The form written before 9A G2a (no witness) is still read, and its check needs a producer.
    let mut old = claim.clone();
    if let Evidence::Multivariate { witness, .. } = &mut old.evidence {
        *witness = None;
    }
    let back = wire(c, &old, 4, 3).unwrap();
    assert_eq!(back, old);
    verify_factored(c, &full, &ff, &back).unwrap();
    let e = verify_factored(&mut replay(), &full, &ff, &back).unwrap_err();
    assert!(e.reason.contains("solve_linear_system"));
    // A tampered witness is refused.
    let mut forged = claim.clone();
    if let Evidence::Multivariate { witness: Some(w), .. } = &mut forged.evidence {
        w.columns.reverse();
        w.columns.push(0);
    }
    assert_eq!(
        verify_factored(&mut replay(), &full, &ff, &forged).unwrap_err().code,
        Code::VerificationFailed
    );
}

/// 9A G2a: line evidence over three inner variables, one of them absent, is checked with every producer refused and
/// read back with its lifts in two variables; the form without a witness still reads and needs a producer; a lift
/// at another arity is refused.
#[test]
fn line_evidence_round_trips_and_refuses_other_arities() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 4));
    // (x² − yz − 1)(x + y − 2z), w absent.
    let m = mv(c, &r, &[(1, &[2, 0, 0, 0]), (-1, &[0, 1, 1, 0]), (-1, &[0, 0, 0, 0])]);
    let n = mv(c, &r, &[(1, &[1, 0, 0, 0]), (1, &[0, 1, 0, 0]), (-2, &[0, 0, 1, 0])]);
    let input = r.mul(c, &m, &n).unwrap();
    let claim = factor_certified_multivariate(c, &r, &input).unwrap();
    let Evidence::Line { lifted, witness, .. } = &claim.evidence else {
        panic!("line evidence");
    };
    assert!(witness.is_some() && lifted.iter().all(|l| l.terms()[0].powers.len() == 2));
    verify_factored(&mut replay(), &r, &input, &claim).unwrap();
    let compressed = compressed_arity(c, 4, &input).unwrap();
    assert_eq!(compressed, 3);
    assert_eq!(wire(c, &claim, 4, compressed).unwrap(), claim);
    let mut old = claim.clone();
    if let Evidence::Line { witness, .. } = &mut old.evidence {
        *witness = None;
    }
    let back = wire(c, &old, 4, compressed).unwrap();
    assert_eq!(back, old);
    verify_factored(c, &r, &input, &back).unwrap();
    assert!(verify_factored(&mut replay(), &r, &input, &back).is_err());
    let mut wide = claim.clone();
    if let Evidence::Line { lifted, .. } = &mut wide.evidence {
        let three = MvRing::new(RationalField, 3);
        lifted[0] = expand(c, &three, &[0, 1], &lifted[0]).unwrap();
    }
    let e = verify_factored(c, &r, &input, &wide).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::VerificationFailed, "line lift arity")
    );
}
