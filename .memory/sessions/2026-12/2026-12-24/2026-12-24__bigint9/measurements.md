# BIGINT9: what was measured before the plan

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

Date: 2026-12-24. Machine: the 4-core cloud machine; Chromium 159, SIMD build. "Instructions" are executed WebAssembly instructions, counted with the scratch program of BIGINT8's `measurements.md` §6 on the 617 Equation and Integration problems of the core benchmark. The base is BIGINT8's final code.

## 1. What the engines ask the crate to do

Native run with 32-bit digits; "long" means longer than an `i64`.

| | Equation, typed | Equation, heavy | Integration, typed | Integration, heavy |
|---|---|---|---|---|
| Gcds | 4.4 million | 4.3 million | 4.7 million | 4.9 million |
| … one number is 0 or 1 | **82%** | **64%** | **95%** | **69%** |
| Divisions | 25.9 million | 9.7 million | 9.5 million | 10.0 million |
| … a short number by 1 | 13% | 35% | **95%** | **72%** |
| Products | 31.5 million | 25.4 million | 4.8 million | 5.3 million |
| … a long number by 1 or −1 | 21% | 6% | 0% | 7% |
| Sums and differences | 35.6 million | 23.3 million | 1.1 million | 1.0 million |
| … a long number and 0 | 20% | 4% | 0% | 2% |
| Reading decimal text | 99,000 | 239,000 | 800 | 700 |

Fractions with denominator 1 cause most of it.

## 2. What the small operations cost

Instructions for one call, the test loop included (about 50):

| | Today | With a short cut |
|---|---|---|
| gcd(20 bits, 18 bits) | 762 | 752 |
| gcd(20 bits, 1) | **638** | **72** |
| gcd(1, 1) | 266 | 68 |
| product of two numbers below 2^31 | **159** | **92** |
| product of 60 by 50 bits | 898 | 906 |

- **gcd with 1:** the binary method subtracts 1 and shifts until nothing is left.
- **Small products:** `i64::checked_mul` goes through a 128-bit product in WebAssembly (the helper `__multi3` is in the module).
- **Division:** quotient and remainder are two slow instructions there; the remainder can come from q·y.

## 3. The short cuts on real problems

| Group | Instructions: mean / best problem | Time in Chromium |
|---|---|---|
| Integration, typed | 1.135× / 1.18× | **1.146×** |
| Integration, heavy | 1.127× / 1.18× | **1.127×** |
| Equation, typed | 1.067× / 1.16× | **1.037×** |
| Equation, heavy | 1.049× / 1.22× | **1.023×** |

- **The time was measured with a first version** (gcd, small products, division of short numbers by 1); all four groups passed, no problem slower. The instruction counts are the full version's, which also covers adding 0 and multiplying or dividing long numbers by 1. The first version counted 1.134, 1.115, 1.062 and 1.027.
- **No counted problem needs more instructions** than before.

## 4. Adding in place

**On the engines' problems it gives almost nothing:** 1.002× on typed Equation, 1.005× on heavy Equation, 1.000× on Integration, with owned operands reusing their memory and about 60 places of the form `x = iadd(ctx, &x, …)` switched.

**On its own,** in Chromium, nanoseconds, against making a new number. "Shifted" adds b·2^7:

| Bits | Add: new / in place | Shifted: new / in place | One product, for scale |
|---|---|---|---|
| 128 | 29 / 14 (2.0×) | 45 / 12 (3.7×) | 51 |
| 512 | 47 / 16 (3.0×) | 72 / 25 (2.8×) | 244 |
| 2,048 | 119 / 52 (2.3×) | 203 / 98 (2.1×) | 2,612 |
| 8,192 | 417 / 204 (2.0×) | 743 / 338 (2.2×) | 24,570 |
| 66,048 | 3,188 / 1,699 (1.9×) | 5,313 / 2,686 (2.0×) | 701,875 |
| 120,000 | 5,918 / 3,022 (2.0×) | 9,873 / 4,824 (2.0×) | 1,177,500 |

So at 120,000 bits one addition is 0.5% of a product: the gain is in sums of short numbers.

