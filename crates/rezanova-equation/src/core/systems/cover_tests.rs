//! W2e step 3: the cover certificate over ℚ and the homogenized bound, on honest and tampered recipes.

use rezanova_bigint::BigInt;

use super::{homogenized_bound, rebuild};
use crate::core::algebra::modular::word_prime;
use crate::core::algebra::rational::Rational;
use crate::core::execution::Ctx;
use crate::core::systems::groebner::{Order, Poly, Term, groebner, normalize};
use crate::core::systems::monomial::{Mono, Packing};
use crate::core::systems::signature::tests::{cyclic4, katsura3, poly};
use crate::core::systems::signature::{ModRun, Outcome, Source, Step, input_mod, signature_basis};
use crate::core::test_support::TEST_BUDGET;

fn ctx() -> Ctx {
    Ctx::new(TEST_BUDGET, TEST_BUDGET)
}

fn modular(c: &mut Ctx, inputs: &[Poly], n: usize) -> ModRun {
    let k = Packing::new(n).unwrap();
    let p = word_prime(c, 0).unwrap().unwrap();
    let m: Vec<_> = inputs
        .iter()
        .map(|f| input_mod(c, &k, f, p).unwrap().unwrap())
        .collect();
    signature_basis(c, k, &m, p).unwrap().unwrap()
}

/// The leading monomials of the reduced basis over ℚ.
fn true_lms(c: &mut Ctx, inputs: &[Poly], n: usize) -> Vec<Mono> {
    let k = Packing::new(n).unwrap();
    let mut l: Vec<Mono> = groebner(c, Order::Grevlex, inputs)
        .unwrap()
        .iter()
        .map(|g| k.pack(&g[0].e).unwrap())
        .collect();
    l.sort();
    l
}

fn certify(inputs: &[Poly], n: usize) -> (Vec<Step>, Option<usize>) {
    let mut c = ctx();
    let run = modular(&mut c, inputs, n);
    let k = Packing::new(n).unwrap();
    let got = rebuild(&mut c, k, inputs, &run.steps)
        .unwrap()
        .expect("the honest recipe certifies");
    let mut lms = got.lms.clone();
    lms.sort();
    assert_eq!(lms, true_lms(&mut c, inputs, n));
    (run.steps, got.count)
}

#[test]
fn honest_recipes_certify_the_rational_basis() {
    let mut c = ctx();
    let (_, count) = certify(&katsura3(&mut c), 4);
    assert_eq!(count, Some(8));
    let (_, count) = certify(&cyclic4(&mut c), 4);
    assert_eq!(count, None);
    // Fractional coefficients: x² − 1/3, y − x/2 − 2/5.
    let fractions: Vec<Poly> = vec![
        normalize(
            &mut c,
            Order::Grevlex,
            &[
                Term {
                    e: vec![2, 0],
                    c: Rational::integer(BigInt::ONE),
                },
                Term {
                    e: vec![0, 0],
                    c: Rational {
                        num: BigInt::from(-1),
                        den: BigInt::from(3),
                    },
                },
            ],
        )
        .unwrap(),
        normalize(
            &mut c,
            Order::Grevlex,
            &[
                Term {
                    e: vec![0, 1],
                    c: Rational::integer(BigInt::ONE),
                },
                Term {
                    e: vec![1, 0],
                    c: Rational {
                        num: BigInt::from(-1),
                        den: BigInt::from(2),
                    },
                },
                Term {
                    e: vec![0, 0],
                    c: Rational {
                        num: BigInt::from(-2),
                        den: BigInt::from(5),
                    },
                },
            ],
        )
        .unwrap(),
    ];
    let (_, count) = certify(&fractions, 2);
    assert_eq!(count, Some(2));
    let redundant = vec![
        poly(&mut c, &[(1, &[2, 0]), (-1, &[0, 0])]),
        poly(&mut c, &[(1, &[0, 1]), (-1, &[0, 0])]),
        poly(&mut c, &[(1, &[2, 0]), (1, &[0, 1]), (-2, &[0, 0])]),
    ];
    let (steps, count) = certify(&redundant, 2);
    assert_eq!(count, Some(2));
    assert!(steps.iter().any(|s| s.outcome == Outcome::Syzygy));
    let none = vec![
        poly(&mut c, &[(1, &[1]), (-1, &[0])]),
        poly(&mut c, &[(1, &[1]), (-2, &[0])]),
    ];
    let (_, count) = certify(&none, 1);
    assert_eq!(count, Some(0));
}

