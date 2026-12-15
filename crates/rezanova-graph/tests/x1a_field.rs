// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1a (X1 specification §2): the prime fields and the primes, against plain residues through `u128` and trial
//! division. The large sets run optimized in `npm run test:rust-core`.

mod support;

use rezanova_graph::exact::field::{Fp31, PrimeField, batch_inverse};
use rezanova_graph::exact::field62::{Fp62, wide_mul, wide_mul_split};
use rezanova_graph::exact::primes::{Prime, PrimeTable, fourier_primes, is_prime, primitive_root, root_of_unity};
use support::modular::{addm, invm, mulm, powm, prime_by_division, subm};
use support::{LARGE, Rng, SMALL};

/// Every operation of `f` on the residues `a, b, c, d` against `u128` remainders.
fn check_ops<F: PrimeField>(f: &F, a: u64, b: u64, c: u64, d: u64) {
    let p = f.modulus();
    let (x, y, z, w) = (f.elem(a), f.elem(b), f.elem(c), f.elem(d));
    let (a, b, c, d) = (a % p, b % p, c % p, d % p);
    assert_eq!(f.value(x), a, "elem/value of {a} mod {p}");
    assert_eq!(f.value(f.add(x, y)), addm(a, b, p), "{a} + {b} mod {p}");
    assert_eq!(f.value(f.sub(x, y)), subm(a, b, p), "{a} − {b} mod {p}");
    assert_eq!(f.value(f.mul(x, y)), mulm(a, b, p), "{a}·{b} mod {p}");
    assert_eq!(f.value(f.neg(x)), subm(0, a, p), "−{a} mod {p}");
    let ab = mulm(a, b, p);
    let cd = mulm(c, d, p);
    assert_eq!(
        f.value(f.mul_add(x, y, z, w)),
        addm(ab, cd, p),
        "{a}·{b} + {c}·{d} mod {p}"
    );
    assert_eq!(
        f.value(f.mul_sub(x, y, z, w)),
        subm(ab, cd, p),
        "{a}·{b} − {c}·{d} mod {p}"
    );
    assert_eq!(f.value(f.mul_const(x, f.constant(y))), ab, "{a}·const({b}) mod {p}");
    assert_eq!(f.is_zero(x), a == 0);
    // Elements stay in [0, p) whatever their representation.
    for e in [
        f.add(x, y),
        f.sub(x, y),
        f.mul(x, y),
        f.mul_add(x, y, z, w),
        f.mul_sub(x, y, z, w),
    ] {
        assert_eq!(f.elem(f.value(e)), e, "the representation is canonical mod {p}");
    }
}

fn check_inverse<F: PrimeField>(f: &F, a: u64) {
    let p = f.modulus();
    let a = a % p;
    match f.inv(f.elem(a)) {
        None => assert_eq!(a, 0),
        Some(i) => assert_eq!(f.value(i), invm(a, p), "1/{a} mod {p}"),
    }
}

/// The interesting residues of `p`: the ends, the middle, the Montgomery constants, and values past `p`.
fn edges(p: u64) -> Vec<u64> {
    let mut v = vec![
        0,
        1,
        2,
        3,
        p - 1,
        p - 2,
        p / 2,
        p / 2 + 1,
        p,
        p + 1,
        2 * p - 1,
        u64::MAX,
        u64::MAX - 1,
    ];
    v.push(((1u128 << 32) % p as u128) as u64);
    v.push(((1u128 << 64) % p as u128) as u64);
    v.push((1u64 << 31) - 1);
    v.push(1u64 << 32);
    v
}

#[test]
fn fp31_is_exhaustive_for_small_primes() {
    for p in [3u64, 5, 7, 17, 257] {
        let f = Fp31::new(p as u32);
        for a in 0..p {
            check_inverse(&f, a);
            for b in 0..p {
                check_ops(&f, a, b, (a * 7 + b) % p, (b * 3 + 1) % p);
            }
        }
    }
    // 65537: every inverse and every product with a fixed set
    let f = Fp31::new(65537);
    for a in 0..65537 {
        check_inverse(&f, a);
        for b in [0u64, 1, 2, 3, 255, 256, 65535, 65536] {
            check_ops(&f, a, b, b, a);
        }
    }
}

