// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Reading proof trees back into evidence (PORT3 G5c): the inverse of [`super::encode`].
//!
//! Every element is read at the height its position fixes (a tower element's arity is its height), so a proof cannot
//! hand a verifier an element of another field. Values are built by the normalizing constructors (polynomials
//! trimmed, multivariate polynomials sorted, fractions reduced), and replay re-encodes the evidence it read and
//! demands the same bytes: one check that refuses every non-canonical form at once.

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::QxElement;
use crate::coefficients::{Descended, RowEvidence};
use crate::compact::{CompactOutcome, CompactSolution};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::factor::Factorization;
use crate::field::RationalField;
use crate::finite::PrimeField;
use crate::integer_roots::{IntegerRoots, RootLifting};
use crate::knapsack::{Chain, Step};
use crate::lattice::Matrix;
use crate::limited::{Limited as QLimited, LimitedPair};
use crate::linear::{LinearSolution, LinearSystem, Outcome, RowOperation};
use crate::log_relations::{LogRelations, RadicalRelation};
use crate::multivariate::{Mv, MvRing, Term};
use crate::mv_factor::{Evidence, Factored, RationalFactorEvidence, RationalPart};
use crate::param_rde::{ParametricPair, ParametricRde, RdeDenominator};
use crate::poly::{Bezout, Division, Poly, PolyRing};
use crate::rational::Rational;
use crate::rde::{Resonance as QResonance, Triple};
use crate::square_free::{SquareFree, SquareFreeFactor};
use crate::tower::{Element, Tower};
use crate::tower_derivative::Derivative;
use crate::tower_factor::{FactorComponent, TowerFactorization};
use crate::tower_field::TowerField;
use crate::tower_poles::{ConstantExtraction, FractionValuation, PoleResonance, SignedRoots, TowerRoots, Valuation};
use crate::univariate::{Certificate, Certified};
use crate::zmv::{ZPoly, ZRing};

use super::tree::Node;

/// A tree node.
pub type N = Rc<Node>;

/// The code of a malformed proof.
pub const BAD: Code = Code::InvalidInput;

/// A list of exactly `len` children.
pub fn items<'n>(n: &'n N, len: usize, what: &str) -> Res<&'n [N]> {
    match &**n {
        Node::List(xs) if xs.len() == len => Ok(xs),
        _ => fail(BAD, what),
    }
}
/// A list.
pub fn seq<'n>(n: &'n N, what: &str) -> Res<&'n [N]> {
    match &**n {
        Node::List(xs) => Ok(xs),
        _ => fail(BAD, what),
    }
}
/// Rust's own certificates: a list of exactly `len`.
pub fn owned<'n>(n: &'n N, len: usize, what: &str) -> Res<&'n [N]> {
    match &**n {
        Node::Own(x) => items(x, len, what),
        _ => fail(BAD, what),
    }
}
/// Nothing, or the piece read by `f`.
pub fn optional<'n, T>(n: &'n N, f: impl FnOnce(&'n N) -> Res<T>) -> Res<Option<T>> {
    if matches!(**n, Node::Null) {
        Ok(None)
    } else {
        f(n).map(Some)
    }
}
/// A list of pieces each read by `f`.
pub fn each<'n, T>(n: &'n N, what: &str, mut f: impl FnMut(&'n N) -> Res<T>) -> Res<Vec<T>> {
    let xs = seq(n, what)?;
    let mut out = Vec::with_capacity(xs.len());
    for x in xs {
        out.push(f(x)?);
    }
    Ok(out)
}
/// Text.
pub fn text<'n>(n: &'n N, what: &str) -> Res<&'n str> {
    match &**n {
        Node::Text(t) => Ok(t),
        _ => fail(BAD, what),
    }
}
/// A list whose first child is a tag.
pub fn tagged<'n>(n: &'n N, what: &str) -> Res<(&'n str, &'n [N])> {
    let xs = seq(n, what)?;
    let Some(first) = xs.first() else {
        return fail(BAD, what);
    };
    Ok((text(first, what)?, &xs[1..]))
}
/// An integer.
pub fn integer(n: &N, what: &str) -> Res<BigInt> {
    match &**n {
        Node::Int(v) => Ok(v.clone()),
        _ => fail(BAD, what),
    }
}
/// A natural number of 64 bits.
pub fn natural(n: &N, what: &str) -> Res<u64> {
    match integer(n, what)?.to_u64() {
        Some(v) => Ok(v),
        None => fail(BAD, what),
    }
}
/// A size.
pub fn size(n: &N, what: &str) -> Res<usize> {
    usize::try_from(natural(n, what)?).or_else(|_| fail(BAD, what))
}
/// A signed integer of 64 bits.
pub fn whole(n: &N, what: &str) -> Res<i64> {
    match integer(n, what)?.to_i64() {
        Some(v) => Ok(v),
        None => fail(BAD, what),
    }
}
/// A flag (1 or 0).
pub fn flag(n: &N, what: &str) -> Res<bool> {
    match natural(n, what)? {
        0 => Ok(false),
        1 => Ok(true),
        _ => fail(BAD, what),
    }
}
/// A rational.
pub fn rational(n: &N, what: &str) -> Res<Rational> {
    match &**n {
        Node::Rational(v) => Ok(v.clone()),
        _ => fail(BAD, what),
    }
}
/// Rationals.
pub fn rationals(n: &N, what: &str) -> Res<Vec<Rational>> {
    each(n, what, |x| rational(x, what))
}
/// Integers.
pub fn integers(n: &N, what: &str) -> Res<Vec<BigInt>> {
    each(n, what, |x| integer(x, what))
}
/// Natural numbers.
pub fn naturals(n: &N, what: &str) -> Res<Vec<u64>> {
    each(n, what, |x| natural(x, what))
}
/// Sizes.
pub fn sizes(n: &N, what: &str) -> Res<Vec<usize>> {
    each(n, what, |x| size(x, what))
}
/// A matrix over Q.
pub fn qmatrix(n: &N, what: &str) -> Res<Vec<Vec<Rational>>> {
    each(n, what, |r| rationals(r, what))
}

