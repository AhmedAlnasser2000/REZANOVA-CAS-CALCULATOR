# BIGINT8: measurements before the plan

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Chromium 159, SIMD build, quiet 4-core cloud machine, CORE-ALLOC1's allocator in place, 2026-12-24. Throwaway prototype (below); all variants were checked to give equal results at every size.

## 1. A sum of 256 products, nanoseconds per product

| Words (64 bits each) | `BigInt`, today | `BigInt`, one reused buffer | A: 32-bit digits | B: 64-bit words | C: late carries | D: late carries, SIMD |
|---|---|---|---|---|---|---|
| 1 | 76.8 | 13.9 (5.5×) | **3.7 (21×)** | 3.8 | 3.5 | 4.5 |
| 2 | 89.8 | 28.0 (3.2×) | **11.7 (7.7×)** | 13.2 | 14.8 | 18.9 |
| 3 | 111.4 | 52.6 (2.1×) | 31.2 (3.6×) | 28.0 | **20.8 (5.4×)** | 41.0 |
| 4 | 140.4 | 71.9 (2.0×) | **45.3 (3.1×)** | 52.7 | 60.8 | 65.3 |
| 6 | 214.8 | 155.3 (1.4×) | **93.4 (2.3×)** | 111.7 | 134.7 | 134.6 |
| 8 | 320.1 | 320.4 (1.0×) | **163.4 (2.0×)** | 278.9 | 162.7 | 230.7 |

Three runs agreed within 2%. Operands have their top bit set, so also the 1-word values are heap numbers in `BigInt`.

## 2. A polynomial product: many small products, or one big one

Two polynomials with random coefficients of equal size. "Small" is every coefficient as a sum of products with variant A. "Big" packs each polynomial into one `BigInt`, multiplies once and unpacks: it needs nothing new from bigint. The table shows how many times faster **one big product** is:

| Coefficients in each block | 1 word | 2 | 3 | 4 | 6 | 8 |
|---|---|---|---|---|---|---|
| 8 | 0.21× | 0.24× | 0.32× | 0.28× | 0.32× | 0.37× |
| 16 | 0.26× | 0.31× | 0.41× | 0.36× | 0.37× | 0.48× |
| 32 | 0.32× | 0.39× | 0.45× | 0.65× | 0.81× | **1.13×** |
| 64 | 0.41× | 0.96× | **1.30×** | **1.38×** | **1.35×** | **1.78×** |
| 128 | **1.42×** | **1.80×** | **1.82×** | **2.12×** | **2.70×** | **3.59×** |
| 256 | **2.05×** | **2.93×** | **3.68×** | **4.13×** | **5.26×** | **6.59×** |
| 871 | **5.28×** | **10.8×** | **11.2×** | **13.7×** | **15.8×** | **23.0×** |

At 871 coefficients and 8 words: 269 ms by small products, 11.7 ms by one big product.

## 2a. How long the blocks are: the numerics session's count

From `bigint8-reply.md` in the numerics N0 dossier, not checked here. **Not Graphing's own polynomials,** but one of the same kind made by that session:

| 23 Graeffe steps, a curve discriminant of degree 870 | Products needed | In blocks of 64 or more | In blocks of 128 or more |
|---|---|---|---|
| Centre 0, 128 bits | 0.96 million | 86% | 85% |
| Centre 0, 512 bits | 1.33 million | 86% | 85% |
| Centre 1, 128 bits | 0.36 million | 55% | 47% |
| Centre 1, 512 bits | 0.73 million | 67% | 58% |

The size differences double at every step: 100% of the products of steps 1 to 4 are in blocks of 128 or more, and none of those of steps 13 to 23. What is left for small sums when blocks of 64 or more use one big product: its counts times the speeds of §2b, without packing and radii. (Its first estimate used speeds without exponents and promised more.)

| | Products left for small sums | Today's `BigInt` | The small type |
|---|---|---|---|
| 128 bits, centre 0 / centre 1 | 136,000 / 164,000 | 18.7 / 22.6 ms | 3.7 / 4.5 ms |
| 512 bits, centre 0 / centre 1 | 186,000 / 243,000 | 73 / 95 ms | 45 / 59 ms |


## 2b. Sums with exponents, nanoseconds per product

Each term is a·b·2ᵉ with e from 0 to 190, known only at run time; 256 terms; all forms equal to the exact sum:

| Words | Today's `BigInt` | Fixed, bit shift on the product | Fixed, bit shift on one operand | Fixed, whole-word offset, operands one word longer | Best gain |
|---|---|---|---|---|---|
| 1 | 119 | **12.5** | 13.6 | 13.1 | 9.5× |
| 2 | 138 | 27.8 | **27.2** | 29.9 | 5.1× |
| 3 | 166 | 47.8 | **46.7** | 49.9 | 3.6× |
| 4 | 197 | 74.0 | **69.5** | 75.6 | 2.8× |
| 6 | 281 | **132.6** | 138.5 | 148.6 | 2.1× |
| 8 | 393 | **243.8** | 252 to 274 | 256.7 | **1.6×** |

`BigInt` is equally fast when it shifts the operand. In one of two runs the machine was disturbed at 3 and 4 words, for all forms alike; the gains agreed within 5%, except 8 words on one operand. A bit shift for each term is as fast as whole words or up to 9% faster, and it needs no longer operands.

## 2c. Digits read by two indexes, `a[i / 2][i % 2]`

| Words | 1 | 2 | 3 | 4 | 6 | 8 |
|---|---|---|---|---|---|---|
| Speed of two indexes against one flat array | 1.06× | 1.02× | 0.68–0.81× | 0.67× | 0.64–0.71× | 0.73× |

