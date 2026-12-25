-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- What a long sum of products must answer (`docs/architecture/numerics/n2-spec.md` §5): the exact products, each cut toward zero to
a multiple of 2^low, added, and rounded once; and radii added in units of 2^unit. `sum_inside`: for all numbers in the balls
of the factors, the sum of their products lies in the answer. -/
import Mathlib.Basic.Real.Basic
import Mathlib.Tactic
import Proofs.BallReference
open Bigint Rounding

namespace Exact

/-- m·2^e in units of 2^low, cut toward zero. -/
def cutTo (m e low : ℤ) : ℤ := if low ≤ e then m * 2^(e - low).toNat else Int.tdiv m (2^(low - e).toNat)

/-- One product: the middles a and b of its factors and their radii r and s. -/
structure Term where
  a : Num
  r : Num
  b : Num
  s : Num

/-- The position just above the highest bit; none for 0. -/
def topOf (x : Num) : WithBot ℤ := if x.m = 0 then ⊥ else ((x.e + bits x.m : ℤ) : WithBot ℤ)

/-- The highest place of the product, and of the parts of its radius. -/
def Term.top (t : Term) : WithBot ℤ := topOf t.a + topOf t.b
def Term.spread (t : Term) : WithBot ℤ := max (max (topOf t.a + topOf t.s) (topOf t.b + topOf t.r)) (topOf t.r + topOf t.s)

/-- `below` places under a top; 0 if there is none. -/
def place (t : WithBot ℤ) (below : ℕ) : ℤ := t.unbotD (below : ℤ) - below

/-- x·y in units of 2^unit, rounded up. -/
noncomputable def units (x y : ℚ) (unit : ℤ) : ℤ := ⌈x * y / 2^unit⌉

/-- |a|·s + r·s + |b|·r in units of 2^unit, each part rounded up. -/
noncomputable def Term.units (t : Term) (unit : ℤ) : ℤ :=
  Exact.units (up30 |t.a.value|) t.s.value unit + Exact.units t.r.value t.s.value unit + Exact.units (up30 |t.b.value|) t.r.value unit

/-- Whether something of the product is cut off. Its factors are odd or 0. -/
def Term.Loses (t : Term) (low : ℤ) : Prop := t.a.m ≠ 0 ∧ t.b.m ≠ 0 ∧ t.a.e + t.b.e < low
instance (t : Term) (low : ℤ) : Decidable (t.Loses low) := inferInstanceAs (Decidable (_ ∧ _ ∧ _))

def Term.cut (t : Term) (low : ℤ) : ℤ := cutTo (t.a.m * t.b.m) (t.a.e + t.b.e) low

/-! ### The answer -/

section
variable (I : Finset ℕ) (t : ℕ → Term) (p : ℕ)

/-- Every product is cut to a multiple of 2^low, every part of the radius rounded up to one of 2^unit. -/
def lowOf : ℤ := place (I.sup fun i => (t i).top) (p + bits (I.card : ℤ) + 2)
def unitOf : ℤ := place (I.sup fun i => (t i).spread) 35

def cutSum (low : ℤ) : ℤ := ∑ i ∈ I, (t i).cut low
def cuts (low : ℤ) : ℕ := (I.filter fun i => (t i).Loses low).card
noncomputable def radii (unit : ℤ) : ℤ := ∑ i ∈ I, (t i).units unit

/-- **The answer for two or more products.** -/
noncomputable def sumDisc : Disc :=
  around p (cutSum I t (lowOf I t p) * 2^(lowOf I t p))
    (up30 (up30 (radii I t (unitOf I t) * 2^(unitOf I t)) + up30 (cuts I t (lowOf I t p) * 2^(lowOf I t p))))
end

/-! ### What a long sum charges, or why it refuses (§7) -/

/-- The words of the window for n products. -/
def windowWords (p n : ℕ) : ℕ := W (p + 2 * bits (n : ℤ) + 3)

