-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The two kinds of memory for a long sum (`crates/rezanova-numerics/src/window.rs`), `Narrow` on bigint's `Fixed` and `Wide` on
`BigInt`, hold the same number: the sum of the exact products, each cut toward zero to a multiple of 2^low. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
import Proofs.Read
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Dyadics

set_option maxRecDepth 8192

namespace Windows

/-- m·2^e in units of 2^low, cut toward zero. -/
def cutTo (m e low : ℤ) : ℤ := if low ≤ e then m * 2^(e - low).toNat else Int.tdiv m (2^(low - e).toNat)

/-- What a window asks of a product: two factors that are not 0 and not too long, and a top above the window's end, but not by
more than the window holds. -/
structure Fits (a b : Num) (low : ℤ) (longest cap : ℕ) : Prop where
  left : a.m ≠ 0
  right : b.m ≠ 0
  leftBits : bits a.m ≤ longest
  rightBits : bits b.m ≤ longest
  above : low < a.e + bits a.m + (b.e + bits b.m)
  below : a.e + bits a.m + (b.e + bits b.m) ≤ low + cap

variable (H : Facts ops)

/-- What a kind of window promises: it holds a number `s` of at most `cap` bits. -/
structure Law {W : Type} (I : window.Window W) (longest cap : ℕ) where
  Holds : W → ℤ → Prop
  empty : I.empty ⦃ w => Holds w 0 ⦄
  add : ∀ {w s a b} {low : I64}, Holds w s → bits s ≤ cap → Good H a → Good H b → Fits (num H a) (num H b) low.val longest cap →
    I.add w a b low ⦃ r => (r.1 = true ↔ (num H a).e + (num H b).e < low.val) ∧
      Holds r.2 (s + cutTo ((num H a).m * (num H b).m) ((num H a).e + (num H b).e) low.val) ⦄
  total : ∀ {w s}, Holds w s → bits s ≤ cap → I.total w ⦃ r => H.fine r ∧ H.val r = s ⦄

/-! ### Cutting -/

theorem odd_mul {x y : ℤ} (hx : x % 2 = 1) (hy : y % 2 = 1) : (x * y) % 2 = 1 := by rw [Int.mul_emod, hx, hy]; rfl

