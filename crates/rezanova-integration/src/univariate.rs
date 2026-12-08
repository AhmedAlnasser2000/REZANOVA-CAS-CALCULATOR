//! L3: certified factorization over Q of a primitive, square-free integer polynomial (PORT3 G1b): the univariate
//! images whose irreducible factors Lecerf's recombination lifts. As FLINT does (Hart, van Hoeij and Novocin, ISSAC
//! 2011): Zassenhaus's search up to 10 modular factors, with every excluded subset as evidence, and van Hoeij's
//! knapsack recombination above ([`crate::lattice`]), with the reduced lattice as evidence.
//!
//! The certificate holds the prime, the monic irreducible factors modulo it, their Hensel lifts modulo p^a past
//! twice the square of the factor bound B = 2^n·‖f‖₁, and each true factor's set of modular factors. The verifier
//! checks it without searching: Rabin's test for each modular factor, the lifts' product, the factors' product, and
//! for each true factor that no proper subset of its modular factors recovers a divisor. A nontrivial divisor u of a
//! factor h would be recovered from its own subset, since lc(h)/lc(u)·u has coefficients below B² (Mignotte), so
//! the excluded subsets prove h irreducible.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::factor::{
    divide_integral, hensel, mul_mod, next_subset, primitive, product_mod, residue, select_prime, to_finite,
};
use crate::field::Ring;
use crate::finite::{PrimeField, is_small_prime, power_mod};
use crate::integer::{iadd, iexact, imul, ipow, iquot, isub};
use crate::lattice::{Matrix, Reduction, gram_schmidt, lll, round_div, verify_same_lattice};
use crate::lecerf::reduced_echelon;
use crate::poly::{Poly, PolyRing, gcd, monic};
use crate::rational::Rational;

/// The largest number of modular factors Zassenhaus's search is used for.
pub const ZASSENHAUS_LIMIT: usize = 10;

/// The lattice part of a certificate: the rounding digits b_k of the logarithmic-derivative columns, the reduced
/// knapsack basis with its transformations, and the number of leading rows the Gram–Schmidt cut keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lattice {
    /// b_k for each coefficient k of Φ.
    pub digits: Vec<u64>,
    /// The reduction of the knapsack lattice.
    pub reduction: Reduction,
    /// The rows before the cut.
    pub kept: usize,
}

/// The certificate of a univariate factorization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
    /// The prime p.
    pub prime: u64,
    /// The monic irreducible factors of f modulo p.
    pub modular: Vec<Poly<u64>>,
    /// p^a, past 2B².
    pub modulus: BigInt,
    /// The monic Hensel lifts of the modular factors modulo p^a (canonical residues).
    pub lifted: Vec<Vec<BigInt>>,
    /// For each true factor, the indices of its modular factors.
    pub subsets: Vec<Vec<usize>>,
    /// The knapsack lattice's evidence; `None` for Zassenhaus's search, whose evidence is every excluded subset.
    pub lattice: Option<Lattice>,
}

/// `f = Π factors`, each factor primitive with a positive leading coefficient and irreducible over Q.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certified {
    /// The irreducible factors, in the order found.
    pub factors: Vec<Vec<BigInt>>,
    /// The evidence; `None` for a linear input.
    pub certificate: Option<Certificate>,
}

/// The factor bound's recovery threshold 2B², B = 2^n·‖f‖₁ (as `factorRecoveryThreshold`).
fn threshold(ctx: &mut Ctx, f: &[BigInt]) -> Res<BigInt> {
    let mut norm = BigInt::ZERO;
    for c in f {
        norm = iadd(ctx, &norm, &c.abs())?;
    }
    let scale = ipow(ctx, &BigInt::from(2), (f.len() - 1) as u64)?;
    let bound = imul(ctx, &scale, &norm)?;
    let square = imul(ctx, &bound, &bound)?;
    imul(ctx, &BigInt::from(2), &square)
}