/-- One product in a window of w words; `extra` is 16 for balls. -/
def Term.price (t : Term) (extra w : ℕ) : Price :=
  let q := productPrice (bits t.a.m) (bits t.b.m)
  ⟨q.work + extra + q.words + w, q.words + w⟩

/-- The bits of the product, counted from its factors. -/
def Term.length (t : Term) : ℕ := bits t.a.m + bits t.b.m

/-- There is no top, or it is far enough from the limits. -/
def TopInside (t : WithBot ℤ) : Prop := ∀ e : ℤ, t = e → Inside e

/-- Two or more products. -/
noncomputable def longFee (I : Finset ℕ) (t : ℕ → Term) (extra p : ℕ) : Fee :=
  open Classical in
  if (∃ i ∈ I, B < (t i).length) ∨ ¬ TopInside (I.sup fun i => (t i).top) ∨ ¬ TopInside (I.sup fun i => (t i).spread) then .refuse .range
  else .pay ⟨16 + windowWords p I.card + ∑ i ∈ I, ((t i).price extra (windowWords p I.card)).work,
    windowWords p I.card + ∑ i ∈ I, ((t i).price extra (windowWords p I.card)).words⟩

/-! ### Cutting -/

/-- A cut loses less than one unit, and nothing if the number ends at or above the window's end. -/
theorem cutTo_error (m e low : ℤ) : |(m : ℚ) * 2^e - cutTo m e low * 2^low| ≤ if low ≤ e then 0 else 2^low := by
  unfold cutTo
  split
  · next h =>
    have : (2:ℚ)^e = 2^(e - low).toNat * 2^low := by
      rw [← zpow_natCast, Int.toNat_of_nonneg (by omega), ← zpow_add₀ (by norm_num)]; congr 1; ring
    rw [this]; push_cast; rw [mul_assoc, sub_self, abs_zero]
  · next h =>
    set k := (low - e).toNat
    have hk : (2:ℚ)^low = 2^k * 2^e := by
      rw [← zpow_natCast, Int.toNat_of_nonneg (by omega), ← zpow_add₀ (by norm_num)]; congr 1; ring
    have hr : m = 2^k * Int.tdiv m (2^k) + Int.tmod m (2^k) := (Int.mul_tdiv_add_tmod m (2^k)).symm
    have hl : |Int.tmod m (2^k)| < 2^k := by
      rw [Int.abs_eq_natAbs, Int.natAbs_tmod, Int.natAbs_pow]
      exact_mod_cast Nat.mod_lt _ (by positivity : 0 < 2^k)
    have h1 : (m : ℚ) * 2^e - (Int.tdiv m (2^k) : ℤ) * 2^low = (Int.tmod m (2^k) : ℤ) * 2^e := by
      rw [hk]; nth_rewrite 1 [hr]; push_cast; ring
    rw [h1, abs_mul, abs_of_pos (two_pos e), hk]
    refine mul_le_mul_of_nonneg_right ?_ (two_pos e).le
    rw [← Int.cast_abs]; exact_mod_cast hl.le

theorem units_ge (x y : ℚ) (unit : ℤ) : x * y ≤ units x y unit * 2^unit := by
  have h := Int.le_ceil (x * y / 2^unit)
  rwa [div_le_iff₀ (two_pos unit)] at h

theorem Term.cut_error {t : Term} (low : ℤ) : |t.a.value * t.b.value - t.cut low * 2^low| ≤ if t.Loses low then 2^low else 0 := by
  have e : t.a.value * t.b.value = ((t.a.m * t.b.m : ℤ) : ℚ) * 2^(t.a.e + t.b.e) := by
    unfold Num.value; rw [zpow_add₀ (by norm_num)]; push_cast; ring
  rw [e]
  by_cases h0 : t.a.m * t.b.m = 0
  · have hc : t.cut low = 0 := by unfold Term.cut cutTo; rw [h0]; split <;> simp
    rw [h0, hc]
    simp only [Int.cast_zero, zero_mul, sub_zero, abs_zero]
    split
    · exact (two_pos low).le
    · exact le_rfl
  · have h := cutTo_error (t.a.m * t.b.m) (t.a.e + t.b.e) low
    refine h.trans (le_of_eq ?_)
    have := mul_ne_zero_iff.mp h0
    by_cases g : low ≤ t.a.e + t.b.e
    · rw [ite_eq_left g, ite_eq_right (fun h => absurd h.2.2 (not_lt.mpr g))]
    · rw [ite_eq_right g, ite_eq_left (show t.Loses low from ⟨this.1, this.2, not_le.mp g⟩)]

