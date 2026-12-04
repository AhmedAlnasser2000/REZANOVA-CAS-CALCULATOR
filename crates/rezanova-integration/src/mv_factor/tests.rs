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
