-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- How whole numbers are rounded, as mathematics: by floors, as the program does it (`round.rs`), and with a tail, one more
bit that stands for everything too small to be read. No Rust here. -/
import Mathlib.Tactic
import Proofs.Bigint
import Proofs.Rounding
open Bigint

namespace Rounding

/-- The even neighbour of `h` that the program takes: the upper one, or in a tie the one that 4 divides. -/
def toEven (h : ℤ) (tie : Bool) : ℤ :=
  if h % 2 = 0 then h else if tie = false then h + 1 else if (h + 1) % 4 = 0 then h + 1 else h - 1

theorem toEven_even (h : ℤ) (tie : Bool) : toEven h tie % 2 = 0 := by
  unfold toEven; repeat' split
  all_goals omega

/-- The top of a whole number times a power of two. -/
theorem top_int {m : ℤ} (h : m ≠ 0) (e : ℤ) : top ((m:ℚ) * 2^e) = e + bits m := by
  have h1 := two_pow_le h; have h2 := lt_two_pow_bits m; have hp := bits_pos h
  have c1 : ((2:ℚ)^(bits m - 1 : ℕ)) ≤ |(m:ℚ)| := by
    rw [← Int.cast_abs, Int.abs_eq_natAbs]; exact_mod_cast h1
  have c2 : |(m:ℚ)| < (2:ℚ)^(bits m : ℕ) := by
    rw [← Int.cast_abs, Int.abs_eq_natAbs]; exact_mod_cast h2
  have two : (2:ℚ) ≠ 0 := by norm_num
  apply top_unique
  · rw [abs_mul, abs_of_pos (two_pos e), show e + (bits m : ℤ) - 1 = ((bits m - 1 : ℕ) : ℤ) + e by omega, zpow_add₀ two, zpow_natCast]
    exact mul_le_mul_of_nonneg_right c1 (two_pos e).le
  · rw [abs_mul, abs_of_pos (two_pos e), add_comm, zpow_add₀ two, zpow_natCast]
    exact mul_lt_mul_of_pos_right c2 (two_pos e)