/-! ### The exact sum is always inside -/

/-- The ball of a factor. -/
def disc1 (a r : Num) : Disc := ⟨a.value, r.value⟩

/-- One product with its numbers against its cut. -/
theorem Term.has {t : Term} (low unit : ℤ) {u v : ℝ} (hu : (disc1 t.a t.r).Has u) (hv : (disc1 t.b t.s).Has v) :
    |u * v - ((t.cut low * 2^low : ℚ) : ℝ)| ≤ ((t.units unit * 2^unit + if t.Loses low then 2^low else 0 : ℚ) : ℝ) := by
  have hr := hu.rad_nonneg; have hs := hv.rad_nonneg
  change 0 ≤ t.r.value at hr; change 0 ≤ t.s.value at hs
  change |u - (t.a.value : ℝ)| ≤ t.r.value at hu
  change |v - (t.b.value : ℝ)| ≤ t.s.value at hv
  have h1 := t.cut_error low
  have h2 : |t.a.value| * t.s.value + t.r.value * t.s.value + |t.b.value| * t.r.value ≤ t.units unit * 2^unit := by
    have a1 := up30_ge (abs_nonneg t.a.value); have b1 := up30_ge (abs_nonneg t.b.value)
    have g1 := units_ge (up30 |t.a.value|) t.s.value unit
    have g2 := units_ge t.r.value t.s.value unit
    have g3 := units_ge (up30 |t.b.value|) t.r.value unit
    have k1 := mul_le_mul_of_nonneg_right a1 hs; have k3 := mul_le_mul_of_nonneg_right b1 hr
    unfold Term.units; push_cast; linarith
  have h1 : |(t.a.value : ℝ) * t.b.value - ((t.cut low * 2^low : ℚ) : ℝ)| ≤ ((if t.Loses low then 2^low else 0 : ℚ) : ℝ) := by exact_mod_cast h1
  have h2 : |(t.a.value : ℝ)| * t.s.value + t.r.value * t.s.value + |(t.b.value : ℝ)| * t.r.value ≤ ((t.units unit * 2^unit : ℚ) : ℝ) := by exact_mod_cast h2
  have hs' : (0:ℝ) ≤ t.s.value := by exact_mod_cast hs
  have hr' : (0:ℝ) ≤ t.r.value := by exact_mod_cast hr
  have h3 : |u * v - (t.a.value : ℝ) * t.b.value| ≤ |(t.a.value : ℝ)| * t.s.value + t.r.value * t.s.value + |(t.b.value : ℝ)| * t.r.value := by
    have e : u * v - (t.a.value : ℝ) * t.b.value = t.a.value * (v - t.b.value) + (u - t.a.value) * (v - t.b.value) + t.b.value * (u - t.a.value) := by ring
    rw [e]
    refine (abs_add_three _ _ _).trans ?_
    rw [abs_mul, abs_mul, abs_mul]
    have k1 := mul_le_mul_of_nonneg_left hv (abs_nonneg (t.a.value : ℝ))
    have k2 := mul_le_mul hu hv (abs_nonneg _) hr'
    have k3 := mul_le_mul_of_nonneg_left hu (abs_nonneg (t.b.value : ℝ))
    linarith
  rw [Rat.cast_add]
  calc |u * v - ((t.cut low * 2^low : ℚ) : ℝ)| = |(u * v - (t.a.value : ℝ) * t.b.value) + ((t.a.value : ℝ) * t.b.value - ((t.cut low * 2^low : ℚ) : ℝ))| := by congr 1; ring
    _ ≤ _ := abs_add_le _ _
    _ ≤ _ := by linarith