/// The 31-bit primes of the tests: Fourier primes of several 2-adicities, the largest prime below 2^31, plain primes.
fn primes31() -> Vec<u64> {
    let mut v = vec![
        2_147_483_647,
        2_013_265_921,
        469_762_049,
        998_244_353,
        1_000_000_007,
        2_147_483_629,
    ];
    v.extend(fourier_primes(31, 20, 3));
    v.extend(fourier_primes(31, 24, 2));
    v
}

fn generated_fields(count: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    for p in primes31() {
        let f = Fp31::new(p as u32);
        let e = edges(p);
        for &a in &e {
            check_inverse(&f, a);
            for &b in &e {
                check_ops(&f, a, b, b, a);
            }
        }
        for _ in 0..count {
            let (a, b, c, d) = (rng.u64(), rng.below(p), rng.u64(), rng.below(p));
            check_ops(&f, a, b, c, d);
            check_inverse(&f, a);
        }
    }
    let mut table = PrimeTable::new(62, 30);
    for i in 0..4 {
        let p = table.get(i).expect("62-bit Fourier primes").p;
        for q in [p, (1u64 << 61) - 1, 4_611_686_018_427_387_847] {
            let f = Fp62::new(q);
            let e = edges(q);
            for &a in &e {
                check_inverse(&f, a);
                for &b in &e {
                    check_ops(&f, a, b, a, b);
                }
            }
            for _ in 0..count / 4 {
                let (a, b, c, d) = (rng.u64(), rng.below(q), rng.u64(), rng.below(q));
                check_ops(&f, a, b, c, d);
                check_inverse(&f, a);
            }
        }
    }
}

