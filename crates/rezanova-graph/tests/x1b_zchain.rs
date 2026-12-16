// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1b (X1 specification §2): the resultant and the signed subresultant chain over Z against the referee (J·Hbez with one
//! Bareiss pass), the referee against BPR's Sylvester definitions, and the check prime's fault path. The large sets run
//! optimized in `npm run test:rust-core`.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::exact::chain;
use rezanova_graph::exact::fault::Fault;
use rezanova_graph::exact::field::{Fp31, PrimeField};
use rezanova_graph::exact::primes::fourier_primes;
use rezanova_graph::exact::route::HALF_GCD_RESULTANT_FROM;
use rezanova_graph::exact::zchain::{
    resultant, resultant_assuming_bits, signed_principal_coefficients, signed_subresultant,
};
use rezanova_graph::exact::zpoly::{self, ZPoly};
use support::bezout::{resultant_by_definition, signed_chain, signed_subresultant_by_definition};
use support::{Rng, SMALL};

fn big(rng: &mut Rng, lo: u64, hi: u64) -> BigInt {
    let k = lo + rng.below(hi - lo + 1);
    rng.big(k)
}

fn zpoly(rng: &mut Rng, d: usize, bits: u64) -> ZPoly {
    let mut a: ZPoly = (0..=d).map(|_| big(rng, 0, bits)).collect();
    while a[d].is_zero() {
        a[d] = big(rng, 1, bits.max(1));
    }
    a
}

/// `P = S·Q + R` with `deg R` well below `deg Q`: a gap at the first step (defective chain), over Z.
fn gapped(rng: &mut Rng, p: usize, q: usize, bits: u64) -> (ZPoly, ZPoly) {
    let qq = zpoly(rng, q, bits);
    let s = zpoly(rng, p - q, bits);
    let dr = rng.below(q.saturating_sub(2) as u64 + 1) as usize;
    let r = zpoly(rng, dr, bits);
    (zpoly::add(&zpoly::mul(&s, &qq), &r), qq)
}

#[test]
fn the_referee_is_the_definition() {
    let mut rng = Rng::new(0x581c_0001);
    for _ in 0..60 {
        let p = 2 + rng.below(7) as usize;
        let q = 1 + rng.below(p as u64 - 1) as usize;
        let bits = [3u64, 40, 200][rng.below(3) as usize];
        let (a, b) = if rng.flip() {
            (zpoly(&mut rng, p, bits), zpoly(&mut rng, q, bits))
        } else {
            gapped(&mut rng, p, q, bits)
        };
        let chain = signed_chain(&a, &b);
        for (j, s) in chain.iter().enumerate() {
            assert_eq!(
                s,
                &signed_subresultant_by_definition(&a, &b, j),
                "sResP_{j} of {a:?}, {b:?}"
            );
        }
        // sResP_0 = ε_p·Res with ε_i = (−1)^{i(i−1)/2} (BPR; the X1a chain module's convention)
        let res = resultant_by_definition(&a, &b);
        assert_eq!(
            chain[0].first().cloned().unwrap_or(BigInt::ZERO),
            eps(p, res),
            "sResP_0 = ε_p·Res"
        );
    }
}

/// `ε_i·v` with `ε_i = (−1)^{i(i−1)/2}`.
fn eps(i: usize, v: BigInt) -> BigInt {
    if (i * i.saturating_sub(1) / 2) % 2 == 1 { -v } else { v }
}

fn chains(count: usize, max_deg: u64, max_bits: u64, seed: u64) {
    let mut rng = Rng::new(seed);
    for _ in 0..count {
        let p = 2 + rng.below(max_deg - 1) as usize;
        let q = 1 + rng.below(p as u64 - 1) as usize;
        let bits = 1 + rng.below(max_bits);
        let (a, b) = match rng.below(3) {
            0 => (zpoly(&mut rng, p, bits), zpoly(&mut rng, q, bits)),
            1 => gapped(&mut rng, p, q, bits),
            _ => {
                // a common factor: Res = 0 and the low principal coefficients vanish
                let dg = 1 + rng.below(q as u64) as usize;
                let g = zpoly(&mut rng, dg, bits);
                let (da, db) = (p.saturating_sub(dg), q.saturating_sub(dg));
                let a = zpoly::mul(&zpoly(&mut rng, da, bits), &g);
                let b = zpoly::mul(&zpoly(&mut rng, db, bits), &g);
                if b.len() >= a.len() || b.len() < 2 {
                    continue;
                }
                (a, b)
            }
        };
        let referee = signed_chain(&a, &b);
        let q = b.len() - 1;
        let principal = signed_principal_coefficients(&a, &b).expect("no fault");
        for (j, s) in referee.iter().enumerate() {
            assert_eq!(principal[j], s.get(j).cloned().unwrap_or(BigInt::ZERO), "sRes_{j}");
        }
        let j = rng.below(q as u64 + 1) as usize;
        assert_eq!(
            signed_subresultant(&a, &b, j).expect("no fault"),
            referee[j],
            "sResP_{j}"
        );
        let sres0 = referee[0].first().cloned().unwrap_or(BigInt::ZERO);
        assert_eq!(
            eps(a.len() - 1, resultant(&a, &b).expect("no fault")),
            sres0,
            "ε_p·Res = sResP_0"
        );
    }
}