## 5. Reading decimal text

One small number costs about 800 instructions to read. That is 0.05% of typed Equation's work, 0.2% of heavy Equation's and less in Integration. Nothing waits for it.

## 6. Who writes these functions by hand today

- **`lcm`:** eight functions of their own: four in Equation (`periodic/complex.rs`, `systems/rur_check.rs`, `representation/log_zero.rs`, `representation/kernel_identity.rs`) and four in Integration (`nf_kron.rs`, `admission.rs`, `normalize/basis.rs`, `normalize/classify.rs`). At least five more places write the steps out.
- **Conversions:** 94 places cast to `u64` or `i64` first (43 in Equation, 47 in Integration, 2 each in Graphing and the printer).
- **`x = x ± y` or `x · y`:** about 200 places.
- **Powers of two:** 70 places write `BigInt::ONE.shl(k)`; Equation has its own `is_power_of_two`.
- **Random integers:** the primes crate has its own generator and asks for "a seeded random integer below a bound, if not built inside the crate".
- **Bit operations, other bases, hashing:** no user in the repository today.

## 7. The prototypes

The short cuts, full version, against BIGINT8's `src/`:

```diff
--- a/division.rs	2026-12-24 20:15:12.000000000 +0000
+++ b/division.rs	2026-12-24 20:52:49.107968839 +0000
@@ -23,9 +23,15 @@
         }
         if let (Some(x), Some(y)) = (self.small(), b.small()) {
             // i64::MIN / −1 overflows; everything else is exact in i64.
-            if let (Some(q), Some(r)) = (x.checked_div(y), x.checked_rem(y)) {
-                return Some((BigInt::from(q), BigInt::from(r)));
+            if y == 1 {
+                return Some((BigInt::from(x), BigInt::ZERO));
             }
+            if let Some(q) = x.checked_div(y) {
+                return Some((BigInt::from(q), BigInt::from(x - q * y)));
+            }
+        }
+        if b.is_one() {
+            return Some((self.clone(), BigInt::ZERO));
         }
         let (an, am) = self.parts();
         let (bn, bm) = b.parts();
--- a/gcd.rs	2026-12-24 20:15:12.000000000 +0000
+++ b/gcd.rs	2026-12-24 20:52:49.016180433 +0000
@@ -148,6 +148,12 @@
 impl BigInt {
     /// The non-negative greatest common divisor; `gcd(0, 0) = 0`.
     pub fn gcd(&self, other: &BigInt) -> BigInt {
+        if self.is_one() || other.is_one() {
+            return BigInt::ONE;
+        }
+        if let (Some(a), Some(b)) = (self.small(), other.small()) {
+            return BigInt::from(gcd_u64(a.unsigned_abs(), b.unsigned_abs()));
+        }
         if let (Some(a), Some(b)) = (self.abs().to_u64(), other.abs().to_u64()) {
             return BigInt::from(gcd_u64(a, b));
         }
--- a/ops.rs	2026-12-24 20:15:12.000000000 +0000
+++ b/ops.rs	2026-12-24 20:52:49.107723746 +0000
@@ -28,6 +28,12 @@
         {
             return BigInt::from(s);
         }
+        if other.is_zero() {
+            return self.clone();
+        }
+        if self.is_zero() {
+            return other.clone();
+        }
         let (an, am) = self.parts();
         let (bn, bm) = other.parts();
         add_signed(an, am.slice(), bn, bm.slice())
@@ -39,6 +45,12 @@
         {
             return BigInt::from(s);
         }
+        if other.is_zero() {
+            return self.clone();
+        }
+        if self.is_zero() {
+            return other.neg_ref();
+        }
         let (an, am) = self.parts();
         let (bn, bm) = other.parts();
         add_signed(an, am.slice(), !bn, bm.slice())
@@ -46,10 +58,17 @@
 
     fn mul_ref(&self, other: &BigInt) -> BigInt {
         if let (Some(a), Some(b)) = (self.small(), other.small())
-            && let Some(p) = a.checked_mul(b)
+            && let Some(p) = if a == i64::from(a as i32) && b == i64::from(b as i32) { Some(a * b) } else { a.checked_mul(b) }
         {
             return BigInt::from(p);
         }
+        match (self.small(), other.small()) {
+            (Some(1), _) => return other.clone(),
+            (_, Some(1)) => return self.clone(),
+            (Some(-1), _) => return other.neg_ref(),
+            (_, Some(-1)) => return self.neg_ref(),
+            _ => {}
+        }
         let (an, am) = self.parts();
         let (bn, bm) = other.parts();
         let mag = if core::ptr::eq(self, other) {
```

