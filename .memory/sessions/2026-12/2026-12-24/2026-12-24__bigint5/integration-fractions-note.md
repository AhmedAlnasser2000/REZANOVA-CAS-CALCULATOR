# Note for the Integration session: two unneeded GCDs in fraction arithmetic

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

From the bigint session, 2026-12-24. **Done:** the owner asked the bigint session to make the change itself, in its next pull request and not in one of its own. The final version differs from the prototype below in two ways: `inverse` skips its GCD too, and the special case for zero is gone. A sum of 0 has equal denominators, so it comes out as 0/1 by itself; the bullet "Zero" below was wrong. Measured again on top of CORE-ALLOC1: heavy problems 1.20×, typed ones 1.07×.

**What:** in `crates/rezanova-integration/src/rational.rs`, `add` and `mul` cancel common factors first, then pass the result to `Rational::new`, which computes one more full-size GCD. That GCD is always 1.

**Why it is always 1** (Knuth, TAOCP vol. 2, §4.5.1), for reduced inputs a = n₁/d₁ and b = n₂/d₂:
- **`mul`:** with g = gcd(n₁, d₂) and h = gcd(n₂, d₁), the result is (n₁/g · n₂/h) / (d₁/h · d₂/g). Each numerator factor shares nothing with either denominator factor.
- **`add`:** with g = gcd(d₁, d₂), n = n₁·d₂/g + n₂·d₁/g and h = gcd(n, g), the result (n/h) / (d₁/g · d₂/h) is already reduced.
- **Zero:** when the sum is 0, the denominator still has to become 1, so that case keeps `Rational::new`.

**Measured on six heavy recorded problems:** those two calls took 14–34% of the time, and the GCD was 1 in 100% of them.

**Prototype** (below, about 15 lines): build the result directly and charge the work budget exactly as `Rational::new` does. On the 298 successful page problems, old and new modules alternating in Chromium 159:

| | Time gain |
|---|---|
| All 298 | 1.24× |
| The 86 heavy ones (`seeded…`) | 1.33×; the slowest five 1.2–1.6× |
| The other 212 | 1.09× |

All 298 responses were byte-identical. On the patched copy, `rezanova-integration`'s 441 unit tests and its 3 `records` suites pass natively with 64-bit digits, with a debug check that every skipped GCD really is 1.

**To check in your session:**
- the vector suites, 32-bit digits, and both WebAssembly builds;
- whether `inverse` can skip its GCD too: a reduced fraction stays reduced when turned over, so only the sign needs moving. Not measured;
- the `debug_assert!` in the prototype recomputes the GCD in debug builds only.

**Equation, not measured:** `r_add` in `crates/rezanova-equation/src/core/algebra/rational.rs` multiplies fully and then reduces, unless the denominators are equal. The same method might help there, but it would change what the work budget is charged, so that is for the Equation session.

## The prototype

```diff
--- a/crates/rezanova-integration/src/rational.rs
+++ b/crates/rezanova-integration/src/rational.rs
@@ -61,6 +61,17 @@
         })
     }
 
+    /// `n / d` for `n`, `d > 0` already coprime, charged exactly as [`Rational::new`] charges them. `0 / d` is zero.
+    fn coprime(ctx: &mut Ctx, n: BigInt, d: BigInt) -> Res<Rational> {
+        if n.is_zero() {
+            return Rational::new(ctx, &n, &d);
+        }
+        ctx.allocate(2)?;
+        ctx.charge(rezanova_bigint::cost::gcd(&n, &d))?;
+        debug_assert!(d.is_positive() && n.gcd(&d).is_one());
+        Ok(Rational { num: n, den: d })
+    }
+
     /// The numerator (sign carrier).
     pub fn numerator(&self) -> &BigInt {
         &self.num
@@ -102,7 +113,7 @@
         let bh = iexact(ctx, &b.den, &h)?;
         let d = imul(ctx, &ad, &bh)?;
         let nh = iexact(ctx, &n, &h)?;
-        Rational::new(ctx, &nh, &d)
+        Rational::coprime(ctx, nh, d)
     }
 
     /// `a − b`.
@@ -123,7 +134,7 @@
         let (ad, bd) = (iexact(ctx, &self.den, &h)?, iexact(ctx, &b.den, &g)?);
         let n = imul(ctx, &an, &bn)?;
         let d = imul(ctx, &ad, &bd)?;
-        Rational::new(ctx, &n, &d)
+        Rational::coprime(ctx, n, d)
     }
 
     /// `1 / a`; fails for zero.
```
