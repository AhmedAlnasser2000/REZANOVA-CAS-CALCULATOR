# The BIGINT5 prototypes (throwaway)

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

GCD, the add and subtract loops, half-GCD, and a division that makes two heap blocks instead of four. Base: `main` at `66fdb7a5`. The crate's unit tests pass on all of it with 32-bit digits.

**The result that counts, after CORE-ALLOC1:** `docs/architecture/bigint/bigint-roadmap.md` §3 (the core benchmark, all 630 problems). The table below is the first sample, before the allocator. It is less exact than it looks: with several builds in one page the browser treats identical files as one, so the unchanged twin was optimized sooner, and the first build loaded had up to 4% advantage.

**Measured on real problems, 2026-12-24** (a sample in one Chromium page, SIMD build, three copies of each build, geometric means; every answer identical). A twin of the base read 0.992–1.011×, so gains under about 2% are noise.

| Group | GCD | GCD and loops | Division | All three | All three, second sample |
|---|---|---|---|---|---|
| Equation, typed | 0.987× | 0.995× | 0.984× | 1.016× | 0.956× |
| Equation, heavy | 1.016× | 1.023× | 1.007× | 1.040× | 1.039× |
| Integration, typed | 0.979× | 0.984× | 0.979× | 1.013× | 0.982× |
| Integration, heavy | 0.997× | 0.997× | 0.994× | 1.024× | 0.993× |
| Graphing | 1.005× | 1.044× | 0.992× | 1.052× | 1.054× |

The largest single gains: 1.30× (`w2e-cyclic-5`) and 1.16× (`groebner-heavy`). The second sample has 110 problems under 60 ms; the first has 144. The full benchmark was not run on these prototypes, because every part is measured again on top of CORE-ALLOC1.