/-- A whole number with k bits too many, in units of the last kept place. -/
theorem in_units {m : ℤ} (h : m ≠ 0) (e : ℤ) {p k : ℕ} (hk : bits m = p + k) :
    (m:ℚ) * 2^e / 2^(top ((m:ℚ) * 2^e) - p) = m / 2^k := by
  have two : (2:ℚ) ≠ 0 := by norm_num
  rw [top_int h, show e + (bits m : ℤ) - p = e + k by omega, zpow_add₀ two, zpow_natCast, ← div_div, mul_div_assoc,
    div_self (two_pos e).ne', mul_one]

/-- What a floor says about the quotient. -/
theorem floor_bounds (m : ℤ) (k : ℕ) : ((m / 2^k : ℤ) : ℚ) ≤ m / 2^k ∧ (m:ℚ) / 2^k < ((m / 2^k : ℤ) : ℚ) + 1 := by
  have hp : (0:ℤ) < 2^k := by positivity
  have hq : (0:ℚ) < 2^k := by positivity
  have h1 := Int.ediv_mul_le m hp.ne'; have h2 := Int.lt_ediv_add_one_mul_self m hp
  constructor
  · rw [le_div_iff₀ hq]; exact_mod_cast h1
  · rw [div_lt_iff₀ hq]; exact_mod_cast h2

theorem floor_exact {m : ℤ} {k : ℕ} (h : (2:ℤ)^k ∣ m) : ((m / 2^k : ℤ) : ℚ) = m / 2^k := by
  obtain ⟨c, hc⟩ := h
  have hp : (2:ℤ)^k ≠ 0 := by positivity
  rw [hc, Int.mul_ediv_cancel_left _ hp]; push_cast; field_simp

theorem floor_strict {m : ℤ} {k : ℕ} (h : ¬ (2:ℤ)^k ∣ m) : ((m / 2^k : ℤ) : ℚ) < m / 2^k := by
  refine lt_of_le_of_ne (floor_bounds m k).1 fun he => h ⟨m / 2^k, ?_⟩
  have hq : (2:ℚ)^k ≠ 0 := by positivity
  have := (eq_div_iff hq).mp he
  have : (m:ℚ) = ((2^k * (m / 2^k) : ℤ) : ℚ) := by push_cast; rw [← this]; push_cast; ring
  exact_mod_cast this

/-- **To nearest, by one floor with one bit more than is kept.** -/
theorem near_by_floor (m : ℤ) (k : ℕ) :
    Takes .near ((m:ℚ) / 2^(k+1)) (toEven (m / 2^k) (decide ((2:ℤ)^k ∣ m)) / 2) := by
  set h := m / 2^k with hh
  have e2 := toEven_even h (decide ((2:ℤ)^k ∣ m))
  set t := toEven h (decide ((2:ℤ)^k ∣ m)) with ht
  obtain ⟨n, hn⟩ : ∃ n, t = 2 * n := ⟨t / 2, by omega⟩
  have hd : t / 2 = n := by omega
  rw [hd]
  -- Twice the distance is the distance between m / 2^k and t.
  have half : (m:ℚ) / 2^(k+1) - n = ((m:ℚ) / 2^k - t) / 2 := by rw [hn, pow_succ]; push_cast; field_simp
  have b := floor_bounds m k; rw [← hh] at b
  show |(m:ℚ) / 2^(k+1) - n| < 1/2 ∨ (|(m:ℚ) / 2^(k+1) - n| = 1/2 ∧ n % 2 = 0)
  rw [half, abs_div, abs_of_pos (by norm_num : (0:ℚ) < 2)]
  by_cases hdvd : (2:ℤ)^k ∣ m
  · have ex := floor_exact hdvd; rw [← hh] at ex
    rw [ht, decide_eq_true hdvd]
    unfold toEven
    rw [ht, decide_eq_true hdvd] at hn; unfold toEven at hn
    split at hn
    · next he => rw [ite_eq_left he, ← ex, sub_self]; left; norm_num
    · next he =>
      rw [ite_eq_right he, ite_eq_right (by simp)]
      rw [ite_eq_right (by simp)] at hn
      right
      split at hn
      · next h4 => rw [ite_eq_left h4, ← ex]; push_cast; refine ⟨by rw [show (h:ℚ) - (h+1) = -1 by ring]; norm_num, by omega⟩
      · next h4 => rw [ite_eq_right h4, ← ex]; push_cast; refine ⟨by rw [show (h:ℚ) - (h-1) = 1 by ring]; norm_num, by omega⟩
  · have st := floor_strict hdvd; rw [← hh] at st
    left
    rw [ht, decide_eq_false hdvd]; unfold toEven
    split
    · next he => rw [abs_of_pos (by linarith)]; linarith
    · next he =>
      rw [ite_eq_left rfl]; push_cast
      rw [abs_of_neg (by linarith)]; linarith

/-- Up and down in size, by one floor, when something is lost. -/
theorem up_by_floor {m : ℤ} {k : ℕ} (h : ¬ (2:ℤ)^k ∣ m) :
    Takes .up ((m:ℚ) / 2^k) (if 0 < m then m / 2^k + 1 else m / 2^k) := by
  have b := floor_bounds m k; have st := floor_strict h
  have hq : (0:ℚ) < 2^k := by positivity
  by_cases hm : 0 < m
  · rw [ite_eq_left hm]; show |_| ≤ |_| ∧ |_| < |_| + 1 ∧ 0 ≤ _
    have hx : (0:ℚ) < m / 2^k := by have : (0:ℚ) < m := by exact_mod_cast hm
                                    positivity
    push_cast
    rw [abs_of_pos hx, abs_of_pos (by linarith)]
    exact ⟨by linarith, by linarith, mul_nonneg hx.le (by linarith)⟩
  · rw [ite_eq_right hm]; show |_| ≤ |_| ∧ |_| < |_| + 1 ∧ 0 ≤ _
    have h0 : m ≠ 0 := by rintro rfl; exact h (dvd_zero _)
    have hx : (m:ℚ) / 2^k < 0 := by
      have : (m:ℚ) < 0 := by exact_mod_cast lt_of_le_of_ne (not_lt.mp hm) h0
      exact div_neg_of_neg_of_pos this hq
    rw [abs_of_neg hx, abs_of_neg (by linarith)]
    exact ⟨by linarith, by linarith, mul_nonneg_of_nonpos_of_nonpos hx.le (by linarith)⟩

theorem down_by_floor {m : ℤ} {k : ℕ} (h : ¬ (2:ℤ)^k ∣ m) :
    Takes .down ((m:ℚ) / 2^k) (if 0 < m then m / 2^k else m / 2^k + 1) := by
  have b := floor_bounds m k; have st := floor_strict h
  have hq : (0:ℚ) < 2^k := by positivity
  by_cases hm : 0 < m
  · rw [ite_eq_left hm]; show |_| ≤ |_| ∧ |_| < |_| + 1 ∧ 0 ≤ _
    have hx : (0:ℚ) < m / 2^k := by have : (0:ℚ) < m := by exact_mod_cast hm
                                    positivity
    have hf : (0:ℚ) ≤ ((m / 2^k : ℤ) : ℚ) := by exact_mod_cast Int.ediv_nonneg hm.le (by positivity)
    rw [abs_of_pos hx, abs_of_nonneg hf]
    exact ⟨by linarith, by linarith, mul_nonneg hx.le hf⟩
  · rw [ite_eq_right hm]; show |_| ≤ |_| ∧ |_| < |_| + 1 ∧ 0 ≤ _
    have h0 : m ≠ 0 := by rintro rfl; exact h (dvd_zero _)
    have hx : (m:ℚ) / 2^k < 0 := by
      have : (m:ℚ) < 0 := by exact_mod_cast lt_of_le_of_ne (not_lt.mp hm) h0
      exact div_neg_of_neg_of_pos this hq
    have hf : ((m / 2^k : ℤ) : ℚ) + 1 ≤ 0 := by
      have : m / 2^k < 0 := Int.ediv_neg_of_neg_of_pos (by omega) (by positivity)
      have : m / 2^k + 1 ≤ 0 := by omega
      exact_mod_cast this
    push_cast
    rw [abs_of_neg hx, abs_of_nonpos hf]
    exact ⟨by linarith, by linarith, mul_nonneg_of_nonpos_of_nonpos hx.le hf⟩

/-! ### The tail -/

/-- Between two neighbouring whole numbers a and a + 1, every number takes the same integer, if it is counted in units of
2^s and s is not 0. -/
theorem takes_between {w : Way} {a : ℤ} (ha : 0 ≤ a) {y z : ℚ} (hy : (a:ℚ) < y ∧ y < a + 1) (hz : (a:ℚ) < z ∧ z < a + 1)
    {s : ℕ} (hs : 0 < s) {n : ℤ} (h : Takes w (y / 2^s) n) : Takes w (z / 2^s) n := by
  have hq : (0:ℚ) < 2^s := by positivity
  have a0 : (0:ℚ) ≤ a := by exact_mod_cast ha
  -- A whole number lies on the same side of both.
  have lt_iff : ∀ {x : ℚ} (c : ℤ), (a:ℚ) < x ∧ x < a + 1 → (x < c ↔ a + 1 ≤ c) := fun {x} c hx => by
    constructor
    · intro h'
      have : (a:ℚ) < c := lt_trans hx.1 h'
      have : a < c := by exact_mod_cast this
      omega
    · intro h'
      have : ((a + 1 : ℤ) : ℚ) ≤ c := by exact_mod_cast h'
      push_cast at this; linarith [hx.2]
  have gt_iff : ∀ {x : ℚ} (c : ℤ), (a:ℚ) < x ∧ x < a + 1 → ((c:ℚ) < x ↔ c ≤ a) := fun {x} c hx => by
    constructor
    · intro h'
      have : (c:ℚ) < a + 1 := lt_trans h' hx.2
      have : c < a + 1 := by exact_mod_cast this
      omega
    · intro h'
      have : (c:ℚ) ≤ a := by exact_mod_cast h'
      linarith [hx.1]
  have ne : ∀ {x : ℚ} (c : ℤ), (a:ℚ) < x ∧ x < a + 1 → x ≠ c := fun {x} c hx he => by
    have h1 := hx.1; have h2 := hx.2; rw [he] at h1 h2
    have : a < c := by exact_mod_cast h1
    have : c < a + 1 := by exact_mod_cast h2
    omega
  obtain ⟨r, rfl⟩ : ∃ r, s = r + 1 := ⟨s - 1, by omega⟩
  have py : 0 < y / 2^(r+1) := div_pos (by linarith [hy.1]) hq
  have pz : 0 < z / 2^(r+1) := div_pos (by linarith [hz.1]) hq
  cases w with
  | near =>
    -- The borders are whole numbers: n · 2^(r+1) ± 2^r.
    have dist : ∀ x : ℚ, |x / 2^(r+1) - n| < 1/2 ↔ (((n * 2^(r+1) - 2^r : ℤ) : ℚ) < x ∧ x < ((n * 2^(r+1) + 2^r : ℤ) : ℚ)) := fun x => by
      rw [abs_lt, show x / 2^(r+1) - n = (x - n * 2^(r+1)) / 2^(r+1) by field_simp]
      rw [lt_div_iff₀ hq, div_lt_iff₀ hq]
      have : (1:ℚ)/2 * 2^(r+1) = 2^r := by rw [pow_succ]; ring
      push_cast
      constructor <;> rintro ⟨h1, h2⟩ <;> constructor <;> nlinarith [this]
    have notie : ∀ {x : ℚ}, (a:ℚ) < x ∧ x < a + 1 → |x / 2^(r+1) - n| ≠ 1/2 := fun {x} hx he => by
      have hr : (2:ℚ)^(r+1) = 2 * 2^r := by rw [pow_succ]; ring
      rcases abs_eq (by norm_num : (0:ℚ) ≤ 1/2) |>.mp he with h' | h'
      · apply ne (n * 2^(r+1) + 2^r) hx; push_cast
        have := sub_eq_iff_eq_add.mp h'; rw [div_eq_iff hq.ne'] at this; rw [this, hr]; ring
      · apply ne (n * 2^(r+1) - 2^r) hx; push_cast
        have := sub_eq_iff_eq_add.mp h'; rw [div_eq_iff hq.ne'] at this; rw [this, hr]; ring
    rcases h with h | ⟨h, _⟩
    · left
      rw [dist] at h ⊢
      exact ⟨(gt_iff _ hz).mpr ((gt_iff _ hy).mp h.1), (lt_iff _ hz).mpr ((lt_iff _ hy).mp h.2)⟩
    · exact absurd h (notie hy)
  | up =>
    obtain ⟨h1, h2, h3⟩ := h
    have hn : (0:ℚ) ≤ n := nonneg_of_mul_nonneg_right h3 py
    rw [abs_of_pos py, abs_of_nonneg hn] at h1 h2
    refine ⟨?_, ?_, mul_nonneg pz.le hn⟩ <;> rw [abs_of_pos pz, abs_of_nonneg hn]
    · rw [div_le_iff₀ hq] at h1 ⊢
      have c : (n:ℚ) * 2^(r+1) = ((n * 2^(r+1) : ℤ) : ℚ) := by push_cast; ring
      rw [c] at h1 ⊢
      exact ((lt_iff _ hz).mpr ((lt_iff _ hy).mp (lt_of_le_of_ne h1 (ne _ hy)))).le
    · rw [← sub_lt_iff_lt_add, lt_div_iff₀ hq] at h2 ⊢
      have c : ((n:ℚ) - 1) * 2^(r+1) = (((n - 1) * 2^(r+1) : ℤ) : ℚ) := by push_cast; ring
      rw [c] at h2 ⊢
      exact (gt_iff _ hz).mpr ((gt_iff _ hy).mp h2)
  | down =>
    obtain ⟨h1, h2, h3⟩ := h
    have hn : (0:ℚ) ≤ n := nonneg_of_mul_nonneg_right h3 py
    rw [abs_of_pos py, abs_of_nonneg hn] at h1 h2
    refine ⟨?_, ?_, mul_nonneg pz.le hn⟩ <;> rw [abs_of_pos pz, abs_of_nonneg hn]
    · rw [le_div_iff₀ hq] at h1 ⊢
      have c : (n:ℚ) * 2^(r+1) = ((n * 2^(r+1) : ℤ) : ℚ) := by push_cast; ring
      rw [c] at h1 ⊢
      exact ((gt_iff _ hz).mpr ((gt_iff _ hy).mp (lt_of_le_of_ne h1 (Ne.symm (ne _ hy))))).le
    · rw [div_lt_iff₀ hq] at h2 ⊢
      have c : ((n:ℚ) + 1) * 2^(r+1) = (((n + 1) * 2^(r+1) : ℤ) : ℚ) := by push_cast; ring
      rw [c] at h2 ⊢
      exact (lt_iff _ hz).mpr ((lt_iff _ hy).mp h2)