## 2d. Karatsuba's two helper loops by index, as the numerics session asks

`BigInt` products of 40 to 800 digits, two builds in one page, two runs: 0.993 to 1.035× of today's speed. No cost.

## 3. What this would do for today's app

Almost nothing. In the profile of `main` after CORE-ALLOC1, memory work that is not the workspaces' own takes 3.9% of typed Equation, 3.7% of heavy Equation, 0.9% of typed Integration and 4.4% of heavy Integration. That is the ceiling for avoiding allocations inside bigint.

## 4. The prototype

```rust
//! PROTOTYPE: sums of products of 1 to 8 64-bit words, with BigInt and with fixed-size values.
use rezanova_bigint::BigInt;
#[cfg(target_arch = "wasm32")]
#[global_allocator]
static A: rezanova_alloc::Pool<std::alloc::System> = rezanova_alloc::Pool::new(std::alloc::System);

/// Little-endian 32-bit digits, two for each logical word. `D` = 2·words.
#[derive(Clone, Copy)]
pub struct Fixed<const D: usize>(pub [u32; D]);

/// acc += a·b, schoolbook, row by row; the carry runs on into the rest of the accumulator.
#[inline]
pub fn mul_add<const D: usize, const W: usize>(acc: &mut [u32; W], a: &Fixed<D>, b: &Fixed<D>) {
    for i in 0..D {
        let x = u64::from(a.0[i]);
        let mut carry = 0u64;
        for j in 0..D {
            let t = x * u64::from(b.0[j]) + u64::from(acc[i + j]) + carry;
            acc[i + j] = t as u32;
            carry = t >> 32;
        }
        let mut k = i + D;
        while carry != 0 && k < W {
            let t = u64::from(acc[k]) + carry;
            acc[k] = t as u32;
            carry = t >> 32;
            k += 1;
        }
    }
}

fn digits(seed: &mut u64) -> u32 {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 32) as u32
}
pub const TERMS: usize = 256;
pub struct Data<const D: usize> { a: Vec<Fixed<D>>, b: Vec<Fixed<D>>, big_a: Vec<BigInt>, big_b: Vec<BigInt> }
fn big(d: &[u32]) -> BigInt { let mut v = BigInt::ZERO; for &x in d.iter().rev() { v = &v.shl(32) + &BigInt::from(u64::from(x)); } v }
pub fn data<const D: usize>() -> Data<D> {
    let mut s = 5;
    let mut one = || -> Vec<Fixed<D>> { (0..TERMS).map(|_| Fixed(std::array::from_fn(|i| digits(&mut s) | if i == D - 1 { 1 << 31 } else { 0 }))).collect() };
    let (a, b) = (one(), one());
    let (big_a, big_b) = (a.iter().map(|x| big(&x.0)).collect(), b.iter().map(|x| big(&x.0)).collect());
    Data { a, b, big_a, big_b }
}
pub fn fixed_sum<const D: usize, const W: usize>(d: &Data<D>) -> [u32; W] {
    let mut acc = [0u32; W];
    for i in 0..TERMS { mul_add(&mut acc, &d.a[i], &d.b[TERMS - 1 - i]); }
    acc
}
pub fn big_sum<const D: usize>(d: &Data<D>) -> BigInt {
    let mut acc = BigInt::ZERO;
    for i in 0..TERMS { acc = &acc + &(&d.big_a[i] * &d.big_b[TERMS - 1 - i]); }
    acc
}

// h: 64-bit words in memory, 32-bit products inside.
pub fn words_of<const D: usize, const N: usize>(v: &[Fixed<D>]) -> Vec<[u64; N]> { v.iter().map(|x| std::array::from_fn(|i| u64::from(x.0[2 * i]) | u64::from(x.0[2 * i + 1]) << 32)).collect() }
#[inline(always)]
fn half(v: &[u64], i: usize) -> u64 { (v[i / 2] >> (32 * (i % 2))) & 0xffff_ffff }
#[inline]
pub fn mul_add64<const N: usize, const W: usize>(acc: &mut [u64; W], a: &[u64; N], b: &[u64; N]) {
    for i in 0..N {
        let (x0, x1) = (a[i] & 0xffff_ffff, a[i] >> 32);
        let mut carry = 0u64;
        for j in 0..N {
            let (y0, y1) = (b[j] & 0xffff_ffff, b[j] >> 32);
            let (p00, p01, p10, p11) = (x0 * y0, x0 * y1, x1 * y0, x1 * y1);
            let mid = (p00 >> 32) + (p01 & 0xffff_ffff) + (p10 & 0xffff_ffff);
            let lo = (p00 & 0xffff_ffff) | mid << 32;
            let hi = p11 + (p01 >> 32) + (p10 >> 32) + (mid >> 32);
            let (t, c1) = acc[i + j].overflowing_add(lo);
            let (t, c2) = t.overflowing_add(carry);
            acc[i + j] = t;
            carry = hi + u64::from(c1) + u64::from(c2);
        }
        let mut k = i + N;
        while carry != 0 && k < W { let (t, c) = acc[k].overflowing_add(carry); acc[k] = t; carry = u64::from(c); k += 1; }
    }
}
// s: columns of 32-bit weight, each a u64; low and high halves of every product are added, carries settled at the end.
#[inline]
pub fn lazy_add<const N: usize, const C: usize>(col: &mut [u64; C], a: &[u64; N], b: &[u64; N]) {
    for i in 0..2 * N {
        let x = half(a, i);
        for j in 0..2 * N { let p = x * half(b, j); col[i + j] += p & 0xffff_ffff; col[i + j + 1] += p >> 32; }
    }
}
pub fn settle<const C: usize, const W: usize>(col: &[u64; C]) -> [u64; W] {
    let (mut out, mut carry) = ([0u64; W], 0u64);
    for k in 0..C { let t = col[k] + carry; if k / 2 < W { out[k / 2] |= (t & 0xffff_ffff) << (32 * (k % 2)); } carry = t >> 32; }
    out
}
// v: the same with two products at a time.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline]
pub fn lazy_simd<const N: usize, const C: usize>(col: &mut [u64; C], a: &[u64; N], b: &[u64; N]) {
    use core::arch::wasm32::*;
    let mask = u64x2_splat(0xffff_ffff);
    for i in 0..2 * N {
        let x = u32x4_splat(half(a, i) as u32);
        let mut held = u64x2_splat(0);
        for j in 0..N {
            let p = u64x2_extmul_low_u32x4(x, u32x4_shuffle::<0, 1, 0, 1>(u64x2(b[j], 0), u64x2(0, 0)));
            let (lo, hi) = (v128_and(p, mask), u64x2_shr(p, 32));
            // lo goes to columns k, k + 1; hi to k + 1, k + 2
            let k = i + 2 * j;
            let here = u64x2_add(lo, u64x2_shuffle::<1, 2>(held, hi));
            col[k] += u64x2_extract_lane::<0>(here);
            col[k + 1] += u64x2_extract_lane::<1>(here);
            held = hi;
        }
        col[i + 2 * N] += u64x2_extract_lane::<1>(held);
    }
}
#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
pub fn lazy_simd<const N: usize, const C: usize>(col: &mut [u64; C], a: &[u64; N], b: &[u64; N]) { lazy_add(col, a, b) }
macro_rules! more { ($($n:literal $wd:ident $h:ident $s:ident $v:ident $c:ident;)*) => { $(
    thread_local! { static $wd: (Vec<[u64; $n]>, Vec<[u64; $n]>) = { let d = data::<{ 2 * $n }>(); (words_of(&d.a), words_of(&d.b)) }; }
    #[unsafe(no_mangle)] pub extern "C" fn $h(n: u32) -> u32 { $wd.with(|d| { let mut x = 0; for _ in 0..n { let d = std::hint::black_box(d); let mut acc = [0u64; 2 * $n + 1]; for i in 0..TERMS { mul_add64(&mut acc, &d.0[i], &d.1[TERMS - 1 - i]); } x ^= std::hint::black_box(acc)[0] as u32; } x }) }
    #[unsafe(no_mangle)] pub extern "C" fn $s(n: u32) -> u32 { $wd.with(|d| { let mut x = 0; for _ in 0..n { let d = std::hint::black_box(d); let mut col = [0u64; 4 * $n + 2]; for i in 0..TERMS { lazy_add(&mut col, &d.0[i], &d.1[TERMS - 1 - i]); } x ^= std::hint::black_box(settle::<{ 4 * $n + 2 }, { 2 * $n + 1 }>(&col))[0] as u32; } x }) }
    #[unsafe(no_mangle)] pub extern "C" fn $v(n: u32) -> u32 { $wd.with(|d| { let mut x = 0; for _ in 0..n { let d = std::hint::black_box(d); let mut col = [0u64; 4 * $n + 2]; for i in 0..TERMS { lazy_simd(&mut col, &d.0[i], &d.1[TERMS - 1 - i]); } x ^= std::hint::black_box(settle::<{ 4 * $n + 2 }, { 2 * $n + 1 }>(&col))[0] as u32; } x }) }
    #[unsafe(no_mangle)] pub extern "C" fn $c() -> u32 { $wd.with(|d| {
        let (mut acc, mut c1, mut c2) = ([0u64; 2 * $n + 1], [0u64; 4 * $n + 2], [0u64; 4 * $n + 2]);
        for i in 0..TERMS { let (a, b) = (&d.0[i], &d.1[TERMS - 1 - i]); mul_add64(&mut acc, a, b); lazy_add(&mut c1, a, b); lazy_simd(&mut c2, a, b); }
        u32::from(acc == settle(&c1) && acc == settle(&c2) && { let e = fixed_sum::<{ 2 * $n }, { 4 * $n + 2 }>(&data()); acc.iter().enumerate().all(|(i, w)| e[2 * i] == *w as u32 && e[2 * i + 1] == (*w >> 32) as u32) })
    }) }
)* } }

// m: BigInt-like values (digits on the heap, any length), but the sum is kept in one buffer that is reused.
pub fn mul_add_slices(acc: &mut Vec<u32>, a: &[u32], b: &[u32]) {
    let need = a.len() + b.len() + 1;
    if acc.len() < need { acc.resize(need, 0); }
    for (i, &x) in a.iter().enumerate() {
        let x = u64::from(x);
        let mut carry = 0u64;
        let (row, rest) = acc[i..].split_at_mut(b.len());
        for (t, &y) in row.iter_mut().zip(b) { let v = x * u64::from(y) + u64::from(*t) + carry; *t = v as u32; carry = v >> 32; }
        for t in rest { if carry == 0 { break; } let v = u64::from(*t) + carry; *t = v as u32; carry = v >> 32; }
        if carry != 0 { acc.push(carry as u32); }
    }
}
type Heap = (Vec<Vec<u32>>, Vec<Vec<u32>>);
pub fn heap<const D: usize>() -> Heap { let d = data::<D>(); (d.a.iter().map(|x| x.0.to_vec()).collect(), d.b.iter().map(|x| x.0.to_vec()).collect()) }
pub fn heap_sum(d: &Heap) -> Vec<u32> { let mut acc = Vec::new(); for i in 0..TERMS { mul_add_slices(&mut acc, &d.0[i], &d.1[TERMS - 1 - i]); } acc }
macro_rules! inplace { ($($n:literal $h:ident $m:ident $q:ident;)*) => { $(
    thread_local! { static $h: Heap = heap::<{ 2 * $n }>(); }
    #[unsafe(no_mangle)] pub extern "C" fn $m(n: u32) -> u32 { $h.with(|d| { let mut x = 0; for _ in 0..n { x ^= std::hint::black_box(heap_sum(std::hint::black_box(d)))[0]; } x }) }
    #[unsafe(no_mangle)] pub extern "C" fn $q() -> u32 { $h.with(|d| { let v = heap_sum(d); let e = fixed_sum::<{ 2 * $n }, { 4 * $n + 2 }>(&data()); u32::from(e.iter().enumerate().all(|(i, &w)| v.get(i).copied().unwrap_or(0) == w)) }) }
)* } }
inplace! { 1 H1 m1 q1; 2 H2 m2 q2; 3 H3 m3 q3; 4 H4 m4 q4; 6 H6 m6 q6; 8 H8 m8 q8; }
macro_rules! sizes { ($($w:literal $name:ident $f:ident $g:ident $check:ident;)*) => { $(
    thread_local! { static $name: Data<{ 2 * $w }> = data(); }
    #[unsafe(no_mangle)] pub extern "C" fn $f(n: u32) -> u32 { $name.with(|d| { let mut x = 0; for _ in 0..n { x ^= std::hint::black_box(fixed_sum::<{ 2 * $w }, { 4 * $w + 2 }>(std::hint::black_box(d)))[0]; } x }) }
    #[unsafe(no_mangle)] pub extern "C" fn $g(n: u32) -> u32 { $name.with(|d| { let mut x = 0; for _ in 0..n { x ^= std::hint::black_box(big_sum(std::hint::black_box(d))).bit_len() as u32; } x }) }
    #[unsafe(no_mangle)] pub extern "C" fn $check() -> u32 { $name.with(|d| u32::from(big(&fixed_sum::<{ 2 * $w }, { 4 * $w + 2 }>(d)) == big_sum(d))) }
)* } }
sizes! { 1 D1 f1 g1 o1; 2 D2 f2 g2 o2; 3 D3 f3 g3 o3; 4 D4 f4 g4 o4; 6 D6 f6 g6 o6; 8 D8 f8 g8 o8; }
more! { 1 W1 h1 s1 v1 c1; 2 W2 h2 s2 v2 c2; 3 W3 h3 s3 v3 c3; 4 W4 h4 s4 v4 c4; 6 W6 h6 s6 v6 c6; 8 W8 h8 s8 v8 c8; }

// k: two polynomials of degree 870 as ONE product: each coefficient gets 2·64·words + 10 bits, packed and unpacked through bytes.
// p: the same product by sums of small fixed products, all coefficients, n² terms.
fn poly<const W: usize>(seed: u64, n: usize) -> Vec<[u64; W]> { let mut s = seed; (0..n).map(|_| std::array::from_fn(|i| (u64::from(digits(&mut s)) << 32 | u64::from(digits(&mut s))) | if i == W - 1 { 1 << 63 } else { 0 })).collect() }
/// Slots of whole 32-bit digits, so packing is a copy: 4·W + 1 digits each.
fn pack<const W: usize>(p: &[[u64; W]]) -> BigInt { let slot = 4 * (4 * W + 1); let mut b = vec![0u8; slot * p.len()]; for (c, o) in p.iter().zip(b.chunks_exact_mut(slot)) { for (w, t) in c.iter().zip(o.chunks_exact_mut(8)) { t.copy_from_slice(&w.to_le_bytes()); } } BigInt::from_le_bytes(false, &b) }
pub fn kronecker<const W: usize>(a: &[[u64; W]], b: &[[u64; W]]) -> Vec<u8> { (&pack(a) * &pack(b)).to_le_bytes().1 }
pub fn by_sums<const W: usize, const D: usize, const A: usize>(a: &[Fixed<D>], b: &[Fixed<D>]) -> Vec<[u32; A]> {
    { let n = a.len(); (0..2 * n - 1).map(|k| { let mut acc = [0u32; A]; for i in k.saturating_sub(n - 1)..=k.min(n - 1) { mul_add(&mut acc, &a[i], &b[k - i]); } acc }).collect() }
}
fn split<const W: usize, const D: usize>(p: &[[u64; W]]) -> Vec<Fixed<D>> { p.iter().map(|c| Fixed(std::array::from_fn(|i| (c[i / 2] >> (32 * (i % 2))) as u32))).collect() }
thread_local! { static LEN: std::cell::Cell<usize> = const { std::cell::Cell::new(871) }; }
#[unsafe(no_mangle)] pub extern "C" fn set_len(n: u32) { LEN.with(|l| l.set(n as usize)); }
macro_rules! polys { ($($n:literal $k:ident $sum:ident $ok:ident;)*) => { $(
    #[unsafe(no_mangle)] pub extern "C" fn $k(n: u32) -> u32 { let l = LEN.with(|l| l.get()); let d = (poly::<$n>(3, l), poly::<$n>(4, l)); let mut x = 0; for _ in 0..n { x ^= std::hint::black_box(kronecker(&d.0, &d.1)).len() as u32; } x }
    #[unsafe(no_mangle)] pub extern "C" fn $sum(n: u32) -> u32 { let l = LEN.with(|l| l.get()); let (a, b) = (split::<$n, { 2 * $n }>(&poly(3, l)), split::<$n, { 2 * $n }>(&poly(4, l))); let mut x = 0; for _ in 0..n { x ^= std::hint::black_box(by_sums::<$n, { 2 * $n }, { 4 * $n + 2 }>(&a, &b))[1][0]; } x }
    #[unsafe(no_mangle)] pub extern "C" fn $ok() -> u32 { let l = LEN.with(|l| l.get()); let d = (poly::<$n>(3, l), poly::<$n>(4, l)); let (a, b) = (split::<$n, { 2 * $n }>(&d.0), split::<$n, { 2 * $n }>(&d.1)); let s = by_sums::<$n, { 2 * $n }, { 4 * $n + 2 }>(&a, &b); let k = kronecker(&d.0, &d.1); let slot = 4 * (4 * $n + 1);
        u32::from(s.iter().enumerate().all(|(i, c)| (0..4 * $n + 1).all(|j| { let at = i * slot + 4 * j; let g = |o: usize| u32::from(k.get(at + o).copied().unwrap_or(0)); c[j] == g(0) | g(1) << 8 | g(2) << 16 | g(3) << 24 }))) }
)* } }
polys! { 1 k1 p1 r1; 2 k2 p2 r2; 3 k3 p3 r3; 4 k4 p4 r4; 6 k6 p6 r6; 8 k8 p8 r8; }
#[cfg(test)]
mod tests { #[test] fn equal() { for f in [super::c1, super::c2, super::c3, super::c4, super::c6, super::c8, super::o1, super::o2, super::o3, super::o4, super::o6, super::o8, super::q1, super::q2, super::q3, super::q4, super::q6, super::q8, super::r1, super::r2, super::r3, super::r4, super::r6, super::r8] { assert_eq!(f(), 1); } } }
```