theorem odd_not_dvd {m : ℤ} (h : m % 2 = 1) {k : ℕ} (hk : 0 < k) : ¬ (2:ℤ)^k ∣ m := by
  intro hd
  have h2 : (2:ℤ) ∣ m := (dvd_pow_self 2 hk.ne').trans hd
  omega

/-- Rounding down, and one more for a negative number that does not divide. -/
theorem tdiv_floor {m : ℤ} {k : ℕ} (h : ¬ (2:ℤ)^k ∣ m) : Int.tdiv m (2^k) = if m < 0 then m / 2^k + 1 else m / 2^k := by
  rw [Int.tdiv_eq_ediv]
  have hs : (2^k : ℤ).sign = 1 := Int.sign_eq_one_of_pos (by positivity)
  by_cases h0 : m < 0
  · rw [ite_eq_left h0, ite_eq_right (by simp [not_le.mpr h0, h]), hs]
  · rw [ite_eq_right h0, ite_eq_left (Or.inl (not_lt.mp h0)), add_zero]

theorem abs_tdiv (m : ℤ) (k : ℕ) : (Int.tdiv m (2^k)).natAbs = m.natAbs / 2^k := by
  rw [Int.natAbs_tdiv, Int.natAbs_pow]; rfl

theorem bits_floor_le (z : ℤ) (k : ℕ) : bits (z / 2^k) ≤ bits z :=
  bits_le.mpr (lt_of_le_of_lt (Int.natAbs_ediv_le_natAbs z (2^k)) (lt_two_pow_bits z))

/-- What is cut has the sign of the number. -/
theorem cutTo_sign (m e low : ℤ) : cutTo m e low = if m < 0 then -|cutTo m e low| else |cutTo m e low| := by
  have hpos : ∀ x : ℤ, 0 ≤ x → 0 ≤ cutTo x e low := by
    intro x hx; unfold cutTo
    split
    · positivity
    · exact Int.tdiv_nonneg hx (by positivity)
  have hneg : cutTo (-m) e low = -cutTo m e low := by
    unfold cutTo; split
    · ring
    · rw [Int.neg_tdiv]
  split
  · next h =>
    have := hpos (-m) (by omega)
    rw [hneg] at this
    rw [abs_of_nonpos (by omega), neg_neg]
  · next h => rw [abs_of_nonneg (hpos m (by omega))]

theorem cutTo_abs (m e low : ℤ) : |cutTo m e low| = ((if low ≤ e then m.natAbs * 2^(e - low).toNat else m.natAbs / 2^(low - e).toNat : ℕ) : ℤ) := by
  unfold cutTo; split
  · rw [Int.abs_eq_natAbs, Int.natAbs_mul, Int.natAbs_pow]; rfl
  · rw [Int.abs_eq_natAbs, abs_tdiv]

/-! ### In a `BigInt` -/

theorem add_big_spec {x y : Big} (hx : H.fine x) (hy : H.fine y) (bx : bits (H.val x) ≤ 2^30) (hb : bits (H.val y) ≤ 2^30) :
    Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add x y ⦃ z => H.fine z ∧ H.val z = H.val x + H.val y ⦄ := by
  obtain ⟨(z : Big), h1, h2, h3⟩ := H.add hx hy bx hb
  rw [show Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add x y = ok z from h1, WP.spec_ok]; exact ⟨h2, h3⟩

/-- **`Wide`** keeps the law: sums of up to 2^29 bits. -/
def wide : Law H window.Wide.Insts.Rezanova_numericsWindowWindow (2^28) (2^29) where
  Holds w s := H.fine w.sum ∧ H.val w.sum = s
  empty := by
    show window.Wide.Insts.Rezanova_numericsWindowWindow.empty ⦃ _ ⦄
    unfold window.Wide.Insts.Rezanova_numericsWindowWindow.empty
    obtain ⟨(z : Big), h1, h2, h3⟩ := H.zero
    rw [show rezanova_bigint.repr.BigInt.ZERO = ok z from h1, bind_ok, WP.spec_ok]; exact ⟨h2, h3⟩
  add := by
    intro w s a b low ⟨hw, hs⟩ bs ha hb hf
    show window.Wide.Insts.Rezanova_numericsWindowWindow.add w a b low ⦃ _ ⦄
    unfold window.Wide.Insts.Rezanova_numericsWindowWindow.add dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
    obtain ⟨a0, b0, la, lb, h1, h2⟩ := hf
    change H.val a.mant ≠ 0 at a0; change H.val b.mant ≠ 0 at b0
    change bits (H.val a.mant) ≤ _ at la; change bits (H.val b.mant) ≤ _ at lb
    change low.val < a.exp.val + bits (H.val a.mant) + (b.exp.val + bits (H.val b.mant)) at h1
    change a.exp.val + bits (H.val a.mant) + (b.exp.val + bits (H.val b.mant)) ≤ low.val + _ at h2
    have ea := ha.exp_lt; have eb := hb.exp_lt
    have hodd := odd_mul (ha.odd a0) (hb.odd b0)
    show _ ⦃ (r : Bool × window.Wide) => (r.1 = true ↔ a.exp.val + b.exp.val < low.val) ∧ H.fine r.2.sum ∧ H.val r.2.sum = s + cutTo (H.val a.mant * H.val b.mant) (a.exp.val + b.exp.val) low.val ⦄
    simp only [bind_ok]
    step with (mul_big_spec H ha.fine hb.fine (by omega)) as ⟨p, hp, hpv⟩
    step as ⟨e, he⟩
    have hbp := bits_mul_le (H.val a.mant) (H.val b.mant)
    rw [← hpv] at hbp hodd ⊢
    split
    · next h =>
      have h : low.val ≤ e.val := (IScalar.le_equiv _ _).mp h
      step as ⟨d, hd⟩
      have hc := cast_down (k := d) (by omega)
      simp only [lift, bind_ok]
      step with (shl_spec H hp (k := IScalar.hcast .U64 d) (by omega)) as ⟨t, ht, htv⟩
      have hbt : bits (H.val t) ≤ 2^30 := by
        rw [htv]
        by_cases p0 : H.val p = 0
        · rw [p0, zero_mul, bits_zero]; omega
        · rw [bits_shift p0]; omega
      step with (add_big_spec H hw ht (by rw [hs]; omega) hbt) as ⟨u, hu, huv⟩
      refine ⟨by simp only [Bool.false_eq_true, false_iff]; omega, hu, ?_⟩
      unfold cutTo
      rw [huv, hs, htv, ite_eq_left (by omega), show (IScalar.hcast .U64 d).val = (a.exp.val + b.exp.val - low.val).toNat by omega]
    · next h =>
      have h : ¬ low.val ≤ e.val := fun h' => h ((IScalar.le_equiv _ _).mpr h')
      step as ⟨d, hd⟩
      have hc := cast_down (k := d) (by omega)
      simp only [lift, bind_ok]
      set k := IScalar.hcast .U64 d
      obtain ⟨(f : Big), hf1, hf2, hf3⟩ := H.shr_floor k hp
      rw [show rezanova_bigint.ops.BigInt.shr_floor p k = ok f from hf1, bind_ok]
      obtain ⟨g, hg1, hg2⟩ := H.signum hp
      rw [show rezanova_bigint.repr.BigInt.signum p = ok g from hg1, bind_ok]
      have hdv := odd_not_dvd hodd (k := k.val) (by omega)
      have hcut : cutTo (H.val p) (a.exp.val + b.exp.val) low.val = if H.val p < 0 then H.val p / 2^k.val + 1 else H.val p / 2^k.val := by
        unfold cutTo
        rw [ite_eq_right (by omega), show (low.val - (a.exp.val + b.exp.val)).toNat = k.val by omega, tdiv_floor hdv]
      have hbf : bits (H.val f) ≤ 2^29 := by have := bits_floor_le (H.val p) k.val; rw [hf3]; omega
      have hneg : g < 0#i32 ↔ H.val p < 0 := by
        rw [show (g < 0#i32) ↔ g.val < 0 from IScalar.lt_equiv _ _, hg2, Int.sign_neg_iff]
      have hpart : (if g < 0#i32 then do
            let bi2 ← rezanova_bigint.repr.BigInt.ONE
            Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add f bi2
          else ok f : Result Big) ⦃ t => H.fine t ∧ H.val t = cutTo (H.val p) (a.exp.val + b.exp.val) low.val ∧ bits (H.val t) ≤ 2^30 ⦄ := by
        rw [hcut]
        by_cases hn : H.val p < 0
        · rw [ite_eq_left (hneg.mpr hn), ite_eq_left hn]
          obtain ⟨(o : Big), h1, h2, h3⟩ := H.one
          rw [show rezanova_bigint.repr.BigInt.ONE = ok o from h1, bind_ok]
          have b1 : bits (H.val o) = 1 := by rw [h3]; decide
          step with (add_big_spec H hf2 h2 (by omega) (by omega)) as ⟨t, ht, htv⟩
          have := bits_add_le (a := H.val f) (b := H.val o) (n := bits (H.val f) + 1) (by omega) (by omega)
          exact ⟨ht, by rw [htv, hf3, h3], by rw [htv]; omega⟩
        · rw [ite_eq_right (mt hneg.mp hn), ite_eq_right hn, WP.spec_ok]
          exact ⟨hf2, hf3, by omega⟩
      step with hpart as ⟨t, ht, htv, hbt⟩
      step with (add_big_spec H hw ht (by rw [hs]; omega) hbt) as ⟨u, hu, huv⟩
      exact ⟨by simp only [true_iff]; omega, hu, by rw [huv, hs, htv]⟩
  total := by
    intro w s ⟨hw, hs⟩ _
    show window.Wide.Insts.Rezanova_numericsWindowWindow.total w ⦃ _ ⦄
    unfold window.Wide.Insts.Rezanova_numericsWindowWindow.total
    rw [show rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone w.sum = ok w.sum from H.clone hw, WP.spec_ok]
    exact ⟨hw, hs⟩

/-! ### In a `Fixed` -/

/-- A small number is known by what it is modulo 2^n. -/
theorem signed_of {D n : ℕ} {s : ℤ} (hD : 0 < D) (hn : n < 2^(32 * D)) (h : (n : ℤ) ≡ s [ZMOD 2^(32 * D)]) (hs : bits s ≤ 32 * D - 1) : signed D n = s := by
  have hp : (2:ℤ)^(32 * D) = 2 * 2^(32 * D - 1) := by rw [← pow_succ']; congr 1; omega
  have hq : (0:ℤ) < 2^(32 * D - 1) := by positivity
  have h1 : |s| < 2^(32 * D - 1) := by
    have := bits_le.mp hs
    rw [Int.abs_eq_natAbs]; exact_mod_cast this
  obtain ⟨h2, h3⟩ := abs_lt.mp h1
  have hn' : (n : ℤ) < 2^(32 * D) := by exact_mod_cast hn
  obtain ⟨c, hc⟩ := Int.modEq_iff_dvd.mp h
  rw [hp] at hc hn'
  unfold signed
  split
  · next g =>
    have g : 2 * (n : ℤ) < 2 * 2^(32 * D - 1) := by rw [← hp]; exact_mod_cast g
    have c0 : c = 0 := by
      rcases lt_trichotomy c 0 with hc0 | hc0 | hc0
      · have : 2 * (2:ℤ)^(32 * D - 1) * c ≤ 2 * 2^(32 * D - 1) * (-1) := mul_le_mul_of_nonneg_left (by omega) (by positivity)
        have : (0:ℤ) ≤ n := by positivity
        linarith
      · exact hc0
      · have : 2 * (2:ℤ)^(32 * D - 1) * 1 ≤ 2 * 2^(32 * D - 1) * c := mul_le_mul_of_nonneg_left (by omega) (by positivity)
        linarith
    rw [c0, mul_zero] at hc; linarith
  · next g =>
    have g : 2 * (2:ℤ)^(32 * D - 1) ≤ 2 * n := by rw [← hp]; exact_mod_cast not_lt.mp g
    have c1 : c = -1 := by
      rcases lt_trichotomy c (-1) with hc0 | hc0 | hc0
      · have : 2 * (2:ℤ)^(32 * D - 1) * c ≤ 2 * 2^(32 * D - 1) * (-2) := mul_le_mul_of_nonneg_left (by omega) (by positivity)
        linarith
      · exact hc0
      · have : 2 * (2:ℤ)^(32 * D - 1) * 0 ≤ 2 * 2^(32 * D - 1) * c := mul_le_mul_of_nonneg_left (by omega) (by positivity)
        linarith
    rw [c1] at hc; rw [hp]; linarith

/-- The three sizes of a `Narrow` window: factors of W digits, products of T, sums of S. -/
structure Sizes (W T S : Usize) : Prop where
  pos : 0 < W.val
  even : W.val % 2 = 0
  short : W.val ≤ 16
  product : T.val = W.val + W.val
  sum : S.val = T.val + 2

theorem Sizes.w {W T S : Usize} (h : Sizes W T S) : Size W := ⟨h.pos, h.even, by have := h.short; omega⟩
theorem Sizes.t {W T S : Usize} (h : Sizes W T S) : Size T := by have := h.pos; have := h.short; have := h.product; exact ⟨by omega, by omega, by omega⟩
theorem Sizes.s {W T S : Usize} (h : Sizes W T S) : Size S := by
  have := h.pos; have := h.short; have := h.product; have := h.sum; have := h.even; exact ⟨by omega, by omega, by omega⟩

theorem digits_spec {W : Usize} (hW : Size W) {x : Big} (hx : H.fine x) (hb : bits (H.val x) ≤ 32 * W.val) :
    window.digits W x ⦃ y => H.nat (D := W) y = (H.val x).natAbs ⦄ := by
  unfold window.digits
  obtain ⟨(r : Option (rezanova_bigint.fixed.Fixed W)), hr, hv⟩ := H.fix_from_abs hW hx
  rw [show rezanova_bigint.fixed.Fixed.from_abs W x = ok r from hr, bind_ok]
  cases r with
  | none => exact absurd (show 32 * W.val < bits (H.val x) from hv) (by omega)
  | some y => dsimp only; rw [WP.spec_ok]; exact hv

/-- A small number in 32 bits. -/
theorem cast_low {k : I64} (h0 : 0 ≤ k.val) (h1 : k.val < 2^32) : ((IScalar.hcast .U32 k).val : ℤ) = k.val := by
  rw [IScalar.hcast_val_eq]; simp; omega

/-- **`Narrow`** keeps the law: sums of one bit less than its memory has. -/
def narrow {W T S : Usize} (hS : Sizes W T S) : Law H (window.Narrow.Insts.Rezanova_numericsWindowWindow W T S) (32 * W.val) (32 * S.val - 1) where
  Holds w s := (H.nat (D := S) w.sum : ℤ) ≡ s [ZMOD 2^(32 * S.val)]
  empty := by
    show window.Narrow.Insts.Rezanova_numericsWindowWindow.empty W T S ⦃ _ ⦄
    unfold window.Narrow.Insts.Rezanova_numericsWindowWindow.empty
    obtain ⟨(z : rezanova_bigint.fixed.Fixed S), h1, h2⟩ := H.fix_zero hS.s
    rw [show rezanova_bigint.fixed.Fixed.ZERO S = ok z from h1, bind_ok, WP.spec_ok]
    show (H.nat (D := S) z : ℤ) ≡ 0 [ZMOD _]
    rw [h2]; rfl
  add := by
    intro w s a b low hw _ ha hb hf
    show window.Narrow.Insts.Rezanova_numericsWindowWindow.add w a b low ⦃ _ ⦄
    unfold window.Narrow.Insts.Rezanova_numericsWindowWindow.add dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
    obtain ⟨a0, b0, la, lb, h1, h2⟩ := hf
    change H.val a.mant ≠ 0 at a0; change H.val b.mant ≠ 0 at b0
    change bits (H.val a.mant) ≤ _ at la; change bits (H.val b.mant) ≤ _ at lb
    change low.val < a.exp.val + bits (H.val a.mant) + (b.exp.val + bits (H.val b.mant)) at h1
    change a.exp.val + bits (H.val a.mant) + (b.exp.val + bits (H.val b.mant)) ≤ low.val + _ at h2
    have ea := ha.exp_lt; have eb := hb.exp_lt
    have pa := bits_pos a0; have pb := bits_pos b0
    obtain ⟨g1, g2, g3, g4, g5⟩ := hS
    have hSS : Sizes W T S := ⟨g1, g2, g3, g4, g5⟩
    show _ ⦃ (r : Bool × window.Narrow W T S) => (r.1 = true ↔ a.exp.val + b.exp.val < low.val) ∧
      (H.nat (D := S) r.2.sum : ℤ) ≡ s + cutTo (H.val a.mant * H.val b.mant) (a.exp.val + b.exp.val) low.val [ZMOD 2^(32 * S.val)] ⦄
    obtain ⟨(z : rezanova_bigint.fixed.Fixed T), hz, _⟩ := H.fix_zero hSS.t
    rw [show rezanova_bigint.fixed.Fixed.ZERO T = ok z from hz]
    simp only [bind_ok]
    step with (digits_spec H hSS.w ha.fine la) as ⟨x, hx⟩
    step with (digits_spec H hSS.w hb.fine lb) as ⟨y, hy⟩
    obtain ⟨(p : rezanova_bigint.fixed.Fixed T), hp, hpv⟩ := H.fix_set_mul (D := T) (A := W) (B := W) z x y g4 g3 g3 g2
    rw [show rezanova_bigint.fixed.Fixed.set_mul z x y = ok p from hp, bind_ok]
    step as ⟨e, he⟩
    set m := H.val a.mant * H.val b.mant
    have hm : H.nat (D := T) p = m.natAbs := by rw [hpv, hx, hy, Int.natAbs_mul]
    have hcap : 32 * S.val - 1 ≤ 1100 := by omega
    -- The product, shifted up or cut, without its sign.
    have hmid : (if e ≥ low then do
          let i2 ← e - low
          let i3 ← lift (IScalar.hcast .U32 i2)
          ok (p, i3, false)
        else do
          let i2 ← low - e
          let i3 ← lift (IScalar.hcast .U32 i2)
          let (_, product3) ← rezanova_bigint.fixed.Fixed.shr p i3
          ok (product3, 0#u32, true) : Result (rezanova_bigint.fixed.Fixed T × U32 × Bool)) ⦃ t =>
        t.2.1.val < 32 * S.val ∧ (t.2.2 = true ↔ a.exp.val + b.exp.val < low.val) ∧
        (H.nat (D := T) t.1 : ℤ) * 2^t.2.1.val = |cutTo m (a.exp.val + b.exp.val) low.val| ⦄ := by
      rw [cutTo_abs]
      split
      · next h =>
        have h : low.val ≤ e.val := (IScalar.le_equiv _ _).mp h
        have hr : 0 ≤ e.val - low.val ∧ e.val - low.val ≤ 1100 := by omega
        step as ⟨d, hd⟩
        have hc := cast_low (k := d) (by omega) (by omega)
        simp only [lift, bind_ok, WP.spec_ok]
        refine ⟨by omega, by simp only [Bool.false_eq_true, false_iff]; omega, ?_⟩
        rw [ite_eq_left (by omega), hm, show (a.exp.val + b.exp.val - low.val).toNat = (IScalar.hcast .U32 d).val by omega]
        push_cast; rfl
      · next h =>
        have h : ¬ low.val ≤ e.val := fun h' => h ((IScalar.le_equiv _ _).mpr h')
        step as ⟨d, hd⟩
        have hc := cast_low (k := d) (by omega) (by omega)
        simp only [lift, bind_ok]
        obtain ⟨(r : Bool × rezanova_bigint.fixed.Fixed T), h3, h4⟩ := H.fix_shr (D := T) p (IScalar.hcast .U32 d) (by omega)
        rw [show rezanova_bigint.fixed.Fixed.shr p (IScalar.hcast .U32 d) = ok r from h3, bind_ok]
        obtain ⟨r1, r2⟩ := r
        have h4 : H.nat (D := T) r2 = _ := h4
        show ok (r2, 0#u32, true) ⦃ _ ⦄
        rw [WP.spec_ok]
        refine ⟨by show 0 < _; omega, by simp only [true_iff]; omega, ?_⟩
        rw [ite_eq_right (by omega), show (low.val - (a.exp.val + b.exp.val)).toNat = (IScalar.hcast .U32 d).val by omega, ← hm, ← h4]
        show (H.nat (D := T) r2 : ℤ) * 2^0 = _
        rw [pow_zero, mul_one]
    step with hmid as ⟨q, up, lost, hup, hlost, hq⟩
    step with (signum_spec H ha) as ⟨i, hi⟩
    step with (signum_spec H hb) as ⟨j, hj⟩
    have ni : i < 0#i32 ↔ H.val a.mant < 0 := by rw [show (i < 0#i32) ↔ i.val < 0 from IScalar.lt_equiv _ _, hi, Int.sign_neg_iff]
    have nj : j < 0#i32 ↔ H.val b.mant < 0 := by rw [show (j < 0#i32) ↔ j.val < 0 from IScalar.lt_equiv _ _, hj, Int.sign_neg_iff]
    have hsign := cutTo_sign m (a.exp.val + b.exp.val) low.val
    have hneg : (decide (i < 0#i32) != decide (j < 0#i32)) = true ↔ m < 0 := by
      rw [show decide (i < 0#i32) = decide (H.val a.mant < 0) by simp only [ni], show decide (j < 0#i32) = decide (H.val b.mant < 0) by simp only [nj]]
      show _ ↔ H.val a.mant * H.val b.mant < 0
      rcases lt_or_gt_of_ne a0 with h | h <;> rcases lt_or_gt_of_ne b0 with h' | h'
      · simp [h, h', not_lt.mpr (mul_pos_of_neg_of_neg h h').le]
      · simp [h, not_lt.mpr h'.le, mul_neg_of_neg_of_pos h h']
      · simp [h', not_lt.mpr h.le, mul_neg_of_pos_of_neg h h']
      · simp [not_lt.mpr h.le, not_lt.mpr h'.le, not_lt.mpr (mul_pos h h').le]
    have hTS : T.val ≤ S.val := by omega
    split
    · next h =>
      have h := hneg.mp h
      obtain ⟨(r : rezanova_bigint.fixed.Fixed S), h3, h4⟩ := H.fix_sub_shl (D := S) (A := T) w.sum q up hTS hup (hSS.s.2.2)
      rw [show rezanova_bigint.fixed.Fixed.sub_shl w.sum q up = ok r from h3, bind_ok, WP.spec_ok]
      refine ⟨hlost, ?_⟩
      rw [hsign, ite_eq_left h, ← hq]
      exact h4.trans (Int.ModEq.sub_right _ hw)
    · next h =>
      have h := mt hneg.mpr h
      obtain ⟨(r : rezanova_bigint.fixed.Fixed S), h3, h4⟩ := H.fix_add_shl (D := S) (A := T) w.sum q up hTS hup (hSS.s.2.2)
      rw [show rezanova_bigint.fixed.Fixed.add_shl w.sum q up = ok r from h3, bind_ok, WP.spec_ok]
      refine ⟨hlost, ?_⟩
      rw [hsign, ite_eq_right h, ← hq]
      exact h4.trans (Int.ModEq.add_right _ hw)
  total := by
    intro w s hw hs
    show window.Narrow.Insts.Rezanova_numericsWindowWindow.total w ⦃ _ ⦄
    unfold window.Narrow.Insts.Rezanova_numericsWindowWindow.total
    obtain ⟨(r : Big), h1, h2, h3⟩ := H.fix_to_bigint_signed (D := S) w.sum hS.s
    rw [show rezanova_bigint.fixed.Fixed.to_bigint_signed w.sum = ok r from h1, WP.spec_ok]
    exact ⟨h2, by rw [h3]; exact signed_of hS.s.1 (H.nat_lt (D := S) w.sum) hw hs⟩

end Windows