```diff
diff --git a/crates/rezanova-bigint/src/division.rs b/crates/rezanova-bigint/src/division.rs
index 3677ce03..eb2cb348 100644
--- a/crates/rezanova-bigint/src/division.rs
+++ b/crates/rezanova-bigint/src/division.rs
@@ -103,7 +103,7 @@ impl BigInt {
 }

 /// `|a| mod m` for a 64-bit `m > 0`: by a one-digit reciprocal when `m` fits a digit, otherwise by long division.
-fn rem_mag_u64(a: &[Limb], m: u64) -> u64 {
+pub(crate) fn rem_mag_u64(a: &[Limb], m: u64) -> u64 {
     if let Some(d) = crate::limb::fits_digit(m) {
         return crate::limb::to_u64(nat::div::LimbDivisor::new(d).rem(a));
     }
diff --git a/crates/rezanova-bigint/src/gcd.rs b/crates/rezanova-bigint/src/gcd.rs
index aa8a2ea7..bcd9eadc 100644
--- a/crates/rezanova-bigint/src/gcd.rs
+++ b/crates/rezanova-bigint/src/gcd.rs
@@ -28,16 +28,30 @@ pub(crate) fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
     }
     let shift = (a | b).trailing_zeros();
     a >>= a.trailing_zeros();
-    loop {
-        b >>= b.trailing_zeros();
-        if a > b {
-            core::mem::swap(&mut a, &mut b);
-        }
-        b -= a;
-        if b == 0 {
-            return a << shift;
-        }
+    b >>= b.trailing_zeros();
+    while a != b {
+        let (d, less) = a.overflowing_sub(b);
+        // b = min(a, b), a = |a - b| without its factors of two.
+        b = if less { a } else { b };
+        let d = if less { d.wrapping_neg() } else { d };
+        a = d >> d.trailing_zeros();
     }
+    a << shift
+}
+
+/// `gcd(a, b)` when one magnitude is zero, one or a word: no copy and no Lehmer step. `None` otherwise.
+fn small_operand(a: &[Limb], b: &[Limb]) -> Option<Vec<Limb>> {
+    let (big, small) = if a.len() >= b.len() { (a, b) } else { (b, a) };
+    if small.is_empty() {
+        return Some(big.to_vec());
+    }
+    let m = crate::repr::mag_u64(small)?;
+    if m == 1 {
+        return Some(alloc::vec![1]);
+    }
+    let r = crate::division::rem_mag_u64(big, m);
+    let (d, len) = crate::repr::u64_digits(gcd_u64(m, r));
+    Some(d[..len].to_vec())
 }

 /// The GCD tiers.
@@ -68,6 +82,9 @@ fn hgcd_applies(n: usize, threshold: usize, force: bool) -> bool {
 /// `gcd(a, b)` of magnitudes by the given tier (half-GCD steps while the smaller operand has at least `GCD_HGCD`
 /// digits, then Lehmer). With `force`, the first half-GCD step runs, and recurses, even below the crossover.
 pub(crate) fn gcd_mag(tier: GcdTier, a: &[Limb], b: &[Limb], mut force: bool) -> Vec<Limb> {
+    if !force && let Some(g) = small_operand(a, b) {
+        return g;
+    }
     let (mut u, mut v, _) = ordered(a, b);
     if tier == GcdTier::Euclid {
         while !v.is_empty() {
diff --git a/crates/rezanova-bigint/src/nat/add.rs b/crates/rezanova-bigint/src/nat/add.rs
index fb90764d..8bce0c21 100644
--- a/crates/rezanova-bigint/src/nat/add.rs
+++ b/crates/rezanova-bigint/src/nat/add.rs
@@ -6,54 +6,121 @@
 use alloc::vec::Vec;

 use super::trim;
-use crate::limb::{Limb, add_carry, sub_borrow};
+use crate::limb::{LIMB_BITS, Limb, low_digit, to_u64};
+
+/// Digits per 64-bit step: the loops below take one 64-bit digit or two 32-bit digits at a time, so WebAssembly's
+/// 64-bit additions do two digits' work.
+const PER: usize = (64 / LIMB_BITS) as usize;
+
+#[inline(always)]
+fn load(d: &[Limb]) -> u64 {
+    let mut w = 0;
+    for (k, &x) in d.iter().enumerate() {
+        w |= to_u64(x) << (LIMB_BITS as usize * k);
+    }
+    w
+}
+
+#[inline(always)]
+fn store(d: &mut [Limb], w: u64) {
+    for (k, x) in d.iter_mut().enumerate() {
+        *x = low_digit(w >> (LIMB_BITS as usize * k));
+    }
+}
+
+#[inline(always)]
+fn add_step(x: u64, y: u64, c: bool) -> (u64, bool) {
+    let (s, c1) = x.overflowing_add(y);
+    let (s, c2) = s.overflowing_add(u64::from(c));
+    (s, c1 | c2)
+}
+
+#[inline(always)]
+fn sub_step(x: u64, y: u64, c: bool) -> (u64, bool) {
+    let (d, c1) = x.overflowing_sub(y);
+    let (d, c2) = d.overflowing_sub(u64::from(c));
+    (d, c1 | c2)
+}
+
+/// `x[i] = step(x[i], y[i], carry)` over slices of one length, 64 bits at a time; returns the last carry.
+#[inline(always)]
+fn chain(x: &mut [Limb], y: &[Limb], step: impl Fn(u64, u64, bool) -> (u64, bool)) -> bool {
+    const BLOCK: usize = 4 * PER;
+    debug_assert_eq!(x.len(), y.len());
+    let mut c = false;
+    let (mut xs, mut ys) = (x.chunks_exact_mut(BLOCK), y.chunks_exact(BLOCK));
+    for (x, y) in (&mut xs).zip(&mut ys) {
+        for (x, y) in x.chunks_exact_mut(PER).zip(y.chunks_exact(PER)) {
+            let (w, over) = step(load(x), load(y), c);
+            store(x, w);
+            c = over;
+        }
+    }
+    for (x, &y) in xs.into_remainder().iter_mut().zip(ys.remainder()) {
+        let (w, over) = step(to_u64(*x), to_u64(y), c);
+        *x = low_digit(w);
+        // A 32-bit digit's carry or borrow shows in bit 32 of the word; a 64-bit digit's is the word's own.
+        c = over | (w.checked_shr(LIMB_BITS).unwrap_or(0) & 1 == 1);
+    }
+    c
+}
+
+/// `acc += b` in place; `acc` must have room (its length is at least `b.len()`). Returns the carry out of the
+/// top digit. Works on unnormalized slices.
+pub fn add_in_place(acc: &mut [Limb], b: &[Limb]) -> Limb {
+    let n = b.len().min(acc.len());
+    let (low, high) = acc.split_at_mut(n);
+    let mut c = chain(low, &b[..n], add_step);
+    for d in high {
+        if !c {
+            break;
+        }
+        (*d, c) = d.overflowing_add(1);
+    }
+    Limb::from(c)
+}
+
+/// `acc -= b` in place, for `acc >= b` as numbers and `b.len() <= acc.len()`.
+pub fn sub_in_place(acc: &mut [Limb], b: &[Limb]) {
+    let (low, high) = acc.split_at_mut(b.len());
+    let mut c = chain(low, b, sub_step);
+    for d in high {
+        if !c {
+            break;
+        }
+        (*d, c) = d.overflowing_sub(1);
+    }
+    debug_assert!(!c);
+}
+
+/// `x = y - x` in place, for `y >= x` as numbers (`y` fits in `x`'s width).
+pub fn rsub_in_place(x: &mut [Limb], y: &[Limb]) {
+    let (low, high) = x.split_at_mut(y.len());
+    let c = chain(low, y, |x, y, c| sub_step(y, x, c));
+    debug_assert!(!c && high.iter().all(|&d| d == 0));
+}

 /// `a + b`.
 pub fn add(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
     let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
     let mut out = Vec::with_capacity(long.len() + 1);
-    let mut carry = 0;
-    for i in 0..long.len() {
-        let (s, c) = add_carry(long[i], if i < short.len() { short[i] } else { 0 }, carry);
-        out.push(s);
-        carry = c;
-    }
+    out.extend_from_slice(long);
+    let carry = add_in_place(&mut out, short);
     if carry != 0 {
         out.push(carry);
     }
     out
 }

-/// `a − b` for `a ≥ b`.
+/// `a - b` for `a >= b`.
 pub fn sub(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
     debug_assert!(super::cmp(a, b) != core::cmp::Ordering::Less);
-    let mut out = Vec::with_capacity(a.len());
-    let mut borrow = 0;
-    for i in 0..a.len() {
-        let (d, br) = sub_borrow(a[i], if i < b.len() { b[i] } else { 0 }, borrow);
-        out.push(d);
-        borrow = br;
-    }
-    debug_assert_eq!(borrow, 0);
+    let mut out = a.to_vec();
+    sub_in_place(&mut out, b);
     trim(&mut out);
     out
 }

-/// `acc += b` in place; `acc` must have room (its length is at least `b.len()`). Returns the carry out of the
-/// top digit. Works on unnormalized slices.
-pub fn add_in_place(acc: &mut [Limb], b: &[Limb]) -> Limb {
-    let mut carry = 0;
-    for i in 0..acc.len() {
-        if i >= b.len() && carry == 0 {
-            break;
-        }
-        let (s, c) = add_carry(acc[i], if i < b.len() { b[i] } else { 0 }, carry);
-        acc[i] = s;
-        carry = c;
-    }
-    carry
-}
-
 /// `a + d` for a single digit.
 pub fn add_limb(a: &[Limb], d: Limb) -> Vec<Limb> {
     add(a, if d == 0 { &[] } else { core::slice::from_ref(&d) })
diff --git a/crates/rezanova-bigint/src/nat/div.rs b/crates/rezanova-bigint/src/nat/div.rs
index 12f8db28..c8fd5857 100644
--- a/crates/rezanova-bigint/src/nat/div.rs
+++ b/crates/rezanova-bigint/src/nat/div.rs
@@ -165,8 +165,21 @@ pub fn knuth_or_small(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
 fn knuth(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
     let n = b.len();
     let s = b[n - 1].leading_zeros();
-    let d = shift::shl_small_into(b, s, 0);
-    let mut u = shift::shl_small_into(a, s, 1);
+    // One buffer: a·2^s with a digit on top, then b·2^s. The remainder is left at its start and keeps it.
+    let w = a.len() + 1;
+    let mut buf = Vec::with_capacity(w + n);
+    for x in [a, b] {
+        let mut low = 0;
+        for &digit in x {
+            buf.push((digit << s) | low);
+            low = if s == 0 { 0 } else { digit >> (LIMB_BITS - s) };
+        }
+        if buf.len() < w {
+            buf.push(low);
+        }
+    }
+    let (u, d) = buf.split_at_mut(w);
+    let d = &*d;
     let m = a.len() - n;
     let (d1, d0) = (d[n - 1], d[n - 2]);
     let v = reciprocal_3by2(d1, d0);
@@ -182,12 +195,12 @@ fn knuth(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
             div_3by2(u2, u1, u0, d1, d0, v).0
         };
         // u[j..=j+n] −= qhat · d.
-        let mut borrow = submul(&mut u[j..=j + n], &d, qhat);
+        let mut borrow = submul(&mut u[j..=j + n], d, qhat);
         while borrow != 0 {
             #[cfg(test)]
             ADD_BACKS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
             qhat = qhat.wrapping_sub(1);
-            let carry = super::add::add_in_place(&mut u[j..=j + n], &d);
+            let carry = super::add::add_in_place(&mut u[j..=j + n], d);
             // The add-back wraps the window past zero exactly once.
             borrow = borrow.wrapping_sub(carry);
         }
@@ -195,9 +208,15 @@ fn knuth(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
     }
     trim(&mut q);
     // The remainder is u[0..n] shifted back.
-    let mut r = shift::shr(&u[..n], u64::from(s));
-    trim(&mut r);
-    (q, r)
+    if s != 0 {
+        for i in 0..n {
+            let high = if i + 1 < n { u[i + 1] << (LIMB_BITS - s) } else { 0 };
+            u[i] = (u[i] >> s) | high;
+        }
+    }
+    buf.truncate(n);
+    trim(&mut buf);
+    (q, buf)
 }

 /// `w −= d · m` over `w.len() = d.len() + 1` digits; returns the borrow out of the top (0 when no wrap).
diff --git a/crates/rezanova-bigint/src/nat/hgcd.rs b/crates/rezanova-bigint/src/nat/hgcd.rs
index 20d985ac..cd1fd728 100644
--- a/crates/rezanova-bigint/src/nat/hgcd.rs
+++ b/crates/rezanova-bigint/src/nat/hgcd.rs
@@ -9,25 +9,61 @@
 //! Every matrix is unimodular, so the GCD is preserved and the extended GCD can rebuild Bézout coefficients from it.

 use alloc::vec::Vec;
+use core::cmp::Ordering;

+use super::add::{add, sub};
 use super::div::div_rem;
 use super::lehmer::{Matrix, reduce};
+use super::mul::mul;
 use super::thresholds::GCDEXT_HGCD;
+use super::{cmp, trim, trimmed};
+use crate::limb::Limb;

 /// `⌊x / Bᵖ⌋`.
-fn top(x: &[super::Limb], p: usize) -> Vec<super::Limb> {
+fn top(x: &[Limb], p: usize) -> Vec<Limb> {
     if x.len() <= p { Vec::new() } else { x[p..].to_vec() }
 }

+/// `M⁻¹·(u, v)ᵀ`, given the reduced tops `M⁻¹·(⌊u/Bᵖ⌋, ⌊v/Bᵖ⌋)ᵀ = (ta, tb)ᵀ` the recursion returned: only the low
+/// `p` digits are multiplied by the matrix. `None` exactly when [`Matrix::apply_inverse`] gives `None`: a result
+/// would be negative or the pair out of order.
+fn apply_low(
+    m: &Matrix,
+    (ta, tb): (&[Limb], &[Limb]),
+    (u, v): (&[Limb], &[Limb]),
+    p: usize,
+) -> Option<(Vec<Limb>, Vec<Limb>)> {
+    let low = |x: &[Limb]| trimmed(&x[..p.min(x.len())]).to_vec();
+    let (u0, v0) = (low(u), low(v));
+    // M⁻¹ = det·[[m11, −m01], [−m10, m00]].
+    let [m00, m01, m10, m11] = &m.m;
+    let (mut a_plus, mut a_minus) = (mul(m11, &u0), mul(m01, &v0));
+    let (mut b_plus, mut b_minus) = (mul(m00, &v0), mul(m10, &u0));
+    if m.negative {
+        core::mem::swap(&mut a_plus, &mut a_minus);
+        core::mem::swap(&mut b_plus, &mut b_minus);
+    }
+    let join = |top: &[Limb], plus: &[Limb], minus: &[Limb]| {
+        let mut x = Vec::with_capacity(p + top.len() + 1);
+        x.resize(p, 0);
+        x.extend_from_slice(top);
+        trim(&mut x);
+        let x = add(&x, plus);
+        (cmp(&x, minus) != Ordering::Less).then(|| sub(&x, minus))
+    };
+    let (a, b) = (join(ta, &a_plus, &a_minus)?, join(tb, &b_plus, &b_minus)?);
+    (cmp(&a, &b) != Ordering::Less).then_some((a, b))
+}
+
 /// The half-GCD of `u ≥ v > 0`: `(M, u', v')` with `(u, v)ᵀ = M·(u', v')ᵀ`, `u' ≥ v'`, and `v'` reduced to about
 /// `⌊n/2⌋ + 1` digits for `n = u.len()` (the identity when no reduction applies).