/-- Every number between a·2^e and (a + 1)·2^e has the same top, for a > 0. -/
theorem top_between {a : ℤ} (ha : 0 < a) {q : ℚ} {e : ℤ} (h : (a:ℚ) * 2^e < q ∧ q < (a + 1) * 2^e) : top q = e + bits a := by
  have he := two_pos e
  have h1 := two_pow_le ha.ne'; have h2 := lt_two_pow_bits a; have hp := bits_pos ha.ne'
  have two : (2:ℚ) ≠ 0 := by norm_num
  have hna : ((a.natAbs : ℕ) : ℤ) = a := Int.natAbs_of_nonneg ha.le
  have c1 : ((2:ℚ)^(bits a - 1 : ℕ)) ≤ a := by
    have := Int.ofNat_le.mpr h1
    rw [hna] at this; push_cast at this
    exact_mod_cast this
  have c2 : (a:ℚ) + 1 ≤ (2:ℚ)^(bits a : ℕ) := by
    have := Int.ofNat_lt.mpr h2
    rw [hna] at this; push_cast at this
    have : a + 1 ≤ (2:ℤ)^(bits a) := this
    exact_mod_cast this
  have a0 : (0:ℚ) < a := by exact_mod_cast ha
  have q0 : 0 < q := lt_trans (by positivity) h.1
  apply top_unique
  · rw [abs_of_pos q0, show e + (bits a : ℤ) - 1 = ((bits a - 1 : ℕ) : ℤ) + e by omega, zpow_add₀ two, zpow_natCast]
    exact le_trans (mul_le_mul_of_nonneg_right c1 he.le) h.1.le
  · rw [abs_of_pos q0, add_comm, zpow_add₀ two, zpow_natCast]
    exact lt_of_lt_of_le h.2 (mul_le_mul_of_nonneg_right c2 he.le)