/-- **For all numbers u in the first factors and v in the second ones, Σ u·v lies in the answer.** -/
theorem sum_inside (I : Finset ℕ) (t : ℕ → Term) (p : ℕ) {u v : ℕ → ℝ} (hu : ∀ i ∈ I, (disc1 (t i).a (t i).r).Has (u i))
    (hv : ∀ i ∈ I, (disc1 (t i).b (t i).s).Has (v i)) : (sumDisc I t p).Has (∑ i ∈ I, u i * v i) := by
  unfold sumDisc
  set low := lowOf I t p
  set unit := unitOf I t
  -- The radii and the cuts, added up.
  have hall : |∑ i ∈ I, u i * v i - ((cutSum I t low * 2^low : ℚ) : ℝ)| ≤ ((radii I t unit * 2^unit + cuts I t low * 2^low : ℚ) : ℝ) := by
    have e1 : ((cutSum I t low * 2^low : ℚ) : ℝ) = ∑ i ∈ I, (((t i).cut low * 2^low : ℚ) : ℝ) := by
      unfold cutSum; push_cast; rw [Finset.sum_mul]
    have e2 : ((radii I t unit * 2^unit + cuts I t low * 2^low : ℚ) : ℝ) =
        ∑ i ∈ I, (((t i).units unit * 2^unit + if (t i).Loses low then 2^low else 0 : ℚ) : ℝ) := by
      have : (radii I t unit * 2^unit + cuts I t low * 2^low : ℚ) = ∑ i ∈ I, ((t i).units unit * 2^unit + if (t i).Loses low then 2^low else 0 : ℚ) := by
        unfold radii cuts
        rw [Finset.sum_add_distrib, ← Finset.sum_filter, Finset.sum_const, nsmul_eq_mul]
        push_cast; rw [Finset.sum_mul]
      rw [this]; push_cast; rfl
    rw [e1, e2, ← Finset.sum_sub_distrib]
    exact (Finset.abs_sum_le_sum_abs _ _).trans (Finset.sum_le_sum fun i hi => Term.has low unit (hu i hi) (hv i hi))
  have hradii : 0 ≤ (radii I t unit * 2^unit : ℚ) := by
    refine mul_nonneg ?_ (two_pos unit).le
    have : 0 ≤ radii I t unit := by
      refine Finset.sum_nonneg fun i hi => ?_
      have hr := (hu i hi).rad_nonneg; have hs := (hv i hi).rad_nonneg
      change 0 ≤ (t i).r.value at hr; change 0 ≤ (t i).s.value at hs
      have p0 := (two_pos unit).le
      have a0 := up30_nonneg (abs_nonneg (t i).a.value); have b0 := up30_nonneg (abs_nonneg (t i).b.value)
      exact add_nonneg (add_nonneg (Int.ceil_nonneg (by positivity)) (Int.ceil_nonneg (by positivity))) (Int.ceil_nonneg (by positivity))
    exact_mod_cast this
  have hcuts : 0 ≤ (cuts I t low * 2^low : ℚ) := mul_nonneg (by positivity) (two_pos low).le
  have h1 := up30_ge hradii; have h2 := up30_ge hcuts
  have h3 := up30_ge (add_nonneg (up30_nonneg hradii) (up30_nonneg hcuts))
  refine around_has (up30_nonneg (add_nonneg (up30_nonneg hradii) (up30_nonneg hcuts))) (hall.trans ?_)
  have : (radii I t unit * 2^unit + cuts I t low * 2^low : ℚ) ≤ up30 (up30 (radii I t unit * 2^unit) + up30 (cuts I t low * 2^low)) := by linarith
  exact_mod_cast this

/-! ### How near the middle is -/