/// The primitive part of lc·Π_{subset} lifted, with symmetric residues modulo m.
fn candidate(ctx: &mut Ctx, lifted: &[Vec<BigInt>], subset: &[usize], lc: &BigInt, m: &BigInt) -> Res<Vec<BigInt>> {
    let chosen: Vec<&Vec<BigInt>> = subset.iter().map(|&i| &lifted[i]).collect();
    let product = product_mod(ctx, &chosen, m)?;
    let half = m.shr_floor(1);
    let mut out = Vec::with_capacity(product.len());
    for c in &product {
        let t = imul(ctx, c, lc)?;
        let t = residue(ctx, &t, m)?;
        out.push(if t > half { isub(ctx, &t, m)? } else { t });
    }
    primitive(ctx, out)
}

/// Factors a primitive, square-free integer polynomial (positive leading coefficient, degree at least one) with its
/// certificate. Up to 10 modular factors only: above that the lattice recombination is needed.
pub fn factor_certified(ctx: &mut Ctx, f: &[BigInt]) -> Res<Certified> {
    ctx.producer("factor_certified")?;
    demand(f.len() >= 2, Code::InvalidInput, "factorization of a constant")?;
    if f.len() == 2 {
        return Ok(Certified {
            factors: vec![f.to_vec()],
            certificate: None,
        });
    }
    let r = select_prime(ctx, f)?;
    let image = to_finite(ctx, &r, f)?;
    let image = monic(ctx, &r, &image)?;
    let mut modular = crate::finite::berlekamp(ctx, &r, &image)?;
    ctx.tick((modular.len() * f.len()) as u64)?;
    modular.sort_by(|a, b| {
        let (a, b) = (a.coefficients(), b.coefficients());
        a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
    });
    if modular.len() > ZASSENHAUS_LIMIT {
        return knapsack(ctx, f, &r, modular);
    }
    let limit = threshold(ctx, f)?;
    let (modulus, lifted) = hensel(ctx, &r, f, &modular, &limit)?;
    let (mut rest, mut remaining) = (f.to_vec(), (0..lifted.len()).collect::<Vec<usize>>());
    let (mut factors, mut subsets, mut size) = (Vec::new(), Vec::new(), 1usize);
    while 2 * size <= remaining.len() {
        let mut found = None;
        let mut positions: Vec<usize> = (0..size).collect();
        loop {
            ctx.tick(1)?;
            let subset: Vec<usize> = positions.iter().map(|&k| remaining[k]).collect();
            let lc = rest.last().cloned().unwrap_or(BigInt::ONE);
            let c = candidate(ctx, &lifted, &subset, &lc, &modulus)?;
            if let Some(quotient) = divide_integral(ctx, &rest, &c)? {
                found = Some((positions.clone(), subset, c, quotient));
                break;
            }
            if !next_subset(&mut positions, remaining.len()) {
                break;
            }
        }
        match found {
            Some((positions, subset, c, quotient)) => {
                factors.push(c);
                subsets.push(subset);
                rest = quotient;
                for &k in positions.iter().rev() {
                    remaining.remove(k);
                }
            }
            None => size += 1,
        }
    }
    factors.push(primitive(ctx, rest)?);
    subsets.push(remaining);
    let certificate = Certificate {
        prime: r.base.prime(),
        modular,
        modulus,
        lifted,
        subsets,
        lattice: None,
    };
    Ok(Certified {
        factors,
        certificate: Some(certificate),
    })
}

/// Rabin's test: a monic `g` of degree n is irreducible over F_p iff x^(p^n) ≡ x (mod g) and
/// gcd(x^(p^(n/q)) − x, g) = 1 for every prime q dividing n.
pub fn irreducible_mod_p(ctx: &mut Ctx, r: &PolyRing<PrimeField>, g: &Poly<u64>) -> Res<bool> {
    let n = g.degree();
    if n <= 0 || r.leading(g)? != 1 {
        return Ok(false);
    }
    let n = n as usize;
    let x = r.x(ctx)?;
    let x = crate::poly::divide(ctx, r, &x, g)?.remainder;
    let mut powers = vec![x.clone()];
    for _ in 0..n {
        let next = power_mod(ctx, r, powers.last().unwrap_or(&x), r.base.prime(), g)?;
        powers.push(next);
    }
    if powers[n] != x {
        return Ok(false);
    }
    let mut m = n;
    let mut q = 2;
    while m > 1 {
        ctx.tick(1)?;
        if m.is_multiple_of(q) {
            let difference = r.sub(ctx, &powers[n / q], &x)?;
            if gcd(ctx, r, &difference, g)?.degree() != 0 {
                return Ok(false);
            }
            while m.is_multiple_of(q) {
                m /= q;
            }
        }
        q += 1;
    }
    Ok(true)
}