#[test]
fn chains_against_the_referee() {
    chains(SMALL / 15, 12, 120, 0x581c_0002);
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn chains_against_the_referee_large() {
    chains(150, 32, 1_500, 0x581c_0003);
}

#[test]
fn resultants_of_any_degrees() {
    let mut rng = Rng::new(0x581c_0004);
    for _ in 0..SMALL / 10 {
        let (da, db) = (rng.below(7) as usize, rng.below(7) as usize);
        let a = if rng.below(10) == 0 {
            Vec::new()
        } else {
            zpoly(&mut rng, da, 60)
        };
        let b = if rng.below(10) == 0 {
            Vec::new()
        } else {
            zpoly(&mut rng, db, 60)
        };
        assert_eq!(
            resultant(&a, &b).expect("no fault"),
            resultant_by_definition(&a, &b),
            "Res({a:?}, {b:?})"
        );
    }
    // Leading coefficients divisible by the first primes of the list: those primes are skipped.
    let f = fourier_primes(31, 3, 6);
    let lc = f.iter().fold(BigInt::ONE, |s, &p| s * BigInt::from(p));
    for _ in 0..20 {
        let mut a = zpoly(&mut rng, 5, 30);
        let mut b = zpoly(&mut rng, 3, 30);
        a[5] = &lc * &big(&mut rng, 1, 4).abs().max(BigInt::ONE);
        b[3] = lc.clone();
        assert_eq!(resultant(&a, &b).expect("no fault"), resultant_by_definition(&a, &b));
        let referee = signed_chain(&a, &b);
        let principal = signed_principal_coefficients(&a, &b).expect("no fault");
        for (j, s) in referee.iter().enumerate() {
            assert_eq!(principal[j], s.get(j).cloned().unwrap_or(BigInt::ZERO));
        }
    }
}

/// `Res(A, B)` above the half-gcd's crossover against its residues at primes outside the computation's list, taken there
/// by X1a's classical chain (the referee is too slow at these degrees).
#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn resultants_above_the_crossover_large() {
    let mut rng = Rng::new(0x581c_0006);
    let n = HALF_GCD_RESULTANT_FROM + 20;
    let (a, b) = (zpoly(&mut rng, n, 3), zpoly(&mut rng, n + 1, 3));
    let r = resultant(&a, &b).expect("no fault");
    // the largest 31-bit primes, of 2-adicity below the list's (2^13 divides p − 1 for every prime of the list here)
    let mut checked = 0;
    for p in fourier_primes(31, 1, 12) {
        if (p - 1).trailing_zeros() >= 13 {
            continue;
        }
        let f = Fp31::new(p as u32);
        let image = |x: &[BigInt]| -> Vec<u32> { x.iter().map(|c| f.elem(c.rem_euclid_u64(p).unwrap())).collect() };
        let (ia, ib) = (image(&a), image(&b));
        if f.is_zero(ia[n]) || f.is_zero(ib[n + 1]) {
            continue; // a degree would drop
        }
        assert_eq!(
            r.rem_euclid_u64(p),
            Some(f.value(chain::resultant(&f, &ia, &ib))),
            "Res mod {p}"
        );
        checked += 1;
    }
    assert!(checked >= 4, "enough independent primes");
}

#[test]
fn a_short_bound_is_caught_by_the_check_prime() {
    let mut rng = Rng::new(0x581c_0005);
    let mut caught = 0;
    for _ in 0..20 {
        let a = zpoly(&mut rng, 6, 200);
        let b = zpoly(&mut rng, 5, 200);
        let truth = resultant_by_definition(&a, &b);
        match resultant_assuming_bits(&a, &b, 40) {
            Err(Fault::CheckPrime) => caught += 1,
            Ok(v) => assert_eq!(v, truth, "an answer is never wrong"),
            Err(e) => panic!("unexpected fault {e:?}"),
        }
        // With a sufficient stated bound the value is right.
        assert_eq!(
            resultant_assuming_bits(&a, &b, truth.bit_len() + 1).expect("no fault"),
            truth
        );
    }
    assert_eq!(caught, 20, "every short bound was caught");
}