Adding in place, against the same:

```diff
--- a/ops.rs	2026-12-24 20:15:12.000000000 +0000
+++ b/ops.rs	2026-12-24 20:49:21.180197928 +0000
@@ -139,6 +139,61 @@
     }
 }
 
+impl BigInt {
+    /// `self + (−1)^flip · other` in `self`'s memory where it can.
+    fn add_into(mut self, other: &BigInt, flip: bool) -> BigInt {
+        if let Repr::Large { neg, mag } = &mut self.0 {
+            let (bn, bm) = other.parts();
+            let (bn, b) = (bn != flip, bm.slice());
+            if *neg == bn {
+                if mag.len() < b.len() {
+                    mag.resize(b.len(), 0);
+                }
+                let carry = nat::add::add_in_place(mag, b);
+                if carry != 0 {
+                    mag.push(carry);
+                }
+                return self;
+            }
+            if nat::cmp(mag, b) != Ordering::Less {
+                nat::add::sub_in_place(mag, b);
+                let neg = *neg;
+                return BigInt::from_parts(neg, core::mem::take(mag));
+            }
+        }
+        if flip { self.sub_ref(other) } else { self.add_ref(other) }
+    }
+}
+impl BigInt {
+    /// prototype: `self += o · 2^bits` for non-negative long numbers, no intermediate.
+    pub fn add_shifted(&mut self, o: &BigInt, bits: u64) {
+        let lb = u64::from(crate::limb::LIMB_BITS); let (w, k) = ((bits / lb) as usize, (bits % lb) as u32);
+        let (_, om) = o.parts(); let b = om.slice();
+        if let Repr::Large { mag, .. } = &mut self.0 {
+            let need = b.len() + w + 1; if mag.len() < need { mag.resize(need, 0); }
+            let mut spill = 0u64; let mut carry = 0u64;
+            let tail = &mut mag[w..];
+            for i in 0..tail.len() {
+                if i >= b.len() && spill == 0 && carry == 0 { break; }
+                let v = (if i < b.len() { crate::limb::to_u64(b[i]) << k } else { 0 }) | spill; spill = v >> 32;
+                let t = crate::limb::to_u64(tail[i]) + (v & 0xffff_ffff) + carry; tail[i] = crate::limb::low_digit(t); carry = t >> 32;
+            }
+            if carry != 0 { mag.push(1); } nat::trim(mag);
+        }
+    }
+}
+impl core::ops::AddAssign<&BigInt> for BigInt {
+    fn add_assign(&mut self, o: &BigInt) {
+        *self = core::mem::take(self).add_into(o, false);
+    }
+}
+impl core::ops::SubAssign<&BigInt> for BigInt {
+    fn sub_assign(&mut self, o: &BigInt) {
+        *self = core::mem::take(self).add_into(o, true);
+    }
+}
+
+const LB: usize = crate::limb::LIMB_BITS as usize;
 macro_rules! binary_op {
     ($trait:ident, $method:ident, $imp:ident) => {
         impl $trait<&BigInt> for &BigInt {
@@ -168,8 +223,16 @@
     };
 }
 
-binary_op!(Add, add, add_ref);
-binary_op!(Sub, sub, sub_ref);
+macro_rules! sum_op {
+    ($trait:ident, $method:ident, $imp:ident, $flip:literal) => {
+        impl $trait<&BigInt> for &BigInt { type Output = BigInt; fn $method(self, rhs: &BigInt) -> BigInt { self.$imp(rhs) } }
+        impl $trait<BigInt> for BigInt { type Output = BigInt; fn $method(self, rhs: BigInt) -> BigInt { self.add_into(&rhs, $flip) } }
+        impl $trait<&BigInt> for BigInt { type Output = BigInt; fn $method(self, rhs: &BigInt) -> BigInt { self.add_into(rhs, $flip) } }
+        impl $trait<BigInt> for &BigInt { type Output = BigInt; fn $method(self, rhs: BigInt) -> BigInt { if $flip { rhs.neg().add_into(self, false) } else { rhs.add_into(self, false) } } }
+    };
+}
+sum_op!(Add, add, add_ref, false);
+sum_op!(Sub, sub, sub_ref, true);
 binary_op!(Mul, mul, mul_ref);
 binary_op!(Div, div, div_trunc_ref);
 binary_op!(Rem, rem, rem_trunc_ref);
@@ -184,6 +247,9 @@
 impl Neg for BigInt {
     type Output = BigInt;
     fn neg(self) -> BigInt {
+        if let Repr::Large { neg, mag } = self.0 {
+            return if mag.len() * LB > 64 { BigInt(Repr::Large { neg: !neg, mag }) } else { BigInt::from_parts(!neg, mag) };
+        }
         self.neg_ref()
     }
 }
```