/// Checks a certified factorization of `f` without searching.
pub fn verify_certified(ctx: &mut Ctx, f: &[BigInt], result: &Certified) -> Res<()> {
    let fail = |reason: &str| crate::execution::fail::<()>(Code::VerificationFailed, reason);
    demand(f.len() >= 2, Code::VerificationFailed, "certified factorization input")?;
    let Some(z) = &result.certificate else {
        demand(
            f.len() == 2 && result.factors == [f.to_vec()],
            Code::VerificationFailed,
            "linear factor",
        )?;
        return Ok(());
    };
    demand(
        is_small_prime(ctx, z.prime)?,
        Code::VerificationFailed,
        "certificate prime",
    )?;
    let r = PolyRing::new(PrimeField::new(ctx, z.prime)?, "z")?;
    let image = to_finite(ctx, &r, f)?;
    demand(
        image.coefficients().len() == f.len(),
        Code::VerificationFailed,
        "degree kept modulo p",
    )?;
    let image = monic(ctx, &r, &image)?;
    let mut product = r.one();
    for g in &z.modular {
        demand(
            irreducible_mod_p(ctx, &r, g)?,
            Code::VerificationFailed,
            "modular factor irreducible",
        )?;
        product = r.mul(ctx, &product, g)?;
    }
    demand(product == image, Code::VerificationFailed, "modular factors' product")?;
    let derivative = r.derivative(ctx, &image)?;
    demand(
        gcd(ctx, &r, &image, &derivative)?.degree() == 0,
        Code::VerificationFailed,
        "square-free modulo p",
    )?;
    // The lifts: canonical, monic, congruent to the modular factors, with the right product, past 2B².
    let p = BigInt::from(z.prime);
    let mut power = p.clone();
    while power < z.modulus {
        power = imul(ctx, &power, &p)?;
    }
    demand(
        power == z.modulus && z.modulus > threshold(ctx, f)?,
        Code::VerificationFailed,
        "lifting modulus",
    )?;
    demand(
        z.lifted.len() == z.modular.len(),
        Code::VerificationFailed,
        "lift coverage",
    )?;
    for (g, lift) in z.modular.iter().zip(&z.lifted) {
        demand(
            lift.len() == g.coefficients().len(),
            Code::VerificationFailed,
            "lift degree",
        )?;
        demand(
            lift.last() == Some(&BigInt::ONE),
            Code::VerificationFailed,
            "lift monic",
        )?;
        for c in lift {
            demand(
                !c.is_negative() && *c < z.modulus,
                Code::VerificationFailed,
                "canonical lift",
            )?;
        }
        demand(
            to_finite(ctx, &r, lift)? == *g,
            Code::VerificationFailed,
            "lift congruence",
        )?;
    }
    let all: Vec<&Vec<BigInt>> = z.lifted.iter().collect();
    let lifted_product = product_mod(ctx, &all, &z.modulus)?;
    let lc = f.last().cloned().unwrap_or(BigInt::ONE);
    let mut scaled = Vec::with_capacity(lifted_product.len());
    for c in &lifted_product {
        let t = imul(ctx, c, &lc)?;
        scaled.push(residue(ctx, &t, &z.modulus)?);
    }
    let mut target = Vec::with_capacity(f.len());
    for c in f {
        target.push(residue(ctx, c, &z.modulus)?);
    }
    demand(scaled == target, Code::VerificationFailed, "lifted product")?;
    // The factors: a partition of the modular factors, each recovered from its subset, multiplying to f.
    demand(
        z.subsets.len() == result.factors.len(),
        Code::VerificationFailed,
        "factor coverage",
    )?;
    let mut seen = vec![false; z.modular.len()];
    for subset in &z.subsets {
        demand(!subset.is_empty(), Code::VerificationFailed, "empty factor subset")?;
        for &i in subset {
            demand(
                i < seen.len() && !seen[i],
                Code::VerificationFailed,
                "factor subsets partition",
            )?;
            seen[i] = true;
        }
    }
    demand(
        seen.iter().all(|&b| b),
        Code::VerificationFailed,
        "factor subsets partition",
    )?;
    let mut rest = f.to_vec();
    for (factor, subset) in result.factors.iter().zip(&z.subsets) {
        let lc = factor.last().cloned().unwrap_or(BigInt::ONE);
        demand(
            candidate(ctx, &z.lifted, subset, &lc, &z.modulus)? == *factor,
            Code::VerificationFailed,
            "factor recovery",
        )?;
        match divide_integral(ctx, &rest, factor)? {
            Some(q) => rest = q,
            None => return fail("factor divides"),
        }
        if z.lattice.is_some() {
            continue;
        }
        // Irreducibility: no proper nonempty subset recovers a divisor of the factor.
        for size in 1..subset.len() {
            let mut positions: Vec<usize> = (0..size).collect();
            loop {
                ctx.tick(1)?;
                let part: Vec<usize> = positions.iter().map(|&k| subset[k]).collect();
                let c = candidate(ctx, &z.lifted, &part, &lc, &z.modulus)?;
                if c.len() >= 2 && divide_integral(ctx, factor, &c)?.is_some() {
                    return fail("excluded subset divides");
                }
                if !next_subset(&mut positions, subset.len()) {
                    break;
                }
            }
        }
    }
    demand(rest == [BigInt::ONE], Code::VerificationFailed, "factors' product")?;
    match &z.lattice {
        None => Ok(()),
        Some(lattice) => verify_lattice(ctx, f, z, lattice, result.factors.len()),
    }
}