private theorem tail_pos {w : Way} {p : ℕ} {a : ℤ} (ha : 2^p ≤ a) {q q' r : ℚ} {e : ℤ}
    (h : (a:ℚ) * 2^e < q ∧ q < (a + 1) * 2^e) (h' : (a:ℚ) * 2^e < q' ∧ q' < (a + 1) * 2^e) (hr : IsRnd w p q r) : IsRnd w p q' r := by
  have a1 : 0 < a := lt_of_lt_of_le (by positivity) ha
  have he := two_pos e
  have a0 : (0:ℚ) < a := by exact_mod_cast a1
  have q0 : 0 < q := lt_trans (by positivity) h.1
  have q0' : 0 < q' := lt_trans (by positivity) h'.1
  have hb : p < bits a := by
    by_contra hc
    have := bits_le.mp (not_lt.mp hc)
    have := Int.ofNat_lt.mpr this
    rw [Int.natAbs_of_nonneg a1.le] at this; push_cast at this
    omega
  obtain ⟨s, hs⟩ : ∃ s, bits a = p + s := ⟨bits a - p, by omega⟩
  have t := top_between a1 h; have t' := top_between a1 h'
  have two : (2:ℚ) ≠ 0 := by norm_num
  have unit : ∀ x : ℚ, x / 2^(e + (bits a : ℤ) - p) = x / 2^e / 2^s := fun x => by
    rw [show e + (bits a : ℤ) - p = e + s by omega, zpow_add₀ two, zpow_natCast, div_div]
  rcases hr with ⟨h0, _⟩ | ⟨_, n, hr, hn⟩
  · exact absurd h0 q0.ne'
  · refine Or.inr ⟨q0'.ne', n, by rw [t', hr, t], ?_⟩
    rw [t, unit] at hn; rw [t', unit]
    exact takes_between a1.le ⟨by rw [lt_div_iff₀ he]; exact h.1, by rw [div_lt_iff₀ he]; exact h.2⟩
      ⟨by rw [lt_div_iff₀ he]; exact h'.1, by rw [div_lt_iff₀ he]; exact h'.2⟩ (by omega) hn

/-- **The tail.** Two numbers strictly between a·2^e and (a + 1)·2^e round alike to p bits, in every way, if the whole
numbers a and a + 1 have more than p bits, or are 2^p. -/
theorem same_rounding {w : Way} {p : ℕ} {a : ℤ} (ha : 2^p ≤ a ∨ a + 1 ≤ -2^p) {q q' r : ℚ} {e : ℤ}
    (h : (a:ℚ) * 2^e < q ∧ q < (a + 1) * 2^e) (h' : (a:ℚ) * 2^e < q' ∧ q' < (a + 1) * 2^e) (hr : IsRnd w p q r) : IsRnd w p q' r := by
  rcases ha with ha | ha
  · exact tail_pos ha h h' hr
  · have flip : ∀ {x : ℚ}, (a:ℚ) * 2^e < x ∧ x < (a + 1) * 2^e → ((-a-1 : ℤ) : ℚ) * 2^e < -x ∧ -x < (((-a-1 : ℤ) : ℚ) + 1) * 2^e := by
      rintro x ⟨h1, h2⟩; push_cast
      exact ⟨by linarith, by linarith⟩
    have := tail_pos (a := -a-1) (by omega) (flip h) (flip h') hr.neg
    simpa using this.neg

/-- The rounding never lies between two such neighbours itself. -/
private theorem not_between_pos {w : Way} {p : ℕ} {a : ℤ} (ha : 2^p ≤ a) {q r : ℚ} {e : ℤ}
    (h : (a:ℚ) * 2^e < q ∧ q < (a + 1) * 2^e) (hr : IsRnd w p q r) : ¬ ((a:ℚ) * 2^e < r ∧ r < (a + 1) * 2^e) := by
  have a1 : 0 < a := lt_of_lt_of_le (by positivity) ha
  have he := two_pos e
  have a0 : (0:ℚ) < a := by exact_mod_cast a1
  have q0 : 0 < q := lt_trans (by positivity) h.1
  have hb : p < bits a := by
    by_contra hc
    have := bits_le.mp (not_lt.mp hc)
    have := Int.ofNat_lt.mpr this
    rw [Int.natAbs_of_nonneg a1.le] at this; push_cast at this
    omega
  obtain ⟨s, hs⟩ : ∃ s, bits a = p + s := ⟨bits a - p, by omega⟩
  rcases hr with ⟨h0, _⟩ | ⟨_, n, hr, _⟩
  · exact absurd h0 q0.ne'
  · rintro ⟨h1, h2⟩
    have e1 : r = ((n * 2^s : ℤ) : ℚ) * 2^e := by
      rw [hr, top_between a1 h, show e + (bits a : ℤ) - p = s + e by omega, zpow_add₀ (by norm_num), zpow_natCast]
      push_cast; ring
    rw [e1] at h1 h2
    have h1 := lt_of_mul_lt_mul_right h1 he.le
    have h2 := lt_of_mul_lt_mul_right h2 he.le
    have h1 : a < n * 2^s := by exact_mod_cast h1
    have h2 : n * 2^s < a + 1 := by exact_mod_cast h2
    omega

theorem not_between {w : Way} {p : ℕ} {a : ℤ} (ha : 2^p ≤ a ∨ a + 1 ≤ -2^p) {q r : ℚ} {e : ℤ}
    (h : (a:ℚ) * 2^e < q ∧ q < (a + 1) * 2^e) (hr : IsRnd w p q r) : ¬ ((a:ℚ) * 2^e < r ∧ r < (a + 1) * 2^e) := by
  rcases ha with ha | ha
  · exact not_between_pos ha h hr
  · rintro ⟨h1, h2⟩
    refine not_between_pos (a := -a-1) (by omega) (q := -q) (r := -r) (e := e) ⟨?_, ?_⟩ hr.neg ⟨?_, ?_⟩ <;> push_cast <;> linarith [h.1, h.2]

/-- x stands for q at p bits: they are equal, or both lie strictly between the same two neighbours with more than p bits. -/
def StandsFor (p : ℕ) (x q : ℚ) : Prop :=
  x = q ∨ ∃ a e : ℤ, (2^p ≤ a ∨ a + 1 ≤ -2^p) ∧ ((a:ℚ) * 2^e < x ∧ x < (a + 1) * 2^e) ∧ ((a:ℚ) * 2^e < q ∧ q < (a + 1) * 2^e)

namespace StandsFor
variable {w : Way} {p : ℕ} {x q r : ℚ}

theorem rnd (h : StandsFor p x q) (hr : IsRnd w p x r) : IsRnd w p q r := by
  rcases h with rfl | ⟨a, e, ha, hx, hq⟩
  · exact hr
  · exact same_rounding ha hx hq hr

/-- If nothing is lost, x is q itself. -/
theorem exact (h : StandsFor p x q) (hr : IsRnd w p x r) (he : r = x) : r = q := by
  rcases h with rfl | ⟨a, e, ha, hx, _⟩
  · exact he
  · exact absurd (he ▸ hx) (not_between ha hx hr)

/-- If something is lost, it is lost for q too. -/
theorem inexact (h : StandsFor p x q) (hr : IsRnd w p x r) (he : r ≠ x) : r ≠ q := by
  rcases h with rfl | ⟨a, e, ha, hx, hq⟩
  · exact he
  · rintro rfl; exact not_between ha hx hr hq

/-- Both have the same sign. -/
theorem sign (h : StandsFor p x q) : (0 < x ↔ 0 < q) ∧ (x < 0 ↔ q < 0) := by
  rcases h with rfl | ⟨a, e, ha, hx, hq⟩
  · exact ⟨Iff.rfl, Iff.rfl⟩
  · have he := two_pos e
    have hp : (0:ℤ) < 2^p := by positivity
    rcases ha with ha | ha
    · have : (0:ℚ) < a := by exact_mod_cast lt_of_lt_of_le hp ha
      have : 0 < (a:ℚ) * 2^e := by positivity
      constructor <;> constructor <;> intro _ <;> linarith [hx.1, hq.1]
    · have : (a:ℚ) + 1 < 0 := by have : a + 1 < 0 := by omega
                                 exact_mod_cast this
      have := mul_neg_of_neg_of_pos this he
      constructor <;> constructor <;> intro _ <;> linarith [hx.2, hq.2]

/-- Both have the same top. -/
theorem top (h : StandsFor p x q) : Rounding.top x = Rounding.top q := by
  rcases h with rfl | ⟨a, e, ha, hx, hq⟩
  · rfl
  · have hp : (0:ℤ) < 2^p := by positivity
    rcases ha with ha | ha
    · rw [top_between (by omega) hx, top_between (by omega) hq]
    · have flip : ∀ {y : ℚ}, (a:ℚ) * 2^e < y ∧ y < (a + 1) * 2^e → ((-a-1 : ℤ) : ℚ) * 2^e < -y ∧ -y < (((-a-1 : ℤ) : ℚ) + 1) * 2^e := by
        rintro y ⟨h1, h2⟩; push_cast; exact ⟨by linarith, by linarith⟩
      rw [← top_neg x, ← top_neg q, top_between (a := -a-1) (by omega) (flip hx), top_between (a := -a-1) (by omega) (flip hq)]

theorem neg (h : StandsFor p x q) : StandsFor p (-x) (-q) := by
  rcases h with rfl | ⟨a, e, ha, hx, hq⟩
  · exact Or.inl rfl
  · refine Or.inr ⟨-a-1, e, by omega, ⟨?_, ?_⟩, ⟨?_, ?_⟩⟩ <;> push_cast <;> linarith [hx.1, hx.2, hq.1, hq.2]

/-- A tail: with M of more than p + 1 bits, 2·M ± 1 stands for every number less than 1 above or below M. -/
theorem of_tail {M : ℤ} (hM : 2^(p+1) ≤ M ∨ M ≤ -2^(p+1)) {e : ℤ} {d : ℚ} (hd : 0 < |d| ∧ |d| < 2^e) :
    StandsFor p (((2 * M + (if 0 < d then 1 else -1) : ℤ) : ℚ) * 2^(e-1)) ((M:ℚ) * 2^e + d) := by
  have he := two_pos e
  have hp : (1:ℤ) ≤ 2^p := one_le_pow₀ (by norm_num)
  have half : (2:ℚ)^(e-1) = 2^e / 2 := by rw [zpow_sub_one₀ (by norm_num)]; ring
  have hM' : 2 * 2^p ≤ M ∨ M ≤ -(2 * 2^p) := by rw [pow_succ] at hM; omega
  by_cases h : 0 < d
  · rw [ite_eq_left h, half]
    rw [abs_of_pos h] at hd
    refine Or.inr ⟨M, e, by omega, ⟨?_, ?_⟩, ⟨?_, ?_⟩⟩ <;> push_cast <;> linarith [hd.1, hd.2]
  · have h' : d < 0 := lt_of_le_of_ne (not_lt.mp h) (fun h0 => by rw [h0, abs_zero] at hd; exact absurd hd.1 (lt_irrefl _))
    rw [ite_eq_right h, half]
    rw [abs_of_neg h'] at hd
    refine Or.inr ⟨M - 1, e, by omega, ⟨?_, ?_⟩, ⟨?_, ?_⟩⟩ <;> push_cast <;> linarith [hd.1, hd.2]

end StandsFor

end Rounding
