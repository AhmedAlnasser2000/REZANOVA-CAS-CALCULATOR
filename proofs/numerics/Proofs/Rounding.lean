-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Rounding as mathematics (`docs/architecture/numerics/n2-spec.md` §2). No Rust here. The proofs in `Round.lean` compare
the program with this file, so read it against the specification. `ReferenceExamples.lean` tests it.

`IsRnd w p q r` says: r is the number q rounded to p bits in the way w. It is defined for every rational number, so it is
the same for sums, products and quotients. -/
import Mathlib.Tactic
import Mathlib.Data.Int.Log

namespace Rounding

/-- To the nearest number, in a tie to the even one; or up or down in size. -/
inductive Way
  | near
  | up
  | down
  deriving DecidableEq

/-- The position just above the highest bit of q ≠ 0: 2^(top q − 1) ≤ |q| < 2^(top q). -/
def top (q : ℚ) : ℤ := Int.log 2 |q| + 1

/-- The integer that a rational number becomes. -/
def Takes : Way → ℚ → ℤ → Prop
  | .near, x, n => |x - n| < 1/2 ∨ (|x - n| = 1/2 ∧ n % 2 = 0)
  | .up, x, n => |x| ≤ |(n:ℚ)| ∧ |(n:ℚ)| < |x| + 1 ∧ 0 ≤ x * n
  | .down, x, n => |(n:ℚ)| ≤ |x| ∧ |x| < |(n:ℚ)| + 1 ∧ 0 ≤ x * n

/-- r is q rounded to p bits: a multiple of the last kept place, 2^(top q − p). -/
def IsRnd (w : Way) (p : ℕ) (q r : ℚ) : Prop :=
  (q = 0 ∧ r = 0) ∨ (q ≠ 0 ∧ ∃ n : ℤ, r = n * 2^(top q - p) ∧ Takes w (q / 2^(top q - p)) n)

/-! ### The top -/

theorem two_pos (e : ℤ) : (0:ℚ) < 2^e := by positivity

theorem top_spec {q : ℚ} (h : q ≠ 0) : (2:ℚ)^(top q - 1) ≤ |q| ∧ |q| < 2^(top q) := by
  have hp : 0 < |q| := abs_pos.mpr h
  constructor
  · have := Int.zpow_log_le_self (b := 2) (by norm_num) hp
    simpa [top] using this
  · have := Int.lt_zpow_succ_log_self (b := 2) (by norm_num) |q|
    simpa [top] using this

/-- The top is the only such position. -/
theorem top_unique {q : ℚ} {t : ℤ} (h1 : (2:ℚ)^(t - 1) ≤ |q|) (h2 : |q| < 2^t) : top q = t := by
  have h : q ≠ 0 := by
    rintro rfl; rw [abs_zero] at h1; exact absurd h1 (not_le.mpr (two_pos _))
  obtain ⟨a, b⟩ := top_spec h
  have h3 : t - 1 < top q := (zpow_lt_zpow_iff_right₀ (by norm_num : (1:ℚ) < 2)).mp (lt_of_le_of_lt h1 b)
  have h4 : top q - 1 < t := (zpow_lt_zpow_iff_right₀ (by norm_num : (1:ℚ) < 2)).mp (lt_of_le_of_lt a h2)
  omega

theorem top_neg (q : ℚ) : top (-q) = top q := by unfold top; rw [abs_neg]