/// N·C(N − 1, k)·(⌊‖f‖₂⌋ + 1) for k < N: bounds on the coefficients of Φ(g) = f·g′/g for every factor g of f (BHKS
/// Lemma 5.1, with the Mahler measure at most ‖f‖₂).
fn cld_bounds(ctx: &mut Ctx, f: &[BigInt]) -> Res<Vec<BigInt>> {
    let n = f.len() - 1;
    let mut square = BigInt::ZERO;
    for c in f {
        let t = imul(ctx, c, c)?;
        square = iadd(ctx, &square, &t)?;
    }
    ctx.charge(rezanova_bigint::cost::nth_root(&square, 2))?;
    let root = square.isqrt().unwrap_or(BigInt::ZERO);
    let norm = iadd(ctx, &root, &BigInt::ONE)?;
    let scale = imul(ctx, &norm, &BigInt::from(n as u64))?;
    let (mut binomial, mut out) = (BigInt::ONE, Vec::with_capacity(n));
    for k in 0..n {
        out.push(imul(ctx, &binomial, &scale)?);
        let next = imul(ctx, &binomial, &BigInt::from((n - 1 - k) as u64))?;
        binomial = iquot(ctx, &next, &BigInt::from((k + 1) as u64))?;
    }
    Ok(out)
}

/// The smallest b with p^b > bound, for each bound.
fn digits_for(ctx: &mut Ctx, p: u64, bounds: &[BigInt]) -> Res<Vec<u64>> {
    let p = BigInt::from(p);
    let mut out = Vec::with_capacity(bounds.len());
    for bound in bounds {
        let (mut b, mut power) = (0u64, BigInt::ONE);
        while power <= *bound {
            power = imul(ctx, &power, &p)?;
            b += 1;
        }
        out.push(b);
    }
    Ok(out)
}