-pub fn hgcd(u: &[super::Limb], v: &[super::Limb]) -> (Matrix, Vec<super::Limb>, Vec<super::Limb>) {
+pub fn hgcd(u: &[Limb], v: &[Limb]) -> (Matrix, Vec<Limb>, Vec<Limb>) {
     hgcd_at(u, v, false)
 }

 /// [`hgcd`], recursing at the top even below the crossover when `force` is set (tier timing); deeper levels follow
 /// the crossover.
-pub fn hgcd_at(u: &[super::Limb], v: &[super::Limb], force: bool) -> (Matrix, Vec<super::Limb>, Vec<super::Limb>) {
+pub fn hgcd_at(u: &[Limb], v: &[Limb], force: bool) -> (Matrix, Vec<Limb>, Vec<Limb>) {
     let n = u.len();
     let s = n / 2 + 1;
     if v.len() <= s {
@@ -38,10 +74,11 @@ pub fn hgcd_at(u: &[super::Limb], v: &[super::Limb], force: bool) -> (Matrix, Ve
         return reduce(u, v, s);
     }
     let p = n / 2;
-    let (m1, _, _) = hgcd(&top(u, p), &top(v, p));
-    let (mut m, mut a, mut b) = match m1.apply_inverse(u, v) {
-        Some((a, b)) if !m1.is_identity() => (m1, a, b),
-        _ => (Matrix::identity(), u.to_vec(), v.to_vec()),
+    let (m1, ta, tb) = hgcd(&top(u, p), &top(v, p));
+    let reduced = if m1.is_identity() { None } else { apply_low(&m1, (&ta, &tb), (u, v), p) };
+    let (mut m, mut a, mut b) = match reduced {
+        Some((a, b)) => (m1, a, b),
+        None => (Matrix::identity(), u.to_vec(), v.to_vec()),
     };
     if b.len() <= s {
         return (m, a, b);
@@ -53,9 +90,9 @@ pub fn hgcd_at(u: &[super::Limb], v: &[super::Limb], force: bool) -> (Matrix, Ve
         return (m, a, b);
     }
     let p2 = (2 * s).saturating_sub(a.len()).max(1);
-    let (m2, _, _) = hgcd(&top(&a, p2), &top(&b, p2));
+    let (m2, ta, tb) = hgcd(&top(&a, p2), &top(&b, p2));
     if !m2.is_identity()
-        && let Some((a2, b2)) = m2.apply_inverse(&a, &b)
+        && let Some((a2, b2)) = apply_low(&m2, (&ta, &tb), (&a, &b), p2)
     {
         m = m.times(&m2);
         (a, b) = (a2, b2);
diff --git a/crates/rezanova-bigint/src/nat/karatsuba.rs b/crates/rezanova-bigint/src/nat/karatsuba.rs
index 78d24d83..b3c4e68e 100644
--- a/crates/rezanova-bigint/src/nat/karatsuba.rs
+++ b/crates/rezanova-bigint/src/nat/karatsuba.rs
@@ -8,10 +8,10 @@

 use core::cmp::Ordering;

-use super::add::add_in_place;
+use super::add::{add_in_place, sub_in_place};
 use super::mul::{mul_into as dispatch_mul, sqr_into as dispatch_sqr};
 use super::trimmed;
-use crate::limb::{Limb, sub_borrow};
+use crate::limb::Limb;

 /// Compares `x` and `y` as numbers (either may carry zero digits on top).
 pub fn cmp_unnormalized(x: &[Limb], y: &[Limb]) -> Ordering {
@@ -29,34 +29,12 @@ pub fn cmp_unnormalized(x: &[Limb], y: &[Limb]) -> Ordering {
 pub fn abs_diff_into(out: &mut [Limb], x: &[Limb], y: &[Limb]) -> bool {
     let less = cmp_unnormalized(x, y) == Ordering::Less;
     let (big, small) = if less { (y, x) } else { (x, y) };
-    let mut borrow = 0;
-    for (i, d) in out.iter_mut().enumerate() {
-        let (r, b) = sub_borrow(
-            big.get(i).copied().unwrap_or(0),
-            small.get(i).copied().unwrap_or(0),
-            borrow,
-        );
-        *d = r;
-        borrow = b;
-    }
-    debug_assert_eq!(borrow, 0);
+    out[..big.len()].copy_from_slice(big);
+    out[big.len()..].fill(0);
+    sub_in_place(out, trimmed(small));
     less
 }

-/// `acc −= b` in place (`acc ≥ b` as numbers; `b.len() ≤ acc.len()`).
-pub fn sub_in_place(acc: &mut [Limb], b: &[Limb]) {
-    let mut borrow = 0;
-    for (i, slot) in acc.iter_mut().enumerate() {
-        if i >= b.len() && borrow == 0 {
-            break;
-        }
-        let (d, br) = sub_borrow(*slot, b.get(i).copied().unwrap_or(0), borrow);
-        *slot = d;
-        borrow = br;
-    }
-    debug_assert_eq!(borrow, 0);
-}
-
 /// `t = out[..2h] + out[2h..]` (the two outer products), in `t` of `2h + 1` digits.
 fn outer_sum(t: &mut [Limb], out: &[Limb], h: usize) {
     t.fill(0);
diff --git a/crates/rezanova-bigint/src/nat/lehmer.rs b/crates/rezanova-bigint/src/nat/lehmer.rs
index 2de98e76..30d65ac7 100644
--- a/crates/rezanova-bigint/src/nat/lehmer.rs
+++ b/crates/rezanova-bigint/src/nat/lehmer.rs
@@ -153,31 +153,67 @@ fn small(x: &[Limb]) -> Option<u64> {
     }
 }

-/// `gcd(u, v)` for normalized magnitudes. Each Lehmer step writes into two buffers swapped with `u` and `v`, so the
-/// loop allocates only for its Euclid steps.
+/// `(nu, nv) = (a·u + b·v, c·u + d·v)` in one pass, for `u.len() == v.len()` (zero digits allowed on top of `v`) and
+/// cosequence entries of opposite signs in each row; `false` when a result is negative or outgrows `u`.
+fn lin_comb_pair(u: &[Limb], v: &[Limb], k: [SWide; 4], nu: &mut [Limb], nv: &mut [Limb]) -> bool {
+    let [a, b, c, d] = k;
+    let (mut p, mut q): (SWide, SWide) = (0, 0);
+    for (((&x, &y), s), t) in u.iter().zip(v).zip(nu.iter_mut()).zip(nv.iter_mut()) {
+        let (x, y) = (x as SWide, y as SWide);
+        p += a * x + b * y;
+        q += c * x + d * y;
+        *s = p as Limb;
+        *t = q as Limb;
+        p >>= LIMB_BITS;
+        q >>= LIMB_BITS;
+    }
+    p == 0 && q == 0
+}
+
+/// `gcd(u, v)` for normalized magnitudes: Lehmer steps that write both new numbers in one pass into two buffers of the
+/// first length, swapped with `u` and `v`, so the loop allocates only for its Euclid steps.
 pub fn gcd(u: &[Limb], v: &[Limb]) -> Vec<Limb> {
-    let (mut u, mut v) = if cmp(u, v) == Ordering::Less {
-        (v.to_vec(), u.to_vec())
-    } else {
-        (u.to_vec(), v.to_vec())
-    };
-    let (mut nu, mut nv) = (Vec::with_capacity(u.len() + 1), Vec::with_capacity(u.len() + 1));
+    let (big, small_one) = if cmp(u, v) == Ordering::Less { (v, u) } else { (u, v) };
+    if small_one.is_empty() {
+        return big.to_vec();
+    }
+    let n = big.len();
+    let (mut u, mut v) = (big.to_vec(), small_one.to_vec());
+    v.resize(n, 0);
+    let (mut nu, mut nv) = (vec![0; n], vec![0; n]);
+    let (mut un, mut vn) = (n, small_one.len());
     loop {
-        if v.is_empty() {
+        if vn == 0 {
+            u.truncate(un);
             return u;
         }
-        if let (Some(a), Some(b)) = (small(&u), small(&v)) {
+        if let (Some(a), Some(b)) = (small(&u[..un]), small(&v[..vn])) {
             let (d, len) = crate::repr::u64_digits(crate::gcd::gcd_u64(a, b));
             return d[..len].to_vec();
         }
-        let stepped = u.len() <= v.len() + 1 && lehmer_step_into(&u, &v, &mut nu, &mut nv).is_some();
-        if stepped {
-            core::mem::swap(&mut u, &mut nu);
-            core::mem::swap(&mut v, &mut nv);
-        } else {
-            let (_, r) = div_rem(&u, &v);
-            u = core::mem::replace(&mut v, r);
+        if un <= vn + 1 {
+            let shift = bit_len(&u[..un]).saturating_sub(WINDOW);
+            let (uh, vh) = (bits_from(&u[..un], shift), bits_from(&v[..vn], shift));
+            if let Some(k) = cosequence(uh, vh)
+                && (k[0] == 0 || k[1] == 0 || (k[0] > 0) != (k[1] > 0))
+                && (k[2] == 0 || k[3] == 0 || (k[2] > 0) != (k[3] > 0))
+                && lin_comb_pair(&u[..un], &v[..un], k, &mut nu[..un], &mut nv[..un])
+            {
+                let (a, b) = (super::trimmed(&nu[..un]).len(), super::trimmed(&nv[..un]).len());
+                if cmp(&nu[..a], &nv[..b]) != Ordering::Less && cmp(&nu[..a], &u[..un]) == Ordering::Less {
+                    core::mem::swap(&mut u, &mut nu);
+                    core::mem::swap(&mut v, &mut nv);
+                    (un, vn) = (a, b);
+                    continue;
+                }
+            }
         }
+        let (_, r) = div_rem(&u[..un], &v[..vn]);
+        core::mem::swap(&mut u, &mut v);
+        un = vn;
+        vn = r.len();
+        v[..vn].copy_from_slice(&r);
+        v[vn..un].fill(0);
     }
 }

diff --git a/crates/rezanova-bigint/src/nat/toom.rs b/crates/rezanova-bigint/src/nat/toom.rs
index 6b82a141..25634d68 100644
--- a/crates/rezanova-bigint/src/nat/toom.rs
+++ b/crates/rezanova-bigint/src/nat/toom.rs
@@ -15,11 +15,11 @@

 use core::cmp::Ordering;

-use super::add::add_in_place;
-use super::karatsuba::{abs_diff_into, cmp_unnormalized, sub_in_place};
+use super::add::{add_in_place, rsub_in_place, sub_in_place};
+use super::karatsuba::{abs_diff_into, cmp_unnormalized};
 use super::mul::{mul_basecase_into, mul_into, sqr_into};
 use super::trimmed;
-use crate::limb::{LIMB_BITS, Limb, mul_wide, sub_borrow};
+use crate::limb::{LIMB_BITS, Limb, mul_wide};

 /// `d⁻¹ mod B` for odd `d` (Newton's iteration: each step doubles the correct low bits).
 pub(super) const fn inverse_mod_b(d: Limb) -> Limb {
@@ -53,18 +53,6 @@ fn divexact_by3_in_place(x: &mut [Limb]) {
     divexact_by_odd_in_place(x, 3, INV3);
 }

-/// `x ← y − x` in place, for `y ≥ x` as numbers (`y` fits in `x`'s width).
-fn rsub_in_place(x: &mut [Limb], y: &[Limb]) {
-    debug_assert!(y.len() <= x.len());
-    let mut borrow = 0;
-    for (i, d) in x.iter_mut().enumerate() {
-        let (r, b) = sub_borrow(y.get(i).copied().unwrap_or(0), *d, borrow);
-        *d = r;
-        borrow = b;
-    }
-    debug_assert_eq!(borrow, 0);
-}
-
 /// `x ← x · 2^bits` in place, `0 < bits < LIMB_BITS` (the result fits).
 pub(super) fn shl_in_place(x: &mut [Limb], bits: u32) {
     let mut carry = 0;
```
