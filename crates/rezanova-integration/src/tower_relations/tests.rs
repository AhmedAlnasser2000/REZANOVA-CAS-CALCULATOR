use super::*;
use crate::execution::Limits;
use crate::tower::Level;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(c: &mut Ctx, n: i64, d: i64) -> Rational {
    Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap()
}

/// Q(x)(t): t = log x, or θ = e^x.
fn tower(c: &mut Ctx, kind: Kind) -> Tower {
    let empty = Tower { levels: Vec::new() };
    let x = empty.generator(c, 1).unwrap();
    let rule = match kind {
        Kind::Logarithmic => empty.inverse(c, 1, &x).unwrap(),
        Kind::Exponential => empty.one(1),
    };
    Tower::new(
        c,
        vec![Level {
            kind,
            argument: x,
            rule,
            logarithm: kind == Kind::Logarithmic,
        }],
    )
    .unwrap()
}

#[test]
fn logarithmic_derivatives_at_every_level() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Logarithmic);
    let x = t.generator(&mut c, 1).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    let inv_x = t.inverse(&mut c, 1, &x).unwrap();
    let inv_x2 = t.embed(&mut c, 1, 2, &inv_x).unwrap();
    // D(t)/t = 1/(x·t) and 1/x = D(x)/x: two independent relations, with the factors t (this level) and x (below).
    let dt_t = t.div(&mut c, 2, &inv_x2, &g).unwrap();
    let r = tower_relations(&mut c, &t, 2, &[dt_t, inv_x2.clone()]).unwrap();
    assert_eq!(r.factors.len(), 2);
    assert_eq!(r.factors[0], g);
    assert_eq!(r.basis.len(), 2);
    assert!(r.independence.is_empty());
    // 1/(2x) is only a radical logarithmic derivative (index 2).
    let half = q(&mut c, 1, 2);
    let half = t.rational(&mut c, 2, &half).unwrap();
    let a = t.mul(&mut c, 2, &half, &inv_x2).unwrap();
    let m = tower_membership(&mut c, &t, 2, &a).unwrap();
    assert!(m.radical && !m.actual);
    assert_eq!(m.witness.unwrap().index, BigInt::from(2));
    // t is not one.
    let m = tower_membership(&mut c, &t, 2, &g).unwrap();
    assert!(!m.radical && m.witness.is_none());
}

#[test]
fn the_exponential_generator_and_resonance() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Exponential);
    // 1 = Dθ/θ: the relation −1·1 = −1·Dθ/θ (reduced echelon form's sign).
    let one = t.one(2);
    let r = tower_relations(&mut c, &t, 2, &[one]).unwrap();
    assert_eq!(r.factors, vec![t.generator(&mut c, 2).unwrap()]);
    let minus = q(&mut c, -1, 1);
    assert_eq!(r.basis.len(), 1);
    assert_eq!(r.basis[0].coefficients, vec![minus.clone()]);
    assert_eq!(r.basis[0].valuations, vec![minus]);
    // α = 3: a rational multiple of η = 1.
    let three = q(&mut c, 3, 1);
    let three = t.rational(&mut c, 1, &three).unwrap();
    let e = hyperexponential_resonance(&mut c, &t, 2, &three).unwrap();
    assert!(e.relations.is_none() && e.actual);
    let expected = q(&mut c, 3, 1);
    assert_eq!(e.exponent, Some(expected));
    // α = 1/x + 2: α − 2·η = D(x)/x.
    let x = t.generator(&mut c, 1).unwrap();
    let inv_x = t.inverse(&mut c, 1, &x).unwrap();
    let two = q(&mut c, 2, 1);
    let two = t.rational(&mut c, 1, &two).unwrap();
    let alpha = t.add(&mut c, 1, &inv_x, &two).unwrap();
    let e = hyperexponential_resonance(&mut c, &t, 2, &alpha).unwrap();
    assert!(e.relations.is_some() && e.actual);
    let expected = q(&mut c, 2, 1);
    assert_eq!(e.exponent, Some(expected));
    // α = x: no n.
    let e = hyperexponential_resonance(&mut c, &t, 2, &x).unwrap();
    assert!(!e.actual && e.exponent.is_none());
}

#[test]
fn a_tampered_relation_is_refused() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Logarithmic);
    let x = t.generator(&mut c, 1).unwrap();
    let inv_x = t.inverse(&mut c, 1, &x).unwrap();
    let inv_x2 = t.embed(&mut c, 1, 2, &inv_x).unwrap();
    let mut r = tower_relations(&mut c, &t, 2, core::slice::from_ref(&inv_x2)).unwrap();
    let two = q(&mut c, 2, 1);
    r.basis[0].valuations[0] = two;
    assert!(check_tower_relations(&mut c, &t, 2, &[inv_x2], &r).is_err());
}