/// The knapsack lattice of rank r + N: for each lifted factor j, (e_j, ⌊Φ(f_j)_k / p^{b_k}⌉ for k < N) with
/// Φ(f_j) = lc·f_j′·Π_{i≠j} f_i in symmetric residues modulo p^a; then (0, p^{a − b_k}·e_k) for each k.
fn knapsack_rows(ctx: &mut Ctx, f: &[BigInt], z: &Certificate, digits: &[u64]) -> Res<Matrix> {
    let (r, n) = (z.lifted.len(), f.len() - 1);
    let p = BigInt::from(z.prime);
    let lc = f.last().cloned().unwrap_or(BigInt::ONE);
    let half = z.modulus.shr_floor(1);
    let powers = digits.iter().map(|&b| ipow(ctx, &p, b)).collect::<Res<Vec<_>>>()?;
    ctx.allocate(((r + n) * (r + n)) as u64)?;
    let mut rows = Vec::with_capacity(r + n);
    for j in 0..r {
        let mut derivative = Vec::with_capacity(z.lifted[j].len());
        for (k, c) in z.lifted[j].iter().enumerate().skip(1) {
            derivative.push(imul(ctx, c, &BigInt::from(k as u64))?);
        }
        let mut product = mul_mod(ctx, core::slice::from_ref(&lc), &derivative, &z.modulus)?;
        for (i, g) in z.lifted.iter().enumerate() {
            if i != j {
                product = mul_mod(ctx, &product, g, &z.modulus)?;
            }
        }
        let mut row = vec![BigInt::ZERO; r + n];
        row[j] = BigInt::ONE;
        for k in 0..n {
            let c = product.get(k).cloned().unwrap_or(BigInt::ZERO);
            let c = if c > half { isub(ctx, &c, &z.modulus)? } else { c };
            row[r + k] = round_div(ctx, &c, &powers[k])?;
        }
        rows.push(row);
    }
    for (k, power) in powers.iter().enumerate() {
        let mut row = vec![BigInt::ZERO; r + n];
        row[r + k] = iexact(ctx, &z.modulus, power)?;
        rows.push(row);
    }
    Ok(rows)
}

/// 4B′² = 4r + N(r + 2)².
fn cut(r: usize, n: usize) -> BigInt {
    BigInt::from((4 * r + n * (r + 2) * (r + 2)) as u64)
}

/// The number of leading rows to keep: every later row has ‖b*_i‖² > B′², i.e. 4·d_{i+1} > 4B′²·d_i.
fn kept_rows(ctx: &mut Ctx, d: &[BigInt], cut: &BigInt) -> Res<usize> {
    let mut kept = d.len() - 1;
    while kept > 0 {
        let left = imul(ctx, &d[kept], &BigInt::from(4))?;
        let right = imul(ctx, cut, &d[kept - 1])?;
        if left > right {
            kept -= 1;
        } else {
            break;
        }
    }
    Ok(kept)
}

/// The first r coordinates of the kept rows, reduced to echelon form over Q.
fn projections(ctx: &mut Ctx, reduced: &[Vec<BigInt>], kept: usize, r: usize) -> Res<Vec<Vec<Rational>>> {
    let rows = reduced[..kept]
        .iter()
        .map(|row| row[..r].iter().map(|c| Rational::integer(c.clone())).collect())
        .collect();
    reduced_echelon(ctx, rows)
}

/// The index sets of a reduced echelon basis whose entries are 0 or 1 and whose supports partition 0..r.
fn partition(basis: &[Vec<Rational>], r: usize) -> Option<Vec<Vec<usize>>> {
    let mut seen = vec![false; r];
    let mut out = Vec::with_capacity(basis.len());
    for row in basis {
        let mut subset = Vec::new();
        for (j, v) in row.iter().enumerate() {
            if v.is_zero() {
                continue;
            }
            if *v != Rational::one() || seen[j] {
                return None;
            }
            seen[j] = true;
            subset.push(j);
        }
        out.push(subset);
    }
    seen.iter().all(|&b| b).then_some(out)
}

/// The factors recovered from a partition (each from its own leading coefficient, the verifier's convention), when
/// they divide f and multiply to it.
fn recovered(ctx: &mut Ctx, f: &[BigInt], z: &Certificate, subsets: &[Vec<usize>]) -> Res<Option<Vec<Vec<BigInt>>>> {
    let (mut rest, mut factors) = (f.to_vec(), Vec::with_capacity(subsets.len()));
    for subset in subsets {
        let lc = rest.last().cloned().unwrap_or(BigInt::ONE);
        let c = candidate(ctx, &z.lifted, subset, &lc, &z.modulus)?;
        let Some(q) = divide_integral(ctx, &rest, &c)? else {
            return Ok(None);
        };
        let own = c.last().cloned().unwrap_or(BigInt::ONE);
        if candidate(ctx, &z.lifted, subset, &own, &z.modulus)? != c {
            return Ok(None);
        }
        rest = q;
        factors.push(c);
    }
    Ok((rest == [BigInt::ONE]).then_some(factors))
}