/// A tampered recipe either fails, or (when it still happens to cover) certifies the true basis.
fn tampered(inputs: &[Poly], n: usize, steps: &[Step]) -> Result<(), &'static str> {
    let mut c = ctx();
    let k = Packing::new(n).unwrap();
    match rebuild(&mut c, k, inputs, steps).unwrap() {
        Err(e) => Err(e),
        Ok(got) => {
            let mut lms = got.lms;
            lms.sort();
            assert_eq!(
                lms,
                true_lms(&mut c, inputs, n),
                "a tampered recipe certified a wrong basis"
            );
            Ok(())
        }
    }
}

#[test]
fn tampered_recipes_fail_or_still_certify_the_true_basis() {
    let mut c = ctx();
    let inputs = katsura3(&mut c);
    let run = modular(&mut c, &inputs, 4);
    let steps = run.steps.clone();
    let k = Packing::new(4).unwrap();
    // The last element dropped: its J-pair is left uncovered.
    let mut s = steps.clone();
    s.pop();
    assert_eq!(tampered(&inputs, 4, &s), Err("a J-pair is not covered"));
    // An element called a syzygy.
    let mut s = steps.clone();
    let last = s.len() - 1;
    s[last].outcome = Outcome::Syzygy;
    assert_eq!(
        tampered(&inputs, 4, &s),
        Err("a step the recipe calls a syzygy does not reduce to zero")
    );
    // An input left out: its signature is missing.
    let s: Vec<Step> = steps.iter().copied().filter(|x| x.source != Source::Input(3)).collect();
    assert!(tampered(&inputs, 4, &s).is_err());
    // An element that does not exist yet, and a malformed monomial.
    let mut s = steps.clone();
    s[0].source = Source::Multiple { of: 99, t: Mono::ONE };
    assert_eq!(
        tampered(&inputs, 4, &s),
        Err("the recipe names an element not yet built")
    );
    let mut s = steps.clone();
    if let Some(i) = s.iter().position(|x| matches!(x.source, Source::Multiple { .. })) {
        if let Source::Multiple { of, .. } = s[i].source {
            s[i].source = Source::Multiple {
                of,
                t: Mono { d: 5, w: 1 },
            };
        }
        assert_eq!(tampered(&inputs, 4, &s), Err("the recipe holds a malformed monomial"));
    }
    // Every multiplier moved by x₀: whatever it builds lies in M, so it fails or still certifies the true basis.
    let s: Vec<Step> = steps
        .iter()
        .map(|x| match x.source {
            Source::Multiple { of, t } => Step {
                source: Source::Multiple {
                    of,
                    t: k.mul(t, k.variable(0)).unwrap(),
                },
                outcome: x.outcome,
            },
            _ => *x,
        })
        .collect();
    let _ = tampered(&inputs, 4, &s);
    // Another system's recipe.
    let other = cyclic4(&mut c);
    let foreign = modular(&mut c, &other, 4);
    let _ = tampered(&inputs, 4, &foreign.steps);
}

#[test]
fn the_homogenized_bound_holds_without_solutions_at_infinity_only() {
    let mut c = ctx();
    // Katsura-3: eight solutions and none at infinity.
    let k3 = katsura3(&mut c);
    assert_eq!(homogenized_bound(&mut c, &k3, 4).unwrap(), Some(8));
    // x² + y² − 1, x² − y² − 1/2: four points, none at infinity (x² = 3/4, y² = 1/4).
    let circle = vec![
        poly(&mut c, &[(1, &[2, 0]), (1, &[0, 2]), (-1, &[0, 0])]),
        poly(&mut c, &[(2, &[2, 0]), (-2, &[0, 2]), (-1, &[0, 0])]),
    ];
    assert_eq!(homogenized_bound(&mut c, &circle, 2).unwrap(), Some(4));
    // xy − 1, x² − 1: two points, and (0 : 1 : 0) at infinity.
    let hyperbola = vec![
        poly(&mut c, &[(1, &[1, 1]), (-1, &[0, 0])]),
        poly(&mut c, &[(1, &[2, 0]), (-1, &[0, 0])]),
    ];
    assert_eq!(homogenized_bound(&mut c, &hyperbola, 2).unwrap(), None);
    // Cyclic-4 is positive-dimensional.
    let c4 = cyclic4(&mut c);
    assert_eq!(homogenized_bound(&mut c, &c4, 4).unwrap(), None);
}