theorem top_mono {q r : ℚ} (h : q ≠ 0) (h' : |q| ≤ |r|) : top q ≤ top r := by
  have hr : r ≠ 0 := by rintro rfl; rw [abs_zero] at h'; exact h (abs_eq_zero.mp (le_antisymm h' (abs_nonneg _)))
  obtain ⟨a, _⟩ := top_spec h; obtain ⟨_, b⟩ := top_spec hr
  have := (zpow_lt_zpow_iff_right₀ (by norm_num : (1:ℚ) < 2)).mp (lt_of_le_of_lt (le_trans a h') b)
  omega

/-- Multiplying by a power of two moves the top. -/
theorem top_scale {q : ℚ} (h : q ≠ 0) (k : ℤ) : top (q * 2^k) = top q + k := by
  obtain ⟨a, b⟩ := top_spec h
  have two : (2:ℚ) ≠ 0 := by norm_num
  apply top_unique
  · rw [abs_mul, abs_of_pos (two_pos k), show top q + k - 1 = (top q - 1) + k by ring, zpow_add₀ two]
    exact mul_le_mul_of_nonneg_right a (two_pos k).le
  · rw [abs_mul, abs_of_pos (two_pos k), zpow_add₀ two]
    exact mul_lt_mul_of_pos_right b (two_pos k)

/-! ### One answer -/

/-- Two integers less than 1 apart are equal. -/
theorem int_eq_of_near {a b : ℤ} (h : |(a:ℚ) - b| < 1) : a = b := by
  have h' : |a - b| < 1 := by exact_mod_cast h
  have := Int.abs_lt_one_iff.mp h'; omega

theorem takes_unique {w : Way} {x : ℚ} {a b : ℤ} (ha : Takes w x a) (hb : Takes w x b) : a = b := by
  cases w with
  | near =>
    have tri : |(a:ℚ) - b| ≤ |x - a| + |x - b| := by
      rw [abs_sub_comm x (a:ℚ)]
      calc |(a:ℚ) - b| = |(a - x) + (x - b)| := by ring_nf
        _ ≤ _ := abs_add_le _ _
    rcases ha with ha | ⟨ha, ea⟩ <;> rcases hb with hb | ⟨hb, eb⟩
    · exact int_eq_of_near (by linarith)
    · exact int_eq_of_near (by linarith)
    · exact int_eq_of_near (by linarith)
    · have h : |a - b| ≤ 1 := by
        have : |(a:ℚ) - b| ≤ 1 := by linarith
        exact_mod_cast this
      have := abs_le.mp h; omega
  | up =>
    obtain ⟨a1, a2, a3⟩ := ha; obtain ⟨b1, b2, b3⟩ := hb
    have h : |(|(a:ℚ)| - |(b:ℚ)|)| < 1 := by rw [abs_lt]; constructor <;> linarith
    have h : |a| = |b| := int_eq_of_near (by push_cast; exact h)
    rcases abs_eq_abs.mp h with h | h
    · exact h
    · by_cases hx : x = 0
      · subst hx; rw [abs_zero, zero_add] at a2 b2
        have := int_eq_of_near (a := a) (b := 0) (by simpa using a2)
        have := int_eq_of_near (a := b) (b := 0) (by simpa using b2); omega
      · have e : (a:ℚ) = -b := by exact_mod_cast h
        rw [e] at a3
        have : x * b = 0 := by linarith
        rcases mul_eq_zero.mp this with h' | h'
        · exact absurd h' hx
        · have : b = 0 := by exact_mod_cast h'
          omega
  | down =>
    obtain ⟨a1, a2, a3⟩ := ha; obtain ⟨b1, b2, b3⟩ := hb
    have h : |(|(a:ℚ)| - |(b:ℚ)|)| < 1 := by rw [abs_lt]; constructor <;> linarith
    have h : |a| = |b| := int_eq_of_near (by push_cast; exact h)
    rcases abs_eq_abs.mp h with h | h
    · exact h
    · by_cases hx : x = 0
      · subst hx; rw [abs_zero] at a1 b1
        have := abs_nonpos_iff.mp a1; have : a = 0 := by exact_mod_cast this
        omega
      · have e : (a:ℚ) = -b := by exact_mod_cast h
        rw [e] at a3
        have : x * b = 0 := by linarith
        rcases mul_eq_zero.mp this with h' | h'
        · exact absurd h' hx
        · have : b = 0 := by exact_mod_cast h'
          omega

/-- **A number has only one rounding.** -/
theorem IsRnd.unique {w p q r s} (h : IsRnd w p q r) (h' : IsRnd w p q s) : r = s := by
  rcases h with ⟨h0, h⟩ | ⟨h0, n, hr, hn⟩ <;> rcases h' with ⟨h0', h'⟩ | ⟨h0', n', hs, hn'⟩
  · rw [h, h']
  · exact absurd h0 h0'
  · exact absurd h0' h0
  · rw [hr, hs, takes_unique hn hn']

/-- The integer below or above in size, with the sign. -/
theorem takes_exists (w : Way) (x : ℚ) : ∃ n, Takes w x n := by
  have key : ∀ x : ℚ, 0 ≤ x → ∃ n : ℤ, 0 ≤ n ∧ Takes w x n := by
    intro x hx
    have f1 := Int.floor_le x; have f2 := Int.lt_floor_add_one x
    have f0 : 0 ≤ ⌊x⌋ := Int.floor_nonneg.mpr hx
    have f0' : (0:ℚ) ≤ ⌊x⌋ := by exact_mod_cast f0
    cases w with
    | near =>
      by_cases h : x - ⌊x⌋ < 1/2
      · exact ⟨⌊x⌋, f0, Or.inl (by rw [abs_of_nonneg (by linarith)]; exact h)⟩
      · by_cases h' : x - ⌊x⌋ = 1/2
        · by_cases he : ⌊x⌋ % 2 = 0
          · exact ⟨⌊x⌋, f0, Or.inr ⟨by rw [h']; norm_num, he⟩⟩
          · refine ⟨⌊x⌋ + 1, by omega, Or.inr ⟨?_, by omega⟩⟩
            push_cast; rw [show x - (⌊x⌋ + 1) = -(1/2) by linarith]; norm_num
        · refine ⟨⌊x⌋ + 1, by omega, Or.inl ?_⟩
          have : 1/2 < x - ⌊x⌋ := lt_of_le_of_ne (not_lt.mp h) (Ne.symm h')
          push_cast; rw [abs_lt]; constructor <;> linarith
    | up =>
      have c1 := Int.le_ceil x; have c2 := Int.ceil_lt_add_one x
      have c0 : 0 ≤ ⌈x⌉ := Int.ceil_nonneg hx
      have c0' : (0:ℚ) ≤ ⌈x⌉ := by exact_mod_cast c0
      exact ⟨⌈x⌉, c0, by rw [abs_of_nonneg hx, abs_of_nonneg c0']; exact c1, by rw [abs_of_nonneg hx, abs_of_nonneg c0']; exact c2,
        mul_nonneg hx c0'⟩
    | down =>
      exact ⟨⌊x⌋, f0, by rw [abs_of_nonneg hx, abs_of_nonneg f0']; exact f1, by rw [abs_of_nonneg hx, abs_of_nonneg f0']; exact f2,
        mul_nonneg hx f0'⟩
  rcases le_total 0 x with hx | hx
  · obtain ⟨n, _, h⟩ := key x hx; exact ⟨n, h⟩
  · obtain ⟨n, _, h⟩ := key (-x) (by linarith)
    refine ⟨-n, ?_⟩
    cases w with
    | near =>
      have e : |x - ((-n : ℤ) : ℚ)| = |-x - n| := by push_cast; rw [← abs_neg]; ring_nf
      rcases h with h | ⟨h, h'⟩
      · exact Or.inl (by rw [e]; exact h)
      · exact Or.inr ⟨by rw [e]; exact h, by omega⟩
    | up => simpa [Takes] using h
    | down => simpa [Takes] using h

/-- **Every number has a rounding.** -/
theorem IsRnd.exists (w : Way) (p : ℕ) (q : ℚ) : ∃ r, IsRnd w p q r := by
  by_cases h : q = 0
  · exact ⟨0, Or.inl ⟨h, rfl⟩⟩
  · obtain ⟨n, hn⟩ := takes_exists w (q / 2^(top q - p))
    exact ⟨_, Or.inr ⟨h, n, rfl, hn⟩⟩

theorem takes_neg {w : Way} {x : ℚ} {n : ℤ} (h : Takes w x n) : Takes w (-x) (-n) := by
  cases w with
  | near =>
    have e : |-x - ((-n : ℤ) : ℚ)| = |x - n| := by push_cast; rw [← abs_neg]; ring_nf
    rcases h with h | ⟨h, h'⟩
    · exact Or.inl (by rw [e]; exact h)
    · exact Or.inr ⟨by rw [e]; exact h, by omega⟩
  | up => simpa [Takes] using h
  | down => simpa [Takes] using h

/-- Rounding treats both signs alike. -/
theorem IsRnd.neg {w p q r} (h : IsRnd w p q r) : IsRnd w p (-q) (-r) := by
  rcases h with ⟨h0, h⟩ | ⟨h0, n, hr, hn⟩
  · exact Or.inl ⟨by rw [h0, neg_zero], by rw [h, neg_zero]⟩
  · refine Or.inr ⟨neg_ne_zero.mpr h0, -n, ?_, ?_⟩
    · rw [top_neg, hr]; push_cast; ring
    · rw [top_neg, neg_div]; exact takes_neg hn

/-! ### The error -/

/-- **The nearest number is at most half a unit away.** -/
theorem IsRnd.near_error {p q r} (h : IsRnd .near p q r) (h0 : q ≠ 0) : |q - r| ≤ 2^(top q - p - 1) := by
  rcases h with ⟨h, _⟩ | ⟨_, n, hr, hn⟩
  · exact absurd h h0
  · have hu := two_pos (top q - p)
    have hx : |q / 2^(top q - p) - n| ≤ 1/2 := by rcases hn with h | ⟨h, _⟩ <;> linarith
    have e : q - r = (q / 2^(top q - p) - n) * 2^(top q - p) := by rw [hr]; field_simp
    rw [e, abs_mul, abs_of_pos hu, zpow_sub_one₀ (by norm_num)]
    calc _ ≤ 1/2 * (2:ℚ)^(top q - p) := mul_le_mul_of_nonneg_right hx hu.le
      _ = _ := by ring

/-- **Up is not below, and less than one unit above.** -/
theorem IsRnd.up_ge {p q r} (h : IsRnd .up p q r) : |q| ≤ |r| ∧ (q ≠ 0 → |r| < |q| + 2^(top q - p)) ∧ 0 ≤ q * r := by
  rcases h with ⟨h0, h⟩ | ⟨h0, n, hr, a, b, c⟩
  · simp [h0, h]
  · have hu := two_pos (top q - p)
    have eq : q = q / 2^(top q - p) * 2^(top q - p) := by field_simp
    refine ⟨?_, fun _ => ?_, ?_⟩
    · rw [hr, abs_mul, abs_of_pos hu]; conv_lhs => rw [eq, abs_mul, abs_of_pos hu]
      exact mul_le_mul_of_nonneg_right a hu.le
    · rw [hr, abs_mul, abs_of_pos hu]
      calc |(n:ℚ)| * 2^(top q - p) < (|q / 2^(top q - p)| + 1) * 2^(top q - p) := mul_lt_mul_of_pos_right b hu
        _ = _ := by rw [add_mul, one_mul]; congr 1; conv_rhs => rw [eq, abs_mul, abs_of_pos hu]
    · rw [hr]
      have : q * (n * 2^(top q - p)) = (q / 2^(top q - p) * n) * (2^(top q - p) * 2^(top q - p)) := by field_simp
      rw [this]; positivity

/-- **Down is not above, and less than one unit below.** -/
theorem IsRnd.down_le {p q r} (h : IsRnd .down p q r) : |r| ≤ |q| ∧ (q ≠ 0 → |q| < |r| + 2^(top q - p)) ∧ 0 ≤ q * r := by
  rcases h with ⟨h0, h⟩ | ⟨h0, n, hr, a, b, c⟩
  · simp [h0, h]
  · have hu := two_pos (top q - p)
    have eq : q = q / 2^(top q - p) * 2^(top q - p) := by field_simp
    refine ⟨?_, fun _ => ?_, ?_⟩
    · rw [hr, abs_mul, abs_of_pos hu]; conv_rhs => rw [eq, abs_mul, abs_of_pos hu]
      exact mul_le_mul_of_nonneg_right a hu.le
    · rw [hr, abs_mul, abs_of_pos hu]; conv_lhs => rw [eq, abs_mul, abs_of_pos hu]
      calc _ < (|(n:ℚ)| + 1) * 2^(top q - p) := mul_lt_mul_of_pos_right b hu
        _ = _ := by ring
    · rw [hr]
      have : q * (n * 2^(top q - p)) = (q / 2^(top q - p) * n) * (2^(top q - p) * 2^(top q - p)) := by field_simp
      rw [this]; positivity

/-- A whole number is taken as it is. -/
theorem takes_int (w : Way) (n : ℤ) : Takes w n n := by
  cases w with
  | near => exact Or.inl (by norm_num)
  | up => exact ⟨le_refl _, by linarith, mul_self_nonneg _⟩
  | down => exact ⟨le_refl _, by linarith, mul_self_nonneg _⟩

/-- **A multiple of the last kept place stays as it is.** -/
theorem IsRnd.exact (w : Way) {p : ℕ} {q : ℚ} {n : ℤ} (h : q = n * 2^(top q - p)) : IsRnd w p q q := by
  by_cases h0 : q = 0
  · exact Or.inl ⟨h0, h0⟩
  · refine Or.inr ⟨h0, n, h, ?_⟩
    have : q / 2^(top q - p) = n := by rw [div_eq_iff (two_pos _).ne']; exact h
    rw [this]; exact takes_int w n

/-! ### Rounding up, seen from outside -/

/-- A number of at most p bits. -/
def Short (p : ℕ) (x : ℚ) : Prop := ∃ n e : ℤ, x = n * 2^e ∧ |n| ≤ 2^p

private theorem least_above {p : ℕ} (hp : 1 ≤ p) {q r : ℚ} (q0 : 0 < q) (h : IsRnd .up p q r) :
    q ≤ r ∧ Short p r ∧ ∀ s, Short p s → q ≤ s → r ≤ s := by
  obtain ⟨h1, h2, h3⟩ := h.up_ge
  have r0 : 0 ≤ r := by by_contra hc; nlinarith [mul_neg_of_pos_of_neg q0 (not_le.mp hc)]
  rw [abs_of_pos q0, abs_of_nonneg r0] at h1
  rcases h with ⟨h0, _⟩ | ⟨_, n, hr, hn1, hn2, _⟩
  · exact absurd h0 q0.ne'
  obtain ⟨t1, t2⟩ := top_spec q0.ne'
  rw [abs_of_pos q0] at t1 t2
  have hg := two_pos (top q - p)
  have hx : 0 < q / 2^(top q - p) := div_pos q0 hg
  have n0 : (0:ℚ) ≤ n := by
    by_contra hc; rw [hr] at r0; nlinarith [mul_neg_of_neg_of_pos (not_le.mp hc) hg]
  rw [abs_of_pos hx, abs_of_nonneg n0] at hn1 hn2
  have two : (2:ℚ) ≠ 0 := by norm_num
  have up : q / 2^(top q - p) < 2^p := by
    rw [div_lt_iff₀ hg, ← zpow_natCast, ← zpow_add₀ two]; simpa using t2
  refine ⟨h1, ⟨n, _, hr, ?_⟩, ?_⟩
  · have : (n:ℚ) < 2^p + 1 := by linarith
    have : n < 2^p + 1 := by exact_mod_cast this
    have : 0 ≤ n := by exact_mod_cast n0
    rw [abs_of_nonneg this]; omega
  · rintro s ⟨m, e, hs, hm⟩ hq
    -- Every short number not below q lies on q's own grid.
    obtain ⟨c, hc⟩ : ∃ c : ℤ, s = c * 2^(top q - p) := by
      by_cases he : top q - p ≤ e
      · refine ⟨m * 2^(e - (top q - p)).toNat, ?_⟩
        rw [hs]; push_cast
        rw [mul_assoc, ← zpow_natCast, ← zpow_add₀ two, Int.toNat_of_nonneg (by omega)]
        congr 2; ring
      · refine ⟨2^(p-1), ?_⟩
        have g : (2:ℚ)^(top q - 1) = ((2^(p-1) : ℤ) : ℚ) * 2^(top q - p) := by
          push_cast; rw [← zpow_natCast, ← zpow_add₀ two]; congr 1; omega
        rw [← g]
        apply le_antisymm _ (le_trans t1 hq)
        have m1 : (m:ℚ) ≤ 2^p := by exact_mod_cast le_trans (le_abs_self m) hm
        calc s = m * 2^e := hs
          _ ≤ 2^p * 2^e := mul_le_mul_of_nonneg_right m1 (two_pos e).le
          _ = 2^(p + e) := by rw [← zpow_natCast, ← zpow_add₀ two]
          _ ≤ 2^(top q - 1) := zpow_le_zpow_right₀ (by norm_num) (by omega)
    have h4 : (n:ℚ) - 1 < c := by
      have : q / 2^(top q - p) ≤ c := by rw [div_le_iff₀ hg, ← hc]; exact hq
      linarith
    have h5 : n - 1 < c := by exact_mod_cast h4
    have h6 : (n:ℚ) ≤ c := by exact_mod_cast (show n ≤ c by omega)
    rw [hr, hc]; exact mul_le_mul_of_nonneg_right h6 hg.le

/-- **Rounding a positive number up gives the least number of p bits that is not below it.** -/
theorem up_iff {p : ℕ} (hp : 1 ≤ p) {q r : ℚ} (q0 : 0 < q) :
    IsRnd .up p q r ↔ q ≤ r ∧ Short p r ∧ ∀ s, Short p s → q ≤ s → r ≤ s := by
  refine ⟨least_above hp q0, fun ⟨h1, h2, h3⟩ => ?_⟩
  obtain ⟨r', hr'⟩ := IsRnd.exists .up p q
  obtain ⟨g1, g2, g3⟩ := least_above hp q0 hr'
  rwa [le_antisymm (h3 r' g2 g1) (g3 r h2 h1)]

/-- Rounding up to a finer step first changes nothing. -/
theorem up_twice {p : ℕ} (hp : 1 ≤ p) {q r : ℚ} {M e : ℤ} (hM : 2^(p-1) < M) (h1 : ((M:ℚ) - 1) * 2^e < q) (h2 : q ≤ M * 2^e)
    (h : IsRnd .up p (M * 2^e) r) : IsRnd .up p q r := by
  have he := two_pos e
  have a0 : (2:ℚ)^(p-1) ≤ (M:ℚ) - 1 := by
    have : (2:ℤ)^(p-1) ≤ M - 1 := by omega
    exact_mod_cast this
  have pp : (0:ℚ) < 2^(p-1) := by positivity
  have q0 : 0 < q := lt_trans (mul_pos (by linarith) he) h1
  obtain ⟨g1, g2, g3⟩ := (up_iff hp (lt_of_lt_of_le q0 h2)).mp h
  refine (up_iff hp q0).mpr ⟨le_trans h2 g1, g2, fun s hs hq => g3 s hs ?_⟩
  obtain ⟨m, f, hs', hm⟩ := hs
  have two : (2:ℚ) ≠ 0 := by norm_num
  by_cases hf : e ≤ f
  · have e1 : s = ((m * 2^(f - e).toNat : ℤ) : ℚ) * 2^e := by
      rw [hs']; push_cast
      rw [mul_assoc, ← zpow_natCast, ← zpow_add₀ two, Int.toNat_of_nonneg (by omega)]
      congr 2; ring
    rw [e1] at hq ⊢
    have := lt_of_mul_lt_mul_right (lt_of_lt_of_le h1 hq) he.le
    have h5 : M - 1 < m * 2^(f - e).toNat := by exact_mod_cast this
    have h6 : (M:ℚ) ≤ ((m * 2^(f - e).toNat : ℤ) : ℚ) := by exact_mod_cast (show M ≤ m * 2^(f - e).toNat by omega)
    exact mul_le_mul_of_nonneg_right h6 he.le
  · exfalso
    have m1 : (m:ℚ) ≤ 2^p := by exact_mod_cast le_trans (le_abs_self m) hm
    have : s ≤ ((M:ℚ) - 1) * 2^e := by
      calc s = m * 2^f := hs'
        _ ≤ 2^p * 2^f := mul_le_mul_of_nonneg_right m1 (two_pos f).le
        _ = 2^(p + f) := by rw [← zpow_natCast, ← zpow_add₀ two]
        _ ≤ 2^(((p-1 : ℕ) : ℤ) + e) := zpow_le_zpow_right₀ (by norm_num) (by omega)
        _ = 2^(p-1) * 2^e := by rw [zpow_add₀ two, zpow_natCast]
        _ ≤ _ := mul_le_mul_of_nonneg_right a0 he.le
    linarith

end Rounding