/// van Hoeij's recombination (BHKS Alg. 5.1, one lattice per precision): lift, reduce the knapsack lattice, cut by
/// Gram–Schmidt norms, and accept when the kept projections reduce to a 0-1 partition whose products divide f;
/// otherwise double the precision beyond the rounding digits.
fn knapsack(ctx: &mut Ctx, f: &[BigInt], r: &PolyRing<PrimeField>, modular: Vec<Poly<u64>>) -> Res<Certified> {
    let p = BigInt::from(r.base.prime());
    let bounds = cld_bounds(ctx, f)?;
    let digits = digits_for(ctx, r.base.prime(), &bounds)?;
    let top = digits.iter().copied().max().unwrap_or(0);
    let limit = threshold(ctx, f)?;
    let (mut target, mut a) = (p.clone(), 1u64);
    while target <= limit || a <= top {
        target = imul(ctx, &target, &p)?;
        a += 1;
    }
    let cut = cut(modular.len(), f.len() - 1);
    loop {
        ctx.tick(1)?;
        let below = isub(ctx, &target, &BigInt::ONE)?;
        let (modulus, lifted) = hensel(ctx, r, f, &modular, &below)?;
        let mut z = Certificate {
            prime: r.base.prime(),
            modular: modular.clone(),
            modulus,
            lifted,
            subsets: Vec::new(),
            lattice: None,
        };
        let rows = knapsack_rows(ctx, f, &z, &digits)?;
        let reduction = lll(ctx, &rows)?;
        let (d, _) = gram_schmidt(ctx, &reduction.reduced)?;
        let kept = kept_rows(ctx, &d, &cut)?;
        let basis = projections(ctx, &reduction.reduced, kept, modular.len())?;
        if let Some(subsets) = partition(&basis, modular.len())
            && let Some(factors) = recovered(ctx, f, &z, &subsets)?
        {
            z.subsets = subsets;
            z.lattice = Some(Lattice {
                digits,
                reduction,
                kept,
            });
            return Ok(Certified {
                factors,
                certificate: Some(z),
            });
        }
        // More precision beyond the rounding digits: a − top doubles.
        let extra = a - top;
        for _ in 0..extra {
            target = imul(ctx, &target, &p)?;
        }
        a += extra;
    }
}

/// The lattice evidence: the knapsack lattice rebuilt from the checked lifts, the same lattice as the stored reduced
/// basis (U, V), every row after the kept ones above the cut, so every true factor's vector lies in the kept rows'
/// span (BHKS Lemma 5.3), and their projections of rank equal to the number of factors: the factors multiply to f,
/// so f has at least that many irreducible factors, and at most the rank.
fn verify_lattice(ctx: &mut Ctx, f: &[BigInt], z: &Certificate, lattice: &Lattice, count: usize) -> Res<()> {
    let bounds = cld_bounds(ctx, f)?;
    demand(
        lattice.digits == digits_for(ctx, z.prime, &bounds)?,
        Code::VerificationFailed,
        "rounding digits",
    )?;
    let top = lattice.digits.iter().copied().max().unwrap_or(0);
    let bound = ipow(ctx, &BigInt::from(z.prime), top)?;
    demand(
        z.modulus > bound,
        Code::VerificationFailed,
        "precision beyond the rounding digits",
    )?;
    let rows = knapsack_rows(ctx, f, z, &lattice.digits)?;
    verify_same_lattice(ctx, &rows, &lattice.reduction)?;
    let (d, _) = gram_schmidt(ctx, &lattice.reduction.reduced)?;
    let cut = cut(z.lifted.len(), f.len() - 1);
    demand(lattice.kept <= rows.len(), Code::VerificationFailed, "kept rows")?;
    for i in lattice.kept..rows.len() {
        let left = imul(ctx, &d[i + 1], &BigInt::from(4))?;
        let right = imul(ctx, &cut, &d[i])?;
        demand(left > right, Code::VerificationFailed, "Gram-Schmidt cut")?;
    }
    let basis = projections(ctx, &lattice.reduction.reduced, lattice.kept, z.lifted.len())?;
    demand(basis.len() == count, Code::VerificationFailed, "kept projections' rank")
}

#[cfg(test)]
mod tests;