## 8. After the outside review

**The mix of sizes** among the gcds of two words where neither is 0 or 1, and among products of two short numbers:

| | Equation, typed | Equation, heavy | Integration, typed | Integration, heavy |
|---|---|---|---|---|
| Such gcds | 431,000 | 1,006,000 | 173,000 | 820,000 |
| … equal numbers | 7% | 3% | 33% | 25% |
| … sizes differ by 8 to 11 bits | 6% | 7% | 8% | 10% |
| … by 12 bits or more | 22% | 24% | 20% | 24% |
| Short products: both within 32 bits | 82.0% | 71.5% | 99.1% | 89.0% |
| … only the leading-zeros guard | 12.3% | 17.3% | 0.7% | 9.0% |
| … fits, but needs the helper | 0.29% | 0.44% | 0.01% | 0.20% |
| … too long for one word | 5.4% | 10.8% | 0.2% | 1.8% |

**One product of two short numbers,** nanoseconds in Chromium:

| Bits | `checked_mul` | 32-bit test | Leading-zeros guard |
|---|---|---|---|
| 20, 18 | 3.4 | 2.4 | 2.2 |
| 50, 10 | 3.2 | 4.9 | 2.2 |
| 32, 32 | 3.3 | 5.0 | 6.0 |

The gcd table and the results on real problems are in `gemini-review-check.md`.

**The final prototype,** against `main` at `4d3fd6c2`:

```diff
--- a/rezanova-bigint/src/division.rs
+++ b/rezanova-bigint/src/division.rs
@@ -23,9 +23,15 @@
         }
         if let (Some(x), Some(y)) = (self.small(), b.small()) {
             // i64::MIN / −1 overflows; everything else is exact in i64.
-            if let (Some(q), Some(r)) = (x.checked_div(y), x.checked_rem(y)) {
-                return Some((BigInt::from(q), BigInt::from(r)));
+            if y == 1 {
+                return Some((BigInt::from(x), BigInt::ZERO));
             }
+            if let Some(q) = x.checked_div(y) {
+                return Some((BigInt::from(q), BigInt::from(x - q * y)));
+            }
+        }
+        if b.is_one() {
+            return Some((self.clone(), BigInt::ZERO));
         }
         let (an, am) = self.parts();
         let (bn, bm) = b.parts();
--- a/rezanova-bigint/src/gcd.rs
+++ b/rezanova-bigint/src/gcd.rs
@@ -19,24 +19,29 @@
 use crate::repr::BigInt;
 
 /// Binary GCD of two words.
-pub(crate) fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
-    if a == 0 {
-        return b;
-    }
-    if b == 0 {
-        return a;
+pub(crate) fn gcd_u64(a: u64, b: u64) -> u64 {
+    let (mut u, mut v) = if a >= b { (a, b) } else { (b, a) };
+    if v <= 1 {
+        return if v == 0 { u } else { 1 };
+    }
+    // One division first when the sizes differ much: the steps below would strip that difference bit by bit.
+    if u >> 8 >= v {
+        (u, v) = (v, u % v);
+        if v == 0 {
+            return u;
+        }
     }
-    let shift = (a | b).trailing_zeros();
-    a >>= a.trailing_zeros();
+    let shift = (u | v).trailing_zeros();
+    u >>= u.trailing_zeros();
+    v >>= v.trailing_zeros();
     loop {
-        b >>= b.trailing_zeros();
-        if a > b {
-            core::mem::swap(&mut a, &mut b);
-        }
-        b -= a;
-        if b == 0 {
-            return a << shift;
-        }
+        let d = u.wrapping_sub(v);
+        if d == 0 {
+            return u << shift;
+        }
+        let less = u < v;
+        v = if less { u } else { v };
+        u = (if less { d.wrapping_neg() } else { d }) >> d.trailing_zeros();
     }
 }
 
@@ -148,6 +153,12 @@
 impl BigInt {
     /// The non-negative greatest common divisor; `gcd(0, 0) = 0`.
     pub fn gcd(&self, other: &BigInt) -> BigInt {
+        if self.is_one() || other.is_one() {
+            return BigInt::ONE;
+        }
+        if let (Some(a), Some(b)) = (self.small(), other.small()) {
+            return BigInt::from(gcd_u64(a.unsigned_abs(), b.unsigned_abs()));
+        }
         if let (Some(a), Some(b)) = (self.abs().to_u64(), other.abs().to_u64()) {
             return BigInt::from(gcd_u64(a, b));
         }
--- a/rezanova-bigint/src/ops.rs
+++ b/rezanova-bigint/src/ops.rs
@@ -28,6 +28,12 @@
         {
             return BigInt::from(s);
         }
+        if other.is_zero() {
+            return self.clone();
+        }
+        if self.is_zero() {
+            return other.clone();
+        }
         let (an, am) = self.parts();
         let (bn, bm) = other.parts();
         add_signed(an, am.slice(), bn, bm.slice())
@@ -39,6 +45,12 @@
         {
             return BigInt::from(s);
         }
+        if other.is_zero() {
+            return self.clone();
+        }
+        if self.is_zero() {
+            return other.neg_ref();
+        }
         let (an, am) = self.parts();
         let (bn, bm) = other.parts();
         add_signed(an, am.slice(), !bn, bm.slice())
@@ -46,10 +58,17 @@
 
     fn mul_ref(&self, other: &BigInt) -> BigInt {
         if let (Some(a), Some(b)) = (self.small(), other.small())
-            && let Some(p) = a.checked_mul(b)
+            && let Some(p) = if a.unsigned_abs().leading_zeros() + b.unsigned_abs().leading_zeros() >= 65 { Some(a * b) } else { a.checked_mul(b) }
         {
             return BigInt::from(p);
         }
+        match (self.small(), other.small()) {
+            (Some(1), _) => return other.clone(),
+            (_, Some(1)) => return self.clone(),
+            (Some(-1), _) => return other.neg_ref(),
+            (_, Some(-1)) => return self.neg_ref(),
+            _ => {}
+        }
         let (an, am) = self.parts();
         let (bn, bm) = other.parts();
         let mag = if core::ptr::eq(self, other) {
--- a/rezanova-equation/src/core/algebra/rational.rs
+++ b/rezanova-equation/src/core/algebra/rational.rs
@@ -89,6 +89,14 @@
 /// `a + b`.
 #[cfg_attr(feature = "profile", track_caller)]
 pub fn r_add(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
+    if a.den.is_one()
+        && b.den.is_one()
+        && let (Some(x), Some(y)) = (a.num.to_i64(), b.num.to_i64())
+        && let Some(n) = x.checked_add(y)
+        && ctx.bundle(9, 5)
+    {
+        return Ok(Rational::integer(BigInt::from(n)));
+    }
     ctx.tick(2)?;
     if a.den == b.den {
         let n = iadd(ctx, &a.num, &b.num)?;
@@ -111,6 +119,16 @@
 /// `a · b`, cross-cancelling before multiplying.
 #[cfg_attr(feature = "profile", track_caller)]
 pub fn r_multiply(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
+    if a.den.is_one()
+        && b.den.is_one()
+        && let (Some(x), Some(y)) = (a.num.to_i64(), b.num.to_i64())
+        && x != 0
+        && y != 0
+        && let Some(n) = x.checked_mul(y)
+        && ctx.bundle(19, 20)
+    {
+        return Ok(Rational::integer(BigInt::from(n)));
+    }
     ctx.tick(2)?;
     if a.num.is_zero() || b.num.is_zero() {
         return rational(ctx, BigInt::ZERO, BigInt::ONE);
--- a/rezanova-equation/src/core/execution.rs
+++ b/rezanova-equation/src/core/execution.rs
@@ -216,6 +216,17 @@
         Ok(())
     }
 
+    /// Takes `work` and `allocation` at once when both budgets cover them; otherwise nothing, and the answer is `false`.
+    #[inline]
+    pub fn bundle(&mut self, work: u64, allocation: u64) -> bool {
+        let ok = self.stopped.is_none() && work <= self.work_budget - self.work && allocation <= self.allocation_budget - self.allocation;
+        if ok {
+            self.work += work;
+            self.allocation += allocation;
+        }
+        ok
+    }
+
     /// Charges an integer operation from the cost model, before it runs.
     #[inline]
     #[cfg_attr(feature = "profile", track_caller)]
--- a/rezanova-integration/src/execution.rs
+++ b/rezanova-integration/src/execution.rs
@@ -202,6 +202,17 @@
         Ok(())
     }
 
+    /// Takes `work` and `allocation` at once when both budgets cover them; otherwise nothing, and the answer is `false`.
+    #[inline]
+    pub fn bundle(&mut self, work: u64, allocation: u64) -> bool {
+        let ok = self.stopped.is_none() && work <= self.limits.work - self.used.work && allocation <= self.limits.allocation - self.used.allocation;
+        if ok {
+            self.used.work += work;
+            self.used.allocation += allocation;
+        }
+        ok
+    }
+
     /// Charges an integer operation's cost: its work, and its result size as allocation.
     pub fn charge(&mut self, cost: Cost) -> Res<()> {
         self.tick(cost.work)?;
--- a/rezanova-integration/src/rational.rs
+++ b/rezanova-integration/src/rational.rs
@@ -105,6 +105,16 @@
     /// all that n shares with the denominator is h = gcd(n, g), which is divided out. When n = 0 the denominators are equal,
     /// and the result is 0/1.
     pub fn add(&self, ctx: &mut Ctx, b: &Rational) -> Res<Rational> {
+        if self.den.is_one()
+            && b.den.is_one()
+            && let (Some(x), Some(y)) = (self.num.to_i64(), b.num.to_i64())
+            && let Some(n) = x.checked_add(y)
+        {
+            let zeros = u64::from(x == 0) + u64::from(y == 0);
+            if ctx.bundle(23 - zeros, 25 - 2 * zeros) {
+                return Ok(Rational::integer(BigInt::from(n)));
+            }
+        }
         let g = igcd(ctx, &self.den, &b.den)?;
         let ad = iexact(ctx, &self.den, &g)?;
         let bd = iexact(ctx, &b.den, &g)?;
@@ -132,6 +142,14 @@
             ctx.tick(1)?;
             return Ok(Rational::zero());
         }
+        if self.den.is_one()
+            && b.den.is_one()
+            && let (Some(x), Some(y)) = (self.num.to_i64(), b.num.to_i64())
+            && let Some(n) = x.checked_mul(y)
+            && ctx.bundle(19, 21)
+        {
+            return Ok(Rational::integer(BigInt::from(n)));
+        }
         let g = igcd(ctx, &self.num, &b.den)?;
         let h = igcd(ctx, &b.num, &self.den)?;
         let (an, bn) = (iexact(ctx, &self.num, &g)?, iexact(ctx, &b.num, &h)?);
```