## 5. After the outside review

The second round of prototypes (one-pass shift, Comba, Karatsuba on the stack, 28-bit digits; half squares; BIGINT5's loops on packed products) is in `gemini-review-check.md`. Its code:

```rust
//! PROTOTYPE: kernels for sums of a·b·2^e (e per term, run time), after the second outside review.
use rezanova_bigint::BigInt;
#[cfg(target_arch = "wasm32")]
#[global_allocator]
static A: rezanova_alloc::Pool<std::alloc::System> = rezanova_alloc::Pool::new(std::alloc::System);
pub const TERMS: usize = 256;
const M32: u64 = 0xffff_ffff;
fn digits(s: &mut u64) -> u32 { *s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407); (*s >> 32) as u32 }
fn big(d: &[u32]) -> BigInt { let mut v = BigInt::ZERO; for &x in d.iter().rev() { v = &v.shl(32) + &BigInt::from(u64::from(x)); } v }

/// Operand scanning: row by row.
#[inline]
fn rows<const D: usize, const P: usize>(a: &[u32; D], b: &[u32; D]) -> [u32; P] {
    let mut p = [0u32; P];
    for i in 0..D { let (x, mut c) = (u64::from(a[i]), 0u64); for j in 0..D { let t = x * u64::from(b[j]) + u64::from(p[i + j]) + c; p[i + j] = t as u32; c = t >> 32; } p[i + D] = c as u32; }
    p
}
/// Comba: column by column, halves summed apart, so nothing overflows for up to 2^31 products.
#[inline]
fn comba<const D: usize, const P: usize>(a: &[u32; D], b: &[u32; D]) -> [u32; P] {
    let (mut p, mut carry) = ([0u32; P], 0u64);
    for k in 0..2 * D - 1 {
        let (mut lo, mut hi) = (carry, 0u64);
        let (from, to) = (k.saturating_sub(D - 1), if k < D { k } else { D - 1 });
        for i in from..=to { let t = u64::from(a[i]) * u64::from(b[k - i]); lo += t & M32; hi += t >> 32; }
        p[k] = lo as u32; carry = hi + (lo >> 32);
    }
    p[2 * D - 1] = carry as u32;
    p
}
/// One level of Karatsuba on the stack: D = 2·H.
#[inline]
fn kara<const D: usize, const P: usize, const H: usize>(a: &[u32; D], b: &[u32; D]) -> [u32; P] {
    let part = |x: &[u32; D], at: usize| -> [u32; H] { std::array::from_fn(|i| x[at + i]) };
    let (a0, a1, b0, b1) = (part(a, 0), part(a, H), part(b, 0), part(b, H));
    let diff = |x: &[u32; H], y: &[u32; H]| -> ([u32; H], bool) { let mut o = [0u32; H]; let mut br = 0u64; for i in 0..H { let t = u64::from(x[i]).wrapping_sub(u64::from(y[i])).wrapping_sub(br); o[i] = t as u32; br = (t >> 32) & 1; } let neg = br == 1; if neg { let mut c = 1u64; for v in &mut o { let t = u64::from(!*v) + c; *v = t as u32; c = t >> 32; } } (o, neg) };
    let (l, h) = (rows::<H, D>(&a0, &b0), rows::<H, D>(&a1, &b1));
    let ((da, sa), (db, sb)) = (diff(&a1, &a0), diff(&b1, &b0));
    let m = rows::<H, D>(&da, &db);
    let mut p = [0u32; P];
    for i in 0..D { p[i] = l[i]; p[i + D] = h[i]; }
    // middle = l + h − (a1 − a0)(b1 − b0)
    let mut c = 0i64;
    for i in 0..D { let t = i64::from(p[H + i]) + i64::from(l[i]) + i64::from(h[i]) + if sa == sb { -i64::from(m[i]) } else { i64::from(m[i]) } + c; p[H + i] = t as u32; c = t >> 32; }
    let mut k = H + D; while c != 0 && k < P { let t = i64::from(p[k]) + c; p[k] = t as u32; c = t >> 32; k += 1; }
    p
}
/// acc += p·2^e in one pass.
#[inline]
fn add_shifted<const P: usize, const W: usize>(acc: &mut [u32; W], p: &[u32; P], e: u32) {
    let (off, s) = ((e / 32) as usize, e % 32);
    let (mut c, mut prev) = (0u64, 0u64);
    for k in 0..P { let v = u64::from(p[k]) << s | prev; prev = v >> 32; let t = u64::from(acc[off + k]) + (v & M32) + c; acc[off + k] = t as u32; c = t >> 32; }
    c += prev; let mut k = off + P;
    while c != 0 && k < W { let t = u64::from(acc[k]) + c; acc[k] = t as u32; c = t >> 32; k += 1; }
}
/// The two passes of the first prototype: shift, then add.
#[inline]
fn add_two_passes<const P: usize, const Q: usize, const W: usize>(acc: &mut [u32; W], p: &[u32; P], e: u32) {
    let mut q = [0u32; Q]; let (w, s) = (((e % 64) / 32) as usize, e % 32);
    for i in 0..P { let v = u64::from(p[i]) << s; q[i + w] |= v as u32; if i + w + 1 < Q { q[i + w + 1] |= (v >> 32) as u32; } }
    let off = 2 * (e / 64) as usize; let mut c = 0u64;
    for i in 0..Q { let t = u64::from(acc[off + i]) + u64::from(q[i]) + c; acc[off + i] = t as u32; c = t >> 32; }
    let mut k = off + Q; while c != 0 && k < W { let t = u64::from(acc[k]) + c; acc[k] = t as u32; c = t >> 32; k += 1; }
}
// ---- 28-bit limbs with room for carries; operands aligned once to a multiple of 28 bits ----
const M28: u64 = (1 << 28) - 1;
fn to28<const L: usize>(d: &[u32], shift: u32) -> [[u32; 4]; L] { let v = big(d).shl(u64::from(shift)); let (_, b) = v.to_le_bytes(); let bit = |i: usize| b.get(i / 8).map_or(0, |x| u32::from(x >> (i % 8) & 1)); std::array::from_fn(|q| std::array::from_fn(|r| (0..28).fold(0, |s, t| s | bit((4 * q + r) * 28 + t) << t))) }
#[inline]
fn settle<const C: usize>(col: &mut [u64; C]) { let mut c = 0; for v in col.iter_mut() { let t = *v + c; *v = t & M28; c = t >> 28; } }
#[inline]
fn scalar28<const L: usize, const C: usize>(col: &mut [u64; C], off: usize, a: &[[u32; 4]; L], b: &[[u32; 4]; L]) {
    for i in 0..4 * L { let x = u64::from(a[i / 4][i % 4]); for q in 0..L { for r in 0..4 { col[off + i + 4 * q + r] += x * u64::from(b[q][r]); } } }
}
fn value28(col: &[u64]) -> BigInt { let mut v = BigInt::ZERO; for &x in col.iter().rev() { v = &v.shl(28) + &BigInt::from(x); } v }
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod lanes {
    use core::arch::wasm32::*;
    pub type Pair = v128;
    pub fn zero() -> v128 { u64x2_splat(0) }
    /// Columns in two rows of pairs: `cols[p][m]` holds columns 2m + p and 2m + p + 1, so no lane ever moves.
    #[inline(always)]
    pub fn add<const L: usize, const M: usize>(cols: &mut [[v128; M]; 2], off: usize, a: &[[u32; 4]; L], b: &[[u32; 4]; L]) {
        let b: [v128; L] = std::array::from_fn(|q| u32x4(b[q][0], b[q][1], b[q][2], b[q][3]));
        for i in 0..4 * L {
            let x = u32x4_splat(a[i / 4][i % 4]); let (row, at) = ((off + i) % 2, (off + i) / 2); let row = &mut cols[row];
            for q in 0..L { row[at + 2 * q] = u64x2_add(row[at + 2 * q], u64x2_extmul_low_u32x4(x, b[q])); row[at + 2 * q + 1] = u64x2_add(row[at + 2 * q + 1], u64x2_extmul_high_u32x4(x, b[q])); }
        }
    }
    #[inline(always)]
    pub fn flush<const M: usize, const C: usize>(cols: &mut [[v128; M]; 2], out: &mut [u64; C]) { for p in 0..2 { for m in 0..M { let v = cols[p][m]; if 2 * m + p + 1 < C { out[2 * m + p] += u64x2_extract_lane::<0>(v); out[2 * m + p + 1] += u64x2_extract_lane::<1>(v); } cols[p][m] = u64x2_splat(0); } } }
}
#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
mod lanes {
    pub type Pair = [u64; 2];
    pub fn zero() -> Pair { [0; 2] }
    pub fn add<const L: usize, const M: usize>(cols: &mut [[Pair; M]; 2], off: usize, a: &[[u32; 4]; L], b: &[[u32; 4]; L]) { for i in 0..4 * L { let x = u64::from(a[i / 4][i % 4]); for j in 0..4 * L { let (row, at) = ((off + i) % 2, (off + i) / 2); cols[row][at + j / 2][j % 2] += x * u64::from(b[j / 4][j % 4]); } } }
    pub fn flush<const M: usize, const C: usize>(cols: &mut [[Pair; M]; 2], out: &mut [u64; C]) { for p in 0..2 { for m in 0..M { if 2 * m + p + 1 < C { out[2 * m + p] += cols[p][m][0]; out[2 * m + p + 1] += cols[p][m][1]; } cols[p][m] = [0; 2]; } } }
}
macro_rules! kernels { ($($n:literal $l:literal $m:ident;)*) => { $( pub mod $m { use super::*;
    pub const D: usize = 2 * $n; const P: usize = 4 * $n; const W: usize = 4 * $n + 10; const L: usize = $l; const C: usize = 8 * L + 10; const M: usize = 4 * L + 5; const EVERY: usize = 255 / (4 * L);
    type Set = (Vec<([u32; D], [u32; D], u32)>, Vec<([[u32; 4]; L], [[u32; 4]; L], usize)>, Vec<(BigInt, BigInt, u64)>);
    fn set() -> Set { let mut s = 5 + $n; let mut one = |k: &mut u64| -> [u32; D] { std::array::from_fn(|i| digits(k) | if i == D - 1 { 1 << 31 } else { 0 }) }; let mut r = (vec![], vec![], vec![]);
        for _ in 0..TERMS { let (a, b, ea, eb) = (one(&mut s), one(&mut s), digits(&mut s) % 96, digits(&mut s) % 96); r.0.push((a, b, ea + eb)); r.1.push((to28(&a, ea % 28), to28(&b, eb % 28), (ea / 28 + eb / 28) as usize)); r.2.push((big(&a), big(&b), u64::from(ea + eb))); } r }
    thread_local! { static S: Set = set(); }
    pub fn with_acc(f: impl Fn(&mut [u32; W], &[u32; D], &[u32; D], u32)) -> [u32; W] { S.with(|s| { let mut acc = [0; W]; for (a, b, e) in std::hint::black_box(&s.0) { f(&mut acc, a, b, *e); } acc }) }
    pub fn x() -> [u32; W] { with_acc(#[inline(always)] |acc, a, b, e| add_two_passes::<P, { P + 2 }, W>(acc, &rows(a, b), e)) }
    pub fn f() -> [u32; W] { with_acc(#[inline(always)] |acc, a, b, e| add_shifted::<P, W>(acc, &rows(a, b), e)) }
    pub fn c() -> [u32; W] { with_acc(#[inline(always)] |acc, a, b, e| add_shifted::<P, W>(acc, &comba(a, b), e)) }
    pub fn k() -> [u32; W] { with_acc(#[inline(always)] |acc, a, b, e| add_shifted::<P, W>(acc, &kara::<D, P, { D / 2 }>(a, b), e)) }
    pub fn s() -> [u64; C] { S.with(|s| { let mut col = [0u64; C]; for t in std::hint::black_box(&s.1).chunks(EVERY) { for (a, b, off) in t { scalar28(&mut col, *off, a, b); } settle(&mut col); } col }) }
    pub fn v() -> [u64; C] { S.with(|s| { let mut col = [0u64; C]; let mut cols = [[lanes::zero(); M]; 2]; for t in std::hint::black_box(&s.1).chunks(EVERY) { for (a, b, off) in t { lanes::add(&mut cols, *off, a, b); } lanes::flush(&mut cols, &mut col); settle(&mut col); } col }) }
    pub fn g() -> BigInt { S.with(|s| { let mut acc = BigInt::ZERO; for (a, b, e) in std::hint::black_box(&s.2) { acc = &acc + &(a * b).shl(*e); } acc }) }
    pub fn check() -> [bool; 6] { let e = g(); [big(&x()) == e, big(&f()) == e, big(&c()) == e, big(&k()) == e, value28(&s()) == e, value28(&v()) == e] }
} )* } }
kernels! { 1 1 w1; 2 2 w2; 3 2 w3; 4 3 w4; 6 4 w6; 8 5 w8; }
macro_rules! exports { ($($m:ident $x:ident $f:ident $c:ident $k:ident $s:ident $v:ident $g:ident $ok:ident;)*) => { $(
    #[unsafe(no_mangle)] pub extern "C" fn $x(n: u32) -> u32 { (0..n).fold(0, |t, _| t ^ std::hint::black_box($m::x())[3]) }
    #[unsafe(no_mangle)] pub extern "C" fn $f(n: u32) -> u32 { (0..n).fold(0, |t, _| t ^ std::hint::black_box($m::f())[3]) }
    #[unsafe(no_mangle)] pub extern "C" fn $c(n: u32) -> u32 { (0..n).fold(0, |t, _| t ^ std::hint::black_box($m::c())[3]) }
    #[unsafe(no_mangle)] pub extern "C" fn $k(n: u32) -> u32 { (0..n).fold(0, |t, _| t ^ std::hint::black_box($m::k())[3]) }
    #[unsafe(no_mangle)] pub extern "C" fn $s(n: u32) -> u32 { (0..n).fold(0, |t, _| t ^ std::hint::black_box($m::s())[3] as u32) }
    #[unsafe(no_mangle)] pub extern "C" fn $v(n: u32) -> u32 { (0..n).fold(0, |t, _| t ^ std::hint::black_box($m::v())[3] as u32) }
    #[unsafe(no_mangle)] pub extern "C" fn $g(n: u32) -> u32 { (0..n).fold(0, |t, _| t ^ std::hint::black_box($m::g()).bit_len() as u32) }
    #[unsafe(no_mangle)] pub extern "C" fn $ok() -> u32 { u32::from($m::check() == [true; 6]) }
)* } }
exports! { w1 x1 f1 c1 k1 s1 v1 g1 r1; w2 x2 f2 c2 k2 s2 v2 g2 r2; w3 x3 f3 c3 k3 s3 v3 g3 r3; w4 x4 f4 c4 k4 s4 v4 g4 r4; w6 x6 f6 c6 k6 s6 v6 g6 r6; w8 x8 f8 c8 k8 s8 v8 g8 r8; }
#[cfg(test)]
mod tests { #[test] fn equal() { use super::*; assert_eq!([w1::check(), w2::check(), w3::check(), w4::check(), w6::check(), w8::check()], [[true; 6]; 6]); } }
```

## 6. While it was built

**Timing could not settle a 2% question on this machine.** The same build of part B read 1.005, 0.977, 1.017, 1.013 and 0.989× on Integration's heavy group, and a build compared with itself read 0.994× (failed), 1.014× and 1.019×.

**So the executed instructions were counted,** on the app's own SIMD modules, for all 617 Equation and Integration problems. The count is the same in every run. It says how much work a change adds, not how long a browser takes. Above 1 means fewer instructions than before:

| Group | Part B: mean / worst | First rewording: mean / worst | Final rewording with the shift fix: mean / worst |
|---|---|---|---|
| Equation, typed | 1.0003 / 0.9995 | 0.9898 / 0.9574 | 0.9990 / 0.9933 |
| Equation, heavy (24 of 33) | 1.0036 / 1.0000 | 0.9813 / 0.9665 | 0.9976 / 0.9948 |
| Integration, typed | 1.0000 / 0.9998 | 0.9940 / 0.9856 | 0.9999 / 0.9991 |
| Integration, heavy | 1.0000 / 0.9997 | 0.9917 / 0.9869 | 0.9998 / 0.9991 |

- **What made the first rewording slow:** a flag beside the slice in the borrowed magnitude, and `trim` counting down first and cutting once. An empty slice in place of the flag, and cutting one digit at a time, compile to what was there before.
- **Who uses part B's loops:** 72 of the 617 problems call one of the changed functions, 48 reach the two-digit loop.

**The counter** (a scratch program; Wasmtime 52 counts "fuel", about one unit for each instruction; it is no part of the project). Its input has one problem in each line: module, group, id and request, separated by tabs, from `loadProblems` in `tools/core-bench-core.mjs`.

```rust
//! scratch: how many WebAssembly instructions each benchmark problem executes. usage: fuel <problems.tsv> <equation.wasm> <integration.wasm>
use wasmtime::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&a[1]).unwrap();
    let mut c = Config::new(); c.consume_fuel(true); let engine = Engine::new(&c).unwrap();
    for (key, prefix, file) in [("equation", "req", &a[2]), ("integration", "rint", &a[3])] {
        let bytes = std::fs::read(file).unwrap(); let module = Module::from_binary(&engine, &bytes).unwrap();
        let mut store = Store::new(&engine, ()); store.set_fuel(u64::MAX / 2).unwrap();
        let mut memory = None; let mut imports: Vec<Extern> = vec![];
        for i in module.imports() { match i.ty() {
            ExternType::Memory(t) => { let m = Memory::new(&mut store, t).unwrap(); memory = Some(m); imports.push(m.into()); }
            ExternType::Func(t) => { let r: Vec<ValType> = t.results().collect(); imports.push(Func::new(&mut store, t, move |_, _, out| { for (o, t) in out.iter_mut().zip(&r) { *o = Val::default_for_ty(t).unwrap(); } Ok(()) }).into()); }
            _ => panic!("import {}", i.name()) } }
        let x = Instance::new(&mut store, &module, &imports).unwrap();
        let memory = memory.or_else(|| x.get_memory(&mut store, "memory")).unwrap();
        let alloc = x.get_typed_func::<i32, i32>(&mut store, &format!("{prefix}_alloc")).unwrap();
        let free = x.get_typed_func::<(i32, i32), ()>(&mut store, &format!("{prefix}_free")).unwrap();
        let solve = x.get_typed_func::<(i32, i32), i32>(&mut store, &format!("{prefix}_solve")).unwrap();
        for l in text.lines() { let p: Vec<&str> = l.splitn(4, '\t').collect(); if p[0] != key { continue; } let input = p[3].replace("\\n", "\n"); let n = input.len() as i32;
            let mut used = 0;
            for _ in 0..2 { let q = alloc.call(&mut store, n).unwrap(); memory.write(&mut store, q as usize, input.as_bytes()).unwrap(); let before = store.get_fuel().unwrap(); solve.call(&mut store, (q, n)).unwrap(); used = before - store.get_fuel().unwrap(); free.call(&mut store, (q, n)).unwrap(); if used > 3_000_000_000 { break; } }
            println!("{}\t{}\t{used}", p[1], p[2]); }
    }
}
```

## 7. The real polynomials

The numerics session counted needed products on Graphing's 18 benchmark polynomials, with Graphing's own step counts and precisions (its message of 2026-12-24; the table is `x2-blocks.md` in its N1 dossier). It confirms §4's estimate, which came from made-up polynomials:

| Polynomials | Needed products in blocks of 64 or more |
|---|---|
| Degree 870 (256 and 512 bits) | 86 to 87% |
| Degree 512 | 92% |
| Degree 90 and below, and the Mignotte-like ones (64 bits) | 0 to 4%: the small type does nearly everything |

So its gate N3 needs both ways of multiplying. The heaviest case runs at 512 bits, the largest operand `Fixed` multiplies. These are counts, not times.
