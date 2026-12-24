# Request to the bigint session: small functions reworded, so that the proof tool can read them

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Date: 2026-12-24. **Draft, not sent yet.** The owner decided it the same day ("Reword, prove in N1"): the bigint session makes the change and measures its speed, and the numerics session proves the result before gate N1 closes.

## 1. Why

Aeneas cannot read a few small functions that every `BigInt` operation passes through:

| Today | Why not | Reworded |
|---|---|---|
| `while v.last() == Some(&0) { v.pop(); }` in `trim` | a borrow inside a borrow | count down by index, then `resize` |
| `Mag` with `large: Option<&[Limb]>` | the same | a flag and a slice |
| `cmp` with `then_with` and a closure | no model | lengths first, then digits by index |
| `last()`, `pop()`, `from_ref`, `iter().any()` | no model | by index |
| `unsigned_abs`, `trailing_zeros`, `checked_shl`, `checked_shr` | no model | `wrapping_sub`, `leading_zeros`, two half shifts |

With the change below, the tool reads `bit_len`, `trailing_zeros`, `signum`, `shl`, `shr_floor`, `cmp`, `+` and `-` of `BigInt`, down to the digits, with no unknown part. `rezanova-bigint`'s own unit tests pass on the reworded copy (39 with 64-bit digits, 40 with 32-bit digits). **Its integration tests and its speed were not checked.**

Another wording is just as good if the tool reads it. The numerics session can test one within minutes.

## 2. The change