#[test]
fn fields_against_u128_remainders() {
    generated_fields(SMALL, 0x581a_0001);
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn fields_against_u128_remainders_large() {
    generated_fields(LARGE, 0x581a_0002);
}

#[test]
fn montgomery_reduction_and_shoup_products() {
    let mut rng = Rng::new(0x581a_0003);
    for p in primes31() {
        let f = Fp31::new(p as u32);
        let r_inv = invm((1u64 << 32) % p, p);
        for _ in 0..SMALL {
            let t = rng.below(p << 32);
            assert_eq!(f.redc(t) as u64, mulm(t % p, r_inv, p), "REDC({t}) mod {p}");
            let (w, b) = (rng.below(p) as u32, rng.u64() as u32);
            assert_eq!(
                f.shoup(b, f.shoup_of(w)) as u64,
                mulm(w as u64, b as u64, p),
                "Shoup {w}·{b} mod {p}"
            );
        }
        for b in [0u32, 1, u32::MAX, u32::MAX - 1, f.p - 1, f.p, f.p + 1] {
            for w in [0u32, 1, f.p - 1, f.p / 2] {
                assert_eq!(f.shoup(b, f.shoup_of(w)) as u64, mulm(w as u64, b as u64, p));
            }
        }
    }
}

#[test]
fn the_split_product_is_the_u128_product() {
    let mut rng = Rng::new(0x581a_0004);
    let check = |a: u64, b: u64| {
        let t = a as u128 * b as u128;
        let want = (t as u64, (t >> 64) as u64);
        assert_eq!(wide_mul_split(a, b), want, "{a}·{b}");
        assert_eq!(wide_mul(a, b), want, "{a}·{b}");
    };
    let e = [
        0u64,
        1,
        2,
        u32::MAX as u64,
        1 << 32,
        (1 << 32) + 1,
        u64::MAX,
        u64::MAX - 1,
        1 << 63,
        (1 << 62) - 1,
    ];
    for &a in &e {
        for &b in &e {
            check(a, b);
        }
    }
    for _ in 0..SMALL * 20 {
        check(rng.u64(), rng.u64());
    }
}

#[test]
fn batch_inversion_is_one_inversion_at_a_time() {
    let mut rng = Rng::new(0x581a_0005);
    let f = Fp31::new(2_013_265_921);
    let g = Fp62::new(fourier_primes(62, 30, 1)[0]);
    for n in [0usize, 1, 2, 3, 4, 5, 63, 64, 65, 200] {
        let x: Vec<u32> = (0..n).map(|_| f.elem(1 + rng.below(f.modulus() - 1))).collect();
        let mut out = vec![0u32; n];
        assert_eq!(batch_inverse(&f, &x, &mut out), Some(()));
        for (a, i) in x.iter().zip(&out) {
            assert_eq!(Some(*i), f.inv(*a));
        }
        let y: Vec<u64> = (0..n).map(|_| g.elem(1 + rng.below(g.modulus() - 1))).collect();
        let mut out = vec![0u64; n];
        assert_eq!(batch_inverse(&g, &y, &mut out), Some(()));
        for (a, i) in y.iter().zip(&out) {
            assert_eq!(Some(*i), g.inv(*a));
        }
        if n > 0 {
            let mut z = x.clone();
            z[rng.below(n as u64) as usize] = 0;
            let mut out = vec![0u32; n];
            assert_eq!(batch_inverse(&f, &z, &mut out), None, "a zero has no inverse");
        }
    }
}

#[test]
fn powers_follow_fermat() {
    let mut rng = Rng::new(0x581a_0006);
    for p in primes31() {
        let f = Fp31::new(p as u32);
        for _ in 0..200 {
            let (a, e) = (rng.below(p), rng.u64());
            assert_eq!(f.value(f.pow(f.elem(a), e)), powm(a, e, p), "{a}^{e} mod {p}");
        }
    }
}

#[test]
fn primality_is_exact() {
    for n in 0..100_000u64 {
        assert_eq!(is_prime(n), prime_by_division(n), "{n}");
    }
    // Primes: Mersenne primes, the largest primes below 2^31, 2^32, 2^62 and 2^64.
    for n in [
        2_147_483_647u64,
        4_294_967_291,
        (1 << 61) - 1,
        4_611_686_018_427_387_847,
        18_446_744_073_709_551_557,
    ] {
        assert!(is_prime(n), "{n} is prime");
    }
    // Composites: Carmichael numbers, strong pseudoprimes to the first bases, a square of a prime near 2^32, and 2^64 − 1.
    let composites = [
        561u64,
        1_105,
        2_047,
        1_373_653,
        25_326_001,
        3_215_031_751,
        2_152_302_898_747,
        3_474_749_660_383,
        341_550_071_728_321,
        3_825_123_056_546_413_051,
        4_294_967_291 * 4_294_967_291,
        u64::MAX,
    ];
    for n in composites {
        assert!(!is_prime(n), "{n} is composite");
    }
}

/// Every `j·2^k + 1 < 2^bits` checked by trial division: the Fourier primes, largest first.
fn fourier_by_division(bits: u32, k: u32) -> Vec<u64> {
    let mut out = Vec::new();
    let mut j = ((1u64 << bits) - 2) >> k;
    while j > 0 {
        let c = j * (1u64 << k) + 1;
        if prime_by_division(c) {
            out.push(c);
        }
        j -= 1;
    }
    out
}

#[test]
fn fourier_prime_counts_below_2_31() {
    // The benchmark's independent count (x1-checks/twoadic.py): 40 primes with 2^22 | p − 1, 10 with 2^24.
    for (k, count) in [(22u32, 40usize), (24, 10), (27, 1)] {
        let list = fourier_primes(31, k, usize::MAX);
        assert_eq!(list.len(), count, "2^{k}");
        assert_eq!(list, fourier_by_division(31, k), "2^{k}");
    }
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn fourier_prime_counts_below_2_31_large() {
    let list = fourier_primes(31, 20, usize::MAX);
    assert_eq!(list.len(), 202, "2^20");
    assert_eq!(list, fourier_by_division(31, 20));
}

/// Lucas's certificate: `g^{p−1} = 1` and `g^{(p−1)/q} ≠ 1` for each prime `q | p − 1` prove `p` prime and `g` a
/// primitive root. `p − 1 = 2^k·j` is factored by trial division.
fn lucas(p: u64, g: u64) -> bool {
    let mut n = p - 1;
    let mut qs = Vec::new();
    let mut d = 2u64;
    while d * d <= n {
        if n.is_multiple_of(d) {
            qs.push(d);
            while n.is_multiple_of(d) {
                n /= d;
            }
        }
        d += 1;
    }
    if n > 1 {
        qs.push(n);
    }
    powm(g, p - 1, p) == 1 && qs.iter().all(|&q| powm(g, (p - 1) / q, p) != 1)
}

#[test]
fn primitive_roots_and_roots_of_unity() {
    // The least primitive root by brute force for small primes.
    for p in (3..2_000u64).filter(|&n| prime_by_division(n)) {
        let order = |g: u64| (1..p).find(|&e| powm(g, e, p) == 1).unwrap();
        let least = (2..p).find(|&g| order(g) == p - 1).unwrap();
        assert_eq!(primitive_root(p), least, "the least primitive root of {p}");
    }
    // Every prime below 100,000: the root carries a Lucas certificate and no smaller number does (3,631, with
    // p − 1 = 2·3·5·11², is the first prime whose factoring must not stop before a square).
    for p in (3..100_000u64).filter(|&n| prime_by_division(n)) {
        let g = primitive_root(p);
        assert!(
            lucas(p, g) && (2..g).all(|h| !lucas(p, h)),
            "the least primitive root of {p}"
        );
    }
    for p in primes31() {
        let g = primitive_root(p);
        assert!(lucas(p, g), "{g} is a primitive root of {p}");
        assert!((2..g).all(|h| !lucas(p, h)), "{g} is the least primitive root of {p}");
        let k = (p - 1).trailing_zeros();
        for e in 0..=k.min(20) {
            let w = root_of_unity(p, 1 << e);
            assert_eq!(powm(w, 1 << e, p), 1);
            if e > 0 {
                assert_eq!(powm(w, 1 << (e - 1), p), p - 1, "order exactly 2^{e} mod {p}");
            }
        }
    }
}

#[test]
fn the_62_bit_family_is_certified() {
    // Each listed 62-bit prime carries a Lucas certificate; each skipped candidate a Fermat witness or a factor.
    for k in [24u32, 30] {
        let list = fourier_primes(62, k, 3);
        assert_eq!(list.len(), 3);
        let mut j = ((1u64 << 62) - 2) >> k;
        for &p in &list {
            loop {
                let c = j * (1u64 << k) + 1;
                j -= 1;
                if c == p {
                    break;
                }
                let witness = (2..60u64).any(|a| c.is_multiple_of(a) || powm(a, c - 1, c) != 1);
                assert!(witness, "the skipped candidate {c} is composite");
            }
            assert!(p < 1 << 62 && (p - 1).is_multiple_of(1 << k));
            assert!(lucas(p, primitive_root(p)), "{p} is prime");
            let prime = Prime::new(p);
            assert_eq!(prime.g, primitive_root(p));
            assert!(prime.two_adicity >= k);
        }
    }
}

#[test]
fn the_prime_table_extends_without_changing_its_list() {
    let mut table = PrimeTable::new(31, 22);
    assert_eq!(table.shape(), (31, 22));
    let third = table.get(2).unwrap();
    let first_three: Vec<Prime> = table.listed().to_vec();
    let all: Vec<u64> = (0..).map_while(|i| table.get(i)).map(|p| p.p).collect();
    assert_eq!(all, fourier_primes(31, 22, usize::MAX));
    assert_eq!(&table.listed()[..3], &first_three[..]);
    assert_eq!(table.get(2), Some(third));
    assert_eq!(table.get(40), None, "40 primes below 2^31 with 2^22 | p − 1");
    for p in table.listed() {
        assert!(lucas(p.p, p.g));
        assert_eq!(p.two_adicity, (p.p - 1).trailing_zeros());
    }
}