/// An integer's decimal text.
fn decimal(ctx: &mut Ctx, s: &str, what: &str) -> Res<BigInt> {
    ctx.tick(s.len() as u64 + 1)?;
    s.parse::<BigInt>().or_else(|_| fail(BAD, what))
}
/// A rational's text, `n` or `n/d`.
fn rational_text(ctx: &mut Ctx, s: &str, what: &str) -> Res<Rational> {
    match s.split_once('/') {
        None => Ok(Rational::integer(decimal(ctx, s, what)?)),
        Some((n, d)) => {
            let (n, d) = (decimal(ctx, n, what)?, decimal(ctx, d, what)?);
            demand(!d.is_zero(), BAD, what)?;
            Rational::new(ctx, &n, &d)
        }
    }
}
/// Comma-joined rationals (none when empty).
fn rational_list(ctx: &mut Ctx, s: &str, what: &str) -> Res<Vec<Rational>> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',').map(|x| rational_text(ctx, x, what)).collect()
}
/// Rationals as the parity text prints them: comma-joined, `-` when none.
pub fn qs(ctx: &mut Ctx, n: &N, what: &str) -> Res<Vec<Rational>> {
    let s = text(n, what)?;
    if s == "-" {
        Ok(Vec::new())
    } else {
        rational_list(ctx, s, what)
    }
}
/// A radical relation's text `coefficients|valuations|index|powers`.
pub fn relation(ctx: &mut Ctx, n: &N) -> Res<RadicalRelation> {
    const WHAT: &str = "radical relation";
    let parts: Vec<&str> = text(n, WHAT)?.split('|').collect();
    demand(parts.len() == 4, BAD, WHAT)?;
    let powers = if parts[3].is_empty() {
        Vec::new()
    } else {
        parts[3]
            .split(',')
            .map(|x| decimal(ctx, x, WHAT))
            .collect::<Res<Vec<_>>>()?
    };
    Ok(RadicalRelation {
        coefficients: rational_list(ctx, parts[0], WHAT)?,
        valuations: rational_list(ctx, parts[1], WHAT)?,
        index: decimal(ctx, parts[2], WHAT)?,
        powers,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Elements and polynomials.

/// A tower element of height `h`.
pub fn el(n: &N, h: usize, what: &str) -> Res<Element> {
    match &**n {
        Node::Element(a, e) if *a == h => Ok(e.clone()),
        _ => fail(BAD, what),
    }
}
/// Elements of height `h`.
pub fn els(n: &N, h: usize, what: &str) -> Res<Vec<Element>> {
    each(n, what, |x| el(x, h, what))
}
/// A polynomial whose coefficients have height `h` (over the level h + 1).
pub fn poly(ctx: &mut Ctx, n: &N, h: usize, what: &str) -> Res<Poly<Element>> {
    let cs = els(n, h, what)?;
    let empty = Tower { levels: Vec::new() };
    PolyRing::new(TowerField { tower: &empty, h }, "t")?.make(ctx, cs)
}
/// Polynomials.
pub fn polys(ctx: &mut Ctx, n: &N, h: usize, what: &str) -> Res<Vec<Poly<Element>>> {
    each(n, what, |x| poly(ctx, x, h, what))
}
/// A division.
pub fn div(ctx: &mut Ctx, n: &N, h: usize) -> Res<Division<Element>> {
    let x = items(n, 2, "division")?;
    Ok(Division {
        quotient: poly(ctx, &x[0], h, "division quotient")?,
        remainder: poly(ctx, &x[1], h, "division remainder")?,
    })
}
/// Divisions.
pub fn divs(ctx: &mut Ctx, n: &N, h: usize) -> Res<Vec<Division<Element>>> {
    each(n, "divisions", |x| div(ctx, x, h))
}
/// A Bezout identity.
pub fn bez(ctx: &mut Ctx, n: &N, h: usize) -> Res<Bezout<Element>> {
    let x = items(n, 3, "Bezout identity")?;
    Ok(Bezout {
        gcd: poly(ctx, &x[0], h, "Bezout gcd")?,
        s: poly(ctx, &x[1], h, "Bezout s")?,
        t: poly(ctx, &x[2], h, "Bezout t")?,
    })
}
/// A derivative at height `h`.
pub fn der(n: &N, h: usize) -> Res<Derivative> {
    let x = items(n, 2, "derivative")?;
    Ok(Derivative {
        input: el(&x[0], h, "derivative input")?,
        derivative: el(&x[1], h, "derivative value")?,
    })
}
/// Derivatives at height `h`.
pub fn ders(n: &N, h: usize) -> Res<Vec<Derivative>> {
    each(n, "derivatives", |x| der(x, h))
}

/// A polynomial over Q.
pub fn qpoly(ctx: &mut Ctx, n: &N) -> Res<Poly<Rational>> {
    let cs = rationals(n, "polynomial over Q")?;
    PolyRing::new(RationalField, "x")?.make(ctx, cs)
}
/// Polynomials over Q.
pub fn qpolys(ctx: &mut Ctx, n: &N) -> Res<Vec<Poly<Rational>>> {
    each(n, "polynomials over Q", |x| qpoly(ctx, x))
}
/// A Bezout identity over Q.
pub fn qbez(ctx: &mut Ctx, n: &N) -> Res<Bezout<Rational>> {
    let x = items(n, 3, "Bezout identity over Q")?;
    Ok(Bezout {
        gcd: qpoly(ctx, &x[0])?,
        s: qpoly(ctx, &x[1])?,
        t: qpoly(ctx, &x[2])?,
    })
}
/// Bezout identities over Q.
pub fn qbezs(ctx: &mut Ctx, n: &N) -> Res<Vec<Bezout<Rational>>> {
    each(n, "Bezout identities over Q", |x| qbez(ctx, x))
}
/// A multivariate polynomial over Q with `arity` variables.
pub fn mv(ctx: &mut Ctx, n: &N, arity: usize) -> Res<Mv<Rational>> {
    match &**n {
        Node::Poly(a, terms) if *a == arity => MvRing::new(RationalField, arity).make(ctx, terms.clone()),
        _ => fail(BAD, "multivariate polynomial"),
    }
}
fn mvs(ctx: &mut Ctx, n: &N, arity: usize) -> Res<Vec<Mv<Rational>>> {
    each(n, "multivariate polynomials", |x| mv(ctx, x, arity))
}
/// A multivariate polynomial over Z with `arity` variables.
pub fn zpoly(ctx: &mut Ctx, n: &N, arity: usize) -> Res<ZPoly> {
    let Node::Poly(a, terms) = &**n else {
        return fail(BAD, "integer polynomial");
    };
    demand(*a == arity, BAD, "integer polynomial arity")?;
    let mut out = Vec::with_capacity(terms.len());
    for t in terms {
        demand(t.coefficient.is_integer(), BAD, "integer polynomial coefficient")?;
        out.push(Term {
            powers: t.powers.clone(),
            coefficient: t.coefficient.numerator().clone(),
        });
    }
    ZRing::new(arity).make(ctx, out)
}
/// An element of Q(x) (one of height 1).
pub fn qx(ctx: &mut Ctx, n: &N) -> Res<QxElement> {
    let e = el(n, 1, "element of Q(x)")?;
    let k = crate::tower_relations::qx()?;
    crate::tower_relations::to_qx(ctx, &k, &e)
}

// ---------------------------------------------------------------------------------------------------------------
// Rust's own certificates.

/// A linear system over Q.
pub fn system(n: &N) -> Res<LinearSystem<Rational>> {
    let x = items(n, 3, "linear system")?;
    Ok(LinearSystem {
        columns: size(&x[0], "system columns")?,
        matrix: qmatrix(&x[1], "system matrix")?,
        rhs: rationals(&x[2], "system right-hand side")?,
    })
}
/// An elimination over Q.
pub fn linear(n: &N) -> Res<LinearSolution<Rational>> {
    const WHAT: &str = "elimination";
    let x = items(n, 4, WHAT)?;
    let operations = each(&x[0], WHAT, |o| {
        let (tag, rest) = tagged(o, WHAT)?;
        Ok(match (tag, rest.len()) {
            ("swap", 2) => RowOperation::Swap {
                target: size(&rest[0], WHAT)?,
                source: size(&rest[1], WHAT)?,
            },
            ("scale", 2) => RowOperation::Scale {
                target: size(&rest[0], WHAT)?,
                factor: rational(&rest[1], WHAT)?,
            },
            ("add", 3) => RowOperation::Add {
                target: size(&rest[0], WHAT)?,
                source: size(&rest[1], WHAT)?,
                factor: rational(&rest[2], WHAT)?,
            },
            _ => return fail(BAD, WHAT),
        })
    })?;
    let (tag, rest) = tagged(&x[3], WHAT)?;
    let outcome = match (tag, rest.len()) {
        ("consistent", 2) => Outcome::Consistent {
            particular: rationals(&rest[0], WHAT)?,
            nullspace: qmatrix(&rest[1], WHAT)?,
        },
        ("inconsistent", 1) => Outcome::Inconsistent {
            witness: rationals(&rest[0], WHAT)?,
        },
        _ => return fail(BAD, WHAT),
    };
    Ok(LinearSolution {
        operations,
        reduced: qmatrix(&x[1], WHAT)?,
        pivots: sizes(&x[2], WHAT)?,
        outcome,
    })
}
/// A rank-block solution.
pub fn compact(n: &N) -> Res<CompactSolution> {
    const WHAT: &str = "rank-block solution";
    let x = items(n, 5, WHAT)?;
    let (tag, rest) = tagged(&x[4], WHAT)?;
    let outcome = match (tag, rest.len()) {
        ("consistent", 1) => CompactOutcome::Consistent(rationals(&rest[0], WHAT)?),
        ("inconsistent", 1) => CompactOutcome::Inconsistent(rationals(&rest[0], WHAT)?),
        _ => return fail(BAD, WHAT),
    };
    Ok(CompactSolution {
        rows: sizes(&x[0], WHAT)?,
        pivots: sizes(&x[1], WHAT)?,
        inverse: qmatrix(&x[2], WHAT)?,
        nullspace: qmatrix(&x[3], WHAT)?,
        outcome,
    })
}
/// A descent to Q of a system over the field of height `h`.
pub fn descended(ctx: &mut Ctx, n: &N, h: usize) -> Res<Descended> {
    const WHAT: &str = "descent to Q";
    let x = items(n, 2, WHAT)?;
    let rows = each(&x[0], WHAT, |r| {
        let y = items(r, 4, WHAT)?;
        Ok(RowEvidence {
            denominator: zpoly(ctx, &y[0], h)?,
            quotients: each(&y[1], WHAT, |q| zpoly(ctx, q, h))?,
            cleared: each(&y[2], WHAT, |q| zpoly(ctx, q, h))?,
            support: each(&y[3], WHAT, |p| {
                let powers = naturals(p, WHAT)?;
                demand(powers.len() == h, BAD, WHAT)?;
                Ok(powers)
            })?,
        })
    })?;
    Ok(Descended {
        rows,
        system: system(&x[1])?,
    })
}
/// A square-free decomposition over Q.
pub fn square_free(ctx: &mut Ctx, n: &N) -> Res<SquareFree<Rational>> {
    const WHAT: &str = "square-free decomposition";
    let x = items(n, 2, WHAT)?;
    Ok(SquareFree {
        scalar: rational(&x[0], WHAT)?,
        factors: each(&x[1], WHAT, |f| {
            let y = items(f, 2, WHAT)?;
            Ok(SquareFreeFactor {
                factor: qpoly(ctx, &y[0])?,
                multiplicity: natural(&y[1], WHAT)?,
            })
        })?,
    })
}
/// Positive integer roots with their certificate.
pub fn integer_roots(ctx: &mut Ctx, n: &N) -> Res<IntegerRoots> {
    const WHAT: &str = "integer roots";
    let x = items(n, 3, WHAT)?;
    let lifting = optional(&x[2], |l| {
        let y = items(l, 4, WHAT)?;
        Ok(RootLifting {
            prime: natural(&y[0], WHAT)?,
            residues: naturals(&y[1], WHAT)?,
            modulus: integer(&y[2], WHAT)?,
            lifts: integers(&y[3], WHAT)?,
        })
    })?;
    Ok(IntegerRoots {
        decomposition: square_free(ctx, &x[0])?,
        roots: integers(&x[1], WHAT)?,
        lifting,
    })
}
fn matrix(n: &N) -> Res<Matrix> {
    each(n, "integer matrix", |r| integers(r, "integer matrix"))
}
fn step(n: &N) -> Res<Step> {
    const WHAT: &str = "lattice step";
    let x = items(n, 5, WHAT)?;
    Ok(Step {
        coefficient: size(&x[0], WHAT)?,
        low: natural(&x[1], WHAT)?,
        high: natural(&x[2], WHAT)?,
        transform: matrix(&x[3])?,
        kept: size(&x[4], WHAT)?,
    })
}
fn certificate(ctx: &mut Ctx, n: &N) -> Res<Certificate> {
    const WHAT: &str = "factorization certificate";
    let x = items(n, 6, WHAT)?;
    let prime = natural(&x[0], WHAT)?;
    let field = PrimeField::new(ctx, prime)?;
    let ring = PolyRing::new(field, "x")?;
    let modular = each(&x[1], WHAT, |p| {
        let cs = naturals(p, WHAT)?;
        ring.make(ctx, cs)
    })?;
    let lattice = optional(&x[5], |l| {
        Ok(Chain {
            steps: each(l, WHAT, step)?,
        })
    })?;
    Ok(Certificate {
        prime,
        modular,
        modulus: integer(&x[2], WHAT)?,
        lifted: each(&x[3], WHAT, |l| integers(l, WHAT))?,
        subsets: each(&x[4], WHAT, |s| sizes(s, WHAT))?,
        lattice,
    })
}
/// A rank witness.
pub fn rank_witness(n: &N) -> Res<crate::lecerf::RankWitness> {
    const WHAT: &str = "rank witness";
    let x = items(n, 3, WHAT)?;
    Ok(crate::lecerf::RankWitness {
        rows: sizes(&x[0], WHAT)?,
        columns: sizes(&x[1], WHAT)?,
        inverse: qmatrix(&x[2], WHAT)?,
    })
}
/// A certified univariate factorization over Z.
pub fn certified(ctx: &mut Ctx, n: &N) -> Res<Certified> {
    const WHAT: &str = "certified factorization";
    let x = items(n, 2, WHAT)?;
    let factors = each(&x[0], WHAT, |f| integers(f, WHAT))?;
    if let Node::List(ys) = &*x[1]
        && matches!(ys.first().map(|y| &**y), Some(Node::Text(_)))
    {
        return Ok(Certified {
            factors,
            certificate: None,
            shortcut: Some(shortcut(ctx, &x[1])?),
        });
    }
    Ok(Certified {
        factors,
        certificate: optional(&x[1], |c| certificate(ctx, c))?,
        shortcut: None,
    })
}
/// Pratt's certificate.
fn pratt(n: &N) -> Res<crate::irreducible::Pratt> {
    const WHAT: &str = "Pratt certificate";
    let x = items(n, 2, WHAT)?;
    Ok(crate::irreducible::Pratt {
        base: integer(&x[0], WHAT)?,
        factors: each(&x[1], WHAT, |f| {
            let y = items(f, 3, WHAT)?;
            Ok((integer(&y[0], WHAT)?, natural(&y[1], WHAT)?, optional(&y[2], pratt)?))
        })?,
    })
}
/// An irreducibility shortcut.
fn shortcut(ctx: &mut Ctx, n: &N) -> Res<crate::irreducible::Shortcut> {
    use crate::irreducible::{Pattern, Shortcut};
    const WHAT: &str = "irreducibility shortcut";
    let (tag, r) = tagged(n, WHAT)?;
    let patterns = |ctx: &mut Ctx, p: &N| -> Res<Vec<Pattern>> {
        each(p, WHAT, |q| {
            let y = items(q, 2, WHAT)?;
            let prime = natural(&y[0], WHAT)?;
            let ring = PolyRing::new(PrimeField::new(ctx, prime)?, "x")?;
            Ok(Pattern {
                prime,
                factors: each(&y[1], WHAT, |g| {
                    let cs = naturals(g, WHAT)?;
                    ring.make(ctx, cs)
                })?,
            })
        })
    };
    match (tag, r.len()) {
        ("patterns", 1) => Ok(Shortcut::Patterns(patterns(ctx, &r[0])?)),
        ("witness", 5) => Ok(Shortcut::Witness {
            patterns: patterns(ctx, &r[0])?,
            bound: rational(&r[1], WHAT)?,
            point: integer(&r[2], WHAT)?,
            prime: integer(&r[3], WHAT)?,
            pratt: optional(&r[4], pratt)?,
        }),
        _ => fail(BAD, WHAT),
    }
}
/// Irreducible factors (`arity` variables) with their evidence. The lifts are read where the producer keeps them
/// (9A G2a): bivariate and line lifts in two variables, multivariate lifts in `compressed` (x_0 and the inner
/// variables that occur, [`crate::mv_factor::compressed_arity`]). Line and multivariate evidence is read with its rank
/// witness (six and five items) or in the form written before 9A G2a (five and four items, no witness).
pub fn factored(ctx: &mut Ctx, n: &N, arity: usize, compressed: usize) -> Res<Factored> {
    const WHAT: &str = "irreducible factors";
    let x = items(n, 2, WHAT)?;
    let (tag, r) = tagged(&x[1], WHAT)?;
    let witness = |w: Option<&N>| w.map(rank_witness).transpose();
    let evidence = match (tag, r.len()) {
        ("linear", 0) => Evidence::Linear,
        ("univariate", 1) => Evidence::Univariate(certified(ctx, &r[0])?),
        ("bivariate", 4) => Evidence::Bivariate {
            point: integers(&r[0], WHAT)?,
            image: certified(ctx, &r[1])?,
            lifted: mvs(ctx, &r[2], 2)?,
            witness: rank_witness(&r[3])?,
        },
        ("line", 5 | 6) => Evidence::Line {
            slopes: integers(&r[0], WHAT)?,
            shifts: integers(&r[1], WHAT)?,
            direction: integers(&r[2], WHAT)?,
            image: certified(ctx, &r[3])?,
            lifted: mvs(ctx, &r[4], 2)?,
            witness: witness(r.get(5))?,
        },
        ("multivariate", 4 | 5) => Evidence::Multivariate {
            slopes: integers(&r[0], WHAT)?,
            shifts: integers(&r[1], WHAT)?,
            image: certified(ctx, &r[2])?,
            lifted: mvs(ctx, &r[3], compressed)?,
            witness: witness(r.get(4))?,
        },
        _ => return fail(BAD, WHAT),
    };
    Ok(Factored {
        factors: mvs(ctx, &x[0], arity)?,
        evidence,
    })
}
/// A factorization of a polynomial whose coefficients have height `h`.
pub fn tower_factorization(ctx: &mut Ctx, n: &N, h: usize) -> Res<TowerFactorization> {
    const WHAT: &str = "tower factorization";
    let x = items(n, 3, WHAT)?;
    Ok(TowerFactorization {
        unit: el(&x[0], h, WHAT)?,
        factors: each(&x[1], WHAT, |f| {
            let y = items(f, 2, WHAT)?;
            Ok((els(&y[0], h, WHAT)?, natural(&y[1], WHAT)?))
        })?,
        components: each(&x[2], WHAT, |c| {
            let y = items(c, 3, WHAT)?;
            let working = mv(ctx, &y[0], h + 1)?;
            let compressed = crate::mv_factor::compressed_arity(ctx, h + 1, &working)?;
            Ok(FactorComponent {
                working,
                multiplicity: natural(&y[1], WHAT)?,
                factored: factored(ctx, &y[2], h + 1, compressed)?,
            })
        })?,
    })
}
/// Factorizations of polynomials whose coefficients have height `h`.
pub fn tower_factorizations(ctx: &mut Ctx, n: &N, h: usize) -> Res<Vec<TowerFactorization>> {
    each(n, "tower factorizations", |f| tower_factorization(ctx, f, h))
}
/// An ordered factorization over Q with its evidence.
pub fn rational_factorization(ctx: &mut Ctx, n: &N) -> Res<RationalFactorEvidence> {
    const WHAT: &str = "factorization over Q";
    let x = items(n, 3, WHAT)?;
    Ok(RationalFactorEvidence {
        factorization: Factorization {
            unit: rational(&x[0], WHAT)?,
            factors: each(&x[1], WHAT, |f| {
                let y = items(f, 2, WHAT)?;
                Ok((qpoly(ctx, &y[0])?, natural(&y[1], WHAT)?))
            })?,
        },
        parts: each(&x[2], WHAT, |p| {
            let y = items(p, 3, WHAT)?;
            Ok(RationalPart {
                integral: integers(&y[0], WHAT)?,
                multiplicity: natural(&y[1], WHAT)?,
                certified: certified(ctx, &y[2])?,
            })
        })?,
    })
}
/// The relations over Q(x) with their evidence.
pub fn log_relations(ctx: &mut Ctx, n: &N) -> Res<LogRelations> {
    const WHAT: &str = "relations over Q(x)";
    let x = items(n, 8, WHAT)?;
    Ok(LogRelations {
        factorizations: each(&x[0], WHAT, |f| rational_factorization(ctx, f))?,
        factors: qpolys(ctx, &x[1])?,
        denominator: qpoly(ctx, &x[2])?,
        columns: qpolys(ctx, &x[3])?,
        linear: linear(&x[4])?,
        basis: each(&x[5], WHAT, |b| relation(ctx, b))?,
        projection: optional(&x[6], linear)?,
        independence: qmatrix(&x[7], WHAT)?,
    })
}
fn q_resonance(ctx: &mut Ctx, n: &N) -> Res<QResonance> {
    let x = items(n, 4, "resonance over Q")?;
    Ok(QResonance {
        leading_unit: qbez(ctx, &x[0])?,
        resultant: qpoly(ctx, &x[1])?,
        integers: integer_roots(ctx, &x[2])?,
        splits: qbezs(ctx, &x[3])?,
    })
}
/// The universal denominator over Q(x) with its evidence.
pub fn rde_denominator(ctx: &mut Ctx, n: &N) -> Res<RdeDenominator> {
    const WHAT: &str = "denominator over Q(x)";
    let x = items(n, 5, WHAT)?;
    let cofactors = items(&x[1], 2, WHAT)?;
    Ok(RdeDenominator {
        decomposition: square_free(ctx, &x[0])?,
        cofactors: (qpoly(ctx, &cofactors[0])?, qpoly(ctx, &cofactors[1])?),
        splits: each(&x[2], WHAT, |b| qbezs(ctx, b))?,
        resonance: each(&x[3], WHAT, |r| optional(r, |r| q_resonance(ctx, r)))?,
        denominator: qpoly(ctx, &x[4])?,
    })
}
/// A triple A·y′ + B·y = C over Q.
pub fn triple(ctx: &mut Ctx, n: &N) -> Res<Triple> {
    let x = items(n, 3, "triple over Q")?;
    Ok(Triple {
        a: qpoly(ctx, &x[0])?,
        b: qpoly(ctx, &x[1])?,
        c: qpoly(ctx, &x[2])?,
    })
}
/// A family over Q(x): a first member and the rest, each read by `pair`.
fn q_family<T>(n: &N, mut pair: impl FnMut(&N) -> Res<T>) -> Res<Option<(T, Vec<T>)>> {
    optional(n, |f| {
        let xs = seq(f, "family over Q(x)")?;
        let Some((first, rest)) = xs.split_first() else {
            return fail(BAD, "family over Q(x)");
        };
        let first = pair(first)?;
        let mut others = Vec::with_capacity(rest.len());
        for r in rest {
            others.push(pair(r)?);
        }
        Ok((first, others))
    })
}
/// The parametric RDE over Q(x) with its evidence.
pub fn parametric_rde(ctx: &mut Ctx, n: &N) -> Res<ParametricRde> {
    const WHAT: &str = "parametric RDE over Q(x)";
    let x = items(n, 7, WHAT)?;
    let family = q_family(&x[6], |p| {
        let y = items(p, 2, WHAT)?;
        Ok(ParametricPair {
            coefficients: qs(ctx, &y[0], WHAT)?,
            value: qx(ctx, &y[1])?,
        })
    })?;
    Ok(ParametricRde {
        clearing: qpoly(ctx, &x[0])?,
        denominator: qpoly(ctx, &x[1])?,
        bound_evidence: rde_denominator(ctx, &x[2])?,
        equation: triple(ctx, &x[3])?,
        bound: integer(&x[4], WHAT)?,
        linear: linear(&x[5])?,
        family,
    })
}
/// Limited integration over Q(x) with its evidence.
pub fn q_limited(ctx: &mut Ctx, n: &N) -> Res<QLimited> {
    const WHAT: &str = "limited integration over Q(x)";
    let x = items(n, 4, WHAT)?;
    let reductions = each(&x[0], WHAT, |r| {
        let y = items(r, 3, WHAT)?;
        Ok((qx(ctx, &y[0])?, qx(ctx, &y[1])?, qbez(ctx, &y[2])?))
    })?;
    let family = q_family(&x[3], |p| {
        let y = items(p, 2, WHAT)?;
        Ok(LimitedPair {
            coefficients: qs(ctx, &y[0], WHAT)?,
            primitive: qx(ctx, &y[1])?,
        })
    })?;
    Ok(QLimited {
        reductions,
        denominator: qpoly(ctx, &x[1])?,
        linear: linear(&x[2])?,
        family,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// The bottom layer.

/// A polynomial's valuation at a prime over the level `h` (coefficients of height h − 1).
pub fn valuation(ctx: &mut Ctx, n: &N, h: usize) -> Res<Valuation> {
    let x = items(n, 3, "valuation")?;
    Ok(Valuation {
        order: optional(&x[0], |o| natural(o, "valuation order"))?,
        unit: poly(ctx, &x[1], h - 1, "valuation unit")?,
        divisions: divs(ctx, &x[2], h - 1)?,
    })
}
/// A fraction's valuation at a prime over the level `h`.
pub fn fraction_valuation(ctx: &mut Ctx, n: &N, h: usize) -> Res<FractionValuation> {
    let x = items(n, 3, "fraction valuation")?;
    Ok(FractionValuation {
        order: optional(&x[0], |o| whole(o, "fraction valuation order"))?,
        numerator: valuation(ctx, &x[1], h)?,
        denominator: valuation(ctx, &x[2], h)?,
    })
}
/// Fractions' valuations at a prime over the level `h`.
pub fn fraction_valuations(ctx: &mut Ctx, n: &N, h: usize) -> Res<Vec<FractionValuation>> {
    each(n, "fraction valuations", |v| fraction_valuation(ctx, v, h))
}
/// A normal pole's resonance at the level `h`.
pub fn pole(ctx: &mut Ctx, n: &N, h: usize) -> Res<PoleResonance> {
    const WHAT: &str = "pole resonance";
    let x = items(n, 10, WHAT)?;
    let roots = match &*x[7] {
        Node::Text(t) if t == "all" => None,
        _ => Some(integers(&x[7], WHAT)?),
    };
    let own = owned(&x[9], 1, WHAT)?;
    let y = items(&own[0], 4, WHAT)?;
    let signed = optional(&y[3], |s| {
        let z = items(s, 3, WHAT)?;
        Ok(SignedRoots {
            positive: integer_roots(ctx, &z[0])?,
            negative: integer_roots(ctx, &z[1])?,
            zero: flag(&z[2], WHAT)?,
        })
    })?;
    Ok(PoleResonance {
        valuation: fraction_valuation(ctx, &x[0], h)?,
        derivative: der(&x[1], h)?,
        normal: bez(ctx, &x[2], h - 1)?,
        inverse: bez(ctx, &x[3], h - 1)?,
        residue: div(ctx, &x[4], h - 1)?,
        derivative_remainder: div(ctx, &x[5], h - 1)?,
        indicial: els(&x[6], h, WHAT)?,
        roots: TowerRoots {
            comparison: descended(ctx, &y[0], h)?,
            gcds: qbezs(ctx, &y[1])?,
            polynomial: qpoly(ctx, &y[2])?,
            roots,
            signed,
        },
        positive: optional(&x[8], |p| integer(p, WHAT))?,
    })
}
/// A constant's extraction from an element of height `h`: division i over the level h − i.
pub fn constant(ctx: &mut Ctx, n: &N, h: usize) -> Res<ConstantExtraction> {
    let x = items(n, 2, "constant extraction")?;
    let ds = seq(&x[0], "constant extraction")?;
    demand(ds.len() == h, BAD, "constant extraction coverage")?;
    let mut divisions = Vec::with_capacity(h);
    for (i, d) in ds.iter().enumerate() {
        divisions.push(div(ctx, d, h - 1 - i)?);
    }
    Ok(ConstantExtraction {
        divisions,
        constant: rational(&x[1], "extracted constant")?,
    })
}

/// Text read back (for the restriction paths).
pub fn owned_text(n: &N, what: &str) -> Res<String> {
    Ok(String::from(text(n, what)?))
}