/-- The bound of a long sum: a quarter of the last kept place of the highest product, and the last rounding. E is the highest
top; without any product other than 0 the sum is exact. -/
noncomputable def sumBound (E : WithBot ℤ) (p : ℕ) (q : ℚ) : ℚ := (match E with | ⊥ => 0 | (e : ℤ) => 2^(e - p - 2)) + lost p q

theorem lt_two_pow_card (I : Finset ℕ) : (I.card : ℚ) < 2^(bits (I.card : ℤ)) := by
  have := lt_two_pow_bits (I.card : ℤ)
  rw [Int.natAbs_natCast] at this
  exact_mod_cast this

/-- A cut sum over any part J of the products, in the window of all of them, is within the bound of the exact one. So this
holds for the whole sum and for every partial sum. -/
theorem sum_near {I J : Finset ℕ} (hJ : J ⊆ I) (t : ℕ → Term) (p : ℕ) :
    let q := (cutSum J t (lowOf I t p) : ℚ) * 2^(lowOf I t p)
    |∑ i ∈ J, (t i).a.value * (t i).b.value - rnd .near p q| ≤ sumBound (I.sup fun i => (t i).top) p q := by
  intro q
  set low := lowOf I t p with hlow
  have h1 : |∑ i ∈ J, (t i).a.value * (t i).b.value - q| ≤ (J.filter fun i => (t i).Loses low).card * 2^low := by
    have e1 : q = ∑ i ∈ J, ((t i).cut low : ℚ) * 2^low := by show ((cutSum J t low : ℤ) : ℚ) * 2^low = _; unfold cutSum; push_cast; rw [Finset.sum_mul]
    rw [e1, ← Finset.sum_sub_distrib]
    refine (Finset.abs_sum_le_sum_abs _ _).trans ((Finset.sum_le_sum fun i _ => (t i).cut_error low).trans (le_of_eq ?_))
    rw [← Finset.sum_filter, Finset.sum_const, nsmul_eq_mul]
  have h2 : ((J.filter fun i => (t i).Loses low).card : ℚ) * 2^low ≤ match I.sup fun i => (t i).top with | ⊥ => 0 | (e : ℤ) => 2^(e - p - 2) := by
    cases hE : I.sup fun i => (t i).top with
    | bot =>
      -- Every product is 0, so nothing is lost.
      have : J.filter (fun i => (t i).Loses low) = ∅ := by
        rw [Finset.filter_eq_empty_iff]
        intro i hi hl
        have := (Finset.sup_eq_bot_iff _ _).mp hE i (hJ hi)
        unfold Term.top topOf at this
        rw [ite_eq_right hl.1, ite_eq_right hl.2.1, ← WithBot.coe_add] at this
        exact WithBot.coe_ne_bot this
      rw [this]; simp
    | coe e =>
      have hl : low = e - p - bits (I.card : ℤ) - 2 := by
        rw [hlow]; unfold lowOf place; rw [hE, WithBot.unbotD_coe]; push_cast; ring
      have hc : ((J.filter fun i => (t i).Loses low).card : ℚ) ≤ 2^(bits (I.card : ℤ)) := by
        have : (J.filter fun i => (t i).Loses low).card ≤ I.card := (Finset.card_filter_le _ _).trans (Finset.card_le_card hJ)
        exact le_trans (by exact_mod_cast this) (lt_two_pow_card I).le
      refine (mul_le_mul_of_nonneg_right hc (two_pos low).le).trans (le_of_eq ?_)
      show (2:ℚ)^(bits (I.card : ℤ)) * 2^low = 2^(e - p - 2)
      rw [hl, ← zpow_natCast, ← zpow_add₀ (by norm_num)]; congr 1; ring
  unfold sumBound
  calc |∑ i ∈ J, (t i).a.value * (t i).b.value - rnd .near p q| = |(∑ i ∈ J, (t i).a.value * (t i).b.value - q) + (q - rnd .near p q)| := by congr 1; ring
    _ ≤ _ := abs_add_le _ _
    _ ≤ _ := add_le_add (h1.trans h2) (lost_ge p q)

end Exact