```diff
--- a/crates/rezanova-bigint/src/nat/mod.rs
+++ b/crates/rezanova-bigint/src/nat/mod.rs
@@ -37,7 +37,9 @@
 #[inline]
 pub fn trim(v: &mut Vec<Limb>) {
-    while v.last() == Some(&0) {
-        v.pop();
+    let mut n = v.len();
+    while n > 0 && v[n - 1] == 0 {
+        n -= 1;
     }
+    v.resize(n, 0);
 }
 
@@ -54,14 +56,15 @@
 /// Compares two normalized magnitudes.
 pub fn cmp(a: &[Limb], b: &[Limb]) -> Ordering {
-    debug_assert!(a.last() != Some(&0) && b.last() != Some(&0));
-    a.len().cmp(&b.len()).then_with(|| {
-        for i in (0..a.len()).rev() {
-            match a[i].cmp(&b[i]) {
-                Ordering::Equal => continue,
-                other => return other,
-            }
+    if a.len() != b.len() {
+        return a.len().cmp(&b.len());
+    }
+    let mut i = a.len();
+    while i > 0 {
+        i -= 1;
+        if a[i] != b[i] {
+            return a[i].cmp(&b[i]);
         }
-        Ordering::Equal
-    })
+    }
+    Ordering::Equal
 }
 
@@ -69,11 +72,9 @@
 #[inline]
 pub fn bit_len(a: &[Limb]) -> u64 {
-    match a.last() {
-        None => 0,
-        Some(&top) => {
-            (a.len() as u64 - 1) * u64::from(crate::limb::LIMB_BITS)
-                + u64::from(crate::limb::LIMB_BITS - top.leading_zeros())
-        }
+    if a.is_empty() {
+        return 0;
     }
+    let n = a.len() - 1;
+    n as u64 * u64::from(crate::limb::LIMB_BITS) + u64::from(crate::limb::LIMB_BITS - a[n].leading_zeros())
 }
 
@@ -82,5 +83,5 @@
     for (i, &d) in a.iter().enumerate() {
         if d != 0 {
-            return i as u64 * u64::from(crate::limb::LIMB_BITS) + u64::from(d.trailing_zeros());
+            return i as u64 * u64::from(crate::limb::LIMB_BITS) + u64::from(crate::limb::LIMB_BITS - 1 - (d & (0 as crate::limb::Limb).wrapping_sub(d)).leading_zeros());
         }
     }
--- a/crates/rezanova-bigint/src/nat/shift.rs
+++ b/crates/rezanova-bigint/src/nat/shift.rs
@@ -62,6 +62,11 @@
     let digits = (bits / u64::from(LIMB_BITS)) as usize;
     let s = (bits % u64::from(LIMB_BITS)) as u32;
-    if a[..digits.min(a.len())].iter().any(|&d| d != 0) {
-        return true;
+    let whole = if digits < a.len() { digits } else { a.len() };
+    let mut i = 0;
+    while i < whole {
+        if a[i] != 0 {
+            return true;
+        }
+        i += 1;
     }
     digits < a.len() && s > 0 && a[digits] & ((1 << s) - 1) != 0
--- a/crates/rezanova-bigint/src/nat/add.rs
+++ b/crates/rezanova-bigint/src/nat/add.rs
@@ -27,5 +27,5 @@
 /// `a − b` for `a ≥ b`.
 pub fn sub(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
-    debug_assert!(super::cmp(a, b) != core::cmp::Ordering::Less);
+    debug_assert!(!matches!(super::cmp(a, b), core::cmp::Ordering::Less));
     let mut out = Vec::with_capacity(a.len());
     let mut borrow = 0;
@@ -57,4 +57,4 @@
 /// `a + d` for a single digit.
 pub fn add_limb(a: &[Limb], d: Limb) -> Vec<Limb> {
-    add(a, if d == 0 { &[] } else { core::slice::from_ref(&d) })
+    if d == 0 { add(a, &[]) } else { add(a, &[d]) }
 }
--- a/crates/rezanova-bigint/src/repr.rs
+++ b/crates/rezanova-bigint/src/repr.rs
@@ -28,5 +28,6 @@
     inline: [Limb; 2],
     len: usize,
-    large: Option<&'a [Limb]>,
+    is_large: bool,
+    large: &'a [Limb],
 }
 
@@ -34,7 +35,8 @@
     #[inline]
     pub(crate) fn slice(&self) -> &[Limb] {
-        match self.large {
-            Some(s) => s,
-            None => &self.inline[..self.len],
+        if self.is_large {
+            self.large
+        } else {
+            &self.inline[..self.len]
         }
     }
@@ -49,5 +51,5 @@
     while x != 0 {
         out[len] = crate::limb::low_digit(x);
-        x = x.checked_shr(LIMB_BITS).unwrap_or(0);
+        x = (x >> (LIMB_BITS / 2)) >> (LIMB_BITS / 2);
         len += 1;
     }
@@ -55,4 +57,10 @@
 }
 
+/// `|v|`.
+#[inline]
+pub(crate) fn abs_word(v: i64) -> u64 {
+    if v < 0 { 0u64.wrapping_sub(v as u64) } else { v as u64 }
+}
+
 /// The value of a magnitude of at most 64 bits.
 #[inline]
@@ -63,5 +71,5 @@
     let mut v: u64 = 0;
     for &d in mag.iter().rev() {
-        v = v.checked_shl(LIMB_BITS).unwrap_or(0) | crate::limb::to_u64(d);
+        v = ((v << (LIMB_BITS / 2)) << (LIMB_BITS / 2)) | crate::limb::to_u64(d);
     }
     Some(v)
@@ -94,5 +102,5 @@
         match &self.0 {
             Repr::Small(v) => {
-                let (inline, len) = u64_digits(v.unsigned_abs());
+                let (inline, len) = u64_digits(abs_word(*v));
                 (
                     *v < 0,
@@ -100,5 +108,6 @@
                         inline,
                         len,
-                        large: None,
+                        is_large: false,
+                        large: &[],
                     },
                 )
@@ -109,5 +118,6 @@
                     inline: [0; 2],
                     len: 0,
-                    large: Some(mag),
+                    is_large: true,
+                    large: mag,
                 },
             ),
@@ -174,5 +184,5 @@
     pub fn bit_len(&self) -> u64 {
         match &self.0 {
-            Repr::Small(v) => u64::from(64 - v.unsigned_abs().leading_zeros()),
+            Repr::Small(v) => u64::from(64 - abs_word(*v).leading_zeros()),
             Repr::Large { mag, .. } => nat::bit_len(mag),
         }
@@ -183,5 +193,8 @@
         match &self.0 {
             Repr::Small(0) => None,
-            Repr::Small(v) => Some(u64::from(v.trailing_zeros())),
+            Repr::Small(v) => {
+                let x = abs_word(*v);
+                Some(u64::from(63 - (x & 0u64.wrapping_sub(x)).leading_zeros()))
+            }
             Repr::Large { mag, .. } => Some(nat::trailing_zeros(mag)),
         }
```

## 3. A defect found on the way: very large shifts in WebAssembly

`nat::shift::shl` computes `(bits / LIMB_BITS) as usize`. In WebAssembly `usize` has 32 bits, so from 2^37 bits the number of digits is cut off without a word:

| Shift in WebAssembly | Bit length of the result | Right answer |
|---|---|---|
| `1.shl(2^30)` | 1,073,741,825 | the same |
| `1.shl(2^36)` | stops (out of memory) | 68,719,476,737 |
| `1.shl(2^37)` | **1** | 137,438,953,473 |
| `1.shl(2^40)` | **1** | 1,099,511,627,777 |

A native build is not affected. `low_bits_nonzero` has the same cast; `shr` compares in `u64` first and is right. No page is known to shift that far; nobody has searched for one. The numerics crate stays below 2^32 bits by its own range check. Its proof of `shl` will therefore state the condition "the result fits in memory"; a fix that stops instead of answering wrongly would let the theorem say more.
