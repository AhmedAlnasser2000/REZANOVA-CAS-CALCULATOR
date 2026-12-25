-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Dividing three digits by two with a precomputed reciprocal, as mathematics for any digit size B (step B2). The method is
Möller's and Granlund's (2011, Algorithm 5); the bounds here are derived anew, as exact sums of terms that are not negative. -/
import Mathlib.Tactic

namespace DivDigit

/-- **The candidate of three by two.** K = v + B is the reciprocal with its top digit, U = u₂·B + u₁ < d, and Q = K·u₂ + u₁ has the
digits q₁ and q₀. The remainder r of the quotient q₁ + 1 lies in a range of B² values. -/
theorem candidate3 {B d K u2 u1 u0 q0 q1 : ℤ} (hB : 0 < B) (hBd : B ≤ d) (hd : d < B^2) (hK1 : K * d ≤ B^3 - 1) (hK2 : B^3 - 1 < K * d + d)
    (hK : B ≤ K) (h2 : 0 ≤ u2) (h1 : 0 ≤ u1) (h1' : u1 < B) (h0 : 0 ≤ u0) (h0' : u0 < B) (hU : u2 * B + u1 < d)
    (hQ : K * u2 + u1 = q1 * B + q0) (hq : 0 ≤ q0) (hq' : q0 < B) :
    -d ≤ (u2 * B + u1) * B + u0 - (q1 + 1) * d ∧ q0 * B - B^2 < (u2 * B + u1) * B + u0 - (q1 + 1) * d ∧
      ((u2 * B + u1) * B + u0 - (q1 + 1) * d < B^2 - d ∨ (u2 * B + u1) * B + u0 - (q1 + 1) * d < q0 * B) := by
  obtain ⟨k, hk⟩ : ∃ k, K * d = B^3 - k := ⟨B^3 - K * d, by ring⟩
  have k1 : 1 ≤ k := by linarith
  have k2 : k ≤ d := by linarith
  set r := (u2 * B + u1) * B + u0 - (q1 + 1) * d with hr
  -- B·r, with the quotient put in.
  have i2 : B * r = u2 * k + u1 * (B^2 - d) + u0 * B + q0 * d - B * d := by
    have e1 : q1 * B = K * u2 + u1 - q0 := by linarith
    have e2 : B * r = B * ((u2 * B + u1) * B + u0) - (q1 * B + B) * d := by rw [hr]; ring
    rw [e2, e1]
    linear_combination (-u2) * hk
  have p1 : 0 ≤ u2 * k := mul_nonneg h2 (by linarith)
  have p2 : 0 ≤ u1 * (B^2 - d) := mul_nonneg h1 (by linarith)
  have p3 : 0 ≤ u0 * B := mul_nonneg h0 hB.le
  have d0 : 0 < d := by linarith
  refine ⟨?_, ?_, ?_⟩
  · have : B * (-d) ≤ B * r := by nlinarith [mul_nonneg hq d0.le]
    exact le_of_mul_le_mul_left this hB
  · have h3 : 0 < (B - q0) * (B^2 - d) := mul_pos (by linarith) (by linarith)
    have : B * (q0 * B - B^2) < B * r := by nlinarith
    exact lt_of_mul_lt_mul_left this hB.le
  · by_contra hc
    obtain ⟨c1, c2⟩ := not_or.mp hc
    have c1 := not_lt.mp c1; have c2 := not_lt.mp c2
    -- B²·r stays below (B² − d)² + d·q₀·B, a mean of B² − d and q₀·B times B².
    have m1 : 0 ≤ (d - 1 - (u2 * B + u1)) * k := mul_nonneg (by linarith) (by linarith)
    have m2 : 0 ≤ (B - 1 - u1) * ((K - B) * d) := mul_nonneg (by linarith) (mul_nonneg (by linarith) d0.le)
    have m3 : 0 ≤ (B - 1 - u0) * B^2 := mul_nonneg (by linarith) (by positivity)
    have m4 : 0 ≤ (d - k) * (d - B) := mul_nonneg (by linarith) (by linarith)
    have cert : (B^2 - d)^2 + q0 * B * d - B^2 - B^2 * r =
        (d - 1 - (u2 * B + u1)) * k + (B - 1 - u1) * ((K - B) * d) + (B - 1 - u0) * B^2 + (d - k) * (d - B) := by
      have i3 : B^2 * r = B * (u2 * k + u1 * (B^2 - d) + u0 * B + q0 * d - B * d) := by rw [← i2]; ring
      rw [i3]
      linear_combination (-(B - 1 - u1)) * hk
    have h4 : (B^2 - d) * (B^2 - d) ≤ (B^2 - d) * r := mul_le_mul_of_nonneg_left c1 (by linarith)
    have h5 : d * (q0 * B) ≤ d * r := mul_le_mul_of_nonneg_left c2 d0.le
    have h6 : 0 < B^2 := by positivity
    nlinarith

/-- What the two corrections make of a candidate remainder t that is held modulo N. The first one fires whenever t is negative,
and when it fires for nothing there is room to take it back. -/
theorem corrected3 {N d q1 t R : ℤ} (fire : Prop) [Decidable fire] (hd : N ≤ 2 * d) (hdN : d < N) (t1 : -d ≤ t) (t2 : t < N)
    (hR : R = if t < 0 then t + N else t) (f1 : t < 0 → fire) (f2 : 0 ≤ t → fire → t < N - d) :
    let q' := if fire then q1 - 1 else q1
    let R' := if fire then (R + d) % N else R
    let q'' := if d ≤ R' then q' + 1 else q'
    let R'' := if d ≤ R' then R' - d else R'
    q'' * d + R'' = q1 * d + t ∧ 0 ≤ R'' ∧ R'' < d := by
  intro q' R' q'' R''
  have hN : 0 < N := by linarith
  by_cases h0 : t < 0
  · have g := f1 h0
    have e : R = t + N := by rw [hR, ite_eq_left h0]
    have hr' : R' = t + d := by
      show (if fire then _ else _) = _
      rw [ite_eq_left g, e, show t + N + d = (t + d) + N * 1 by ring, Int.add_mul_emod_self_left]
      exact Int.emod_eq_of_lt (by linarith) (by linarith)
    have hq2 : q' = q1 - 1 := by show (if fire then _ else _) = _; rw [ite_eq_left g]
    have g2 : ¬ d ≤ R' := by rw [hr']; linarith
    have hr2 : R'' = t + d := by show (if d ≤ R' then _ else _) = _; rw [ite_eq_right g2, hr']
    have hq3 : q'' = q1 - 1 := by show (if d ≤ R' then _ else _) = _; rw [ite_eq_right g2, hq2]
    rw [hr2, hq3]; exact ⟨by ring, by linarith, by linarith⟩
  · have e : R = t := by rw [hR, ite_eq_right h0]
    have h0 := not_lt.mp h0
    by_cases g : fire
    · have t4 := f2 h0 g
      have hr' : R' = t + d := by
        show (if fire then _ else _) = _
        rw [ite_eq_left g, e]; exact Int.emod_eq_of_lt (by linarith) (by linarith)
      have hq2 : q' = q1 - 1 := by show (if fire then _ else _) = _; rw [ite_eq_left g]
      have g2 : d ≤ R' := by rw [hr']; linarith
      have hr2 : R'' = t := by show (if d ≤ R' then _ else _) = _; rw [ite_eq_left g2, hr']; ring
      have hq3 : q'' = q1 := by show (if d ≤ R' then _ else _) = _; rw [ite_eq_left g2, hq2]; ring
      rw [hr2, hq3]; exact ⟨by ring, h0, by linarith⟩
    · have hr' : R' = t := by show (if fire then _ else _) = _; rw [ite_eq_right g, e]
      have hq2 : q' = q1 := by show (if fire then _ else _) = _; rw [ite_eq_right g]
      by_cases g2 : d ≤ R'
      · have hr2 : R'' = t - d := by show (if d ≤ R' then _ else _) = _; rw [ite_eq_left g2, hr']
        have hq3 : q'' = q1 + 1 := by show (if d ≤ R' then _ else _) = _; rw [ite_eq_left g2, hq2]
        rw [hr'] at g2
        rw [hr2, hq3]; exact ⟨by ring, by linarith, by linarith⟩
      · have hr2 : R'' = t := by show (if d ≤ R' then _ else _) = _; rw [ite_eq_right g2, hr']
        have hq3 : q'' = q1 := by show (if d ≤ R' then _ else _) = _; rw [ite_eq_right g2, hq2]
        rw [hr'] at g2
        rw [hr2, hq3]; exact ⟨rfl, h0, not_le.mp g2⟩

/-- **The program of `div_3by2`,** with every operation modulo B or B²: the quotient and the remainder are exact.
q and q₀ are the digits of v·u₂ + (u₂·B + u₁), and R is the candidate remainder modulo B². -/
theorem three_by_two {B d v u2 u1 u0 q q0 R : ℕ} (hB : 0 < B) (hBd : B ≤ d) (hd : B * B ≤ 2 * d) (hdB : d < B * B) (h1 : u1 < B) (h0 : u0 < B)
    (hU : u2 * B + u1 < d) (hv : v + B = (B * B * B - 1) / d) (hq : q * B + q0 = v * u2 + (u2 * B + u1)) (hq0 : q0 < B)
    (hR : (R:ℤ) ≡ ((u2:ℤ) * B + u1) * B + u0 - (q + 1) * d [ZMOD ((B * B : ℕ) : ℤ)]) (hRB : R < B * B) :
    let a := if q0 * B ≤ R then ((q + 1) % B + (B - 1)) % B else (q + 1) % B
    let S := if q0 * B ≤ R then (R + d) % (B * B) else R
    let a' := if d ≤ S then (a + 1) % B else a
    let S' := if d ≤ S then S - d else S
    a' * d + S' = (u2 * B + u1) * B + u0 ∧ S' < d := by
  intro a S a' S'
  have d0 : 0 < d := by omega
  have hBBB : 1 ≤ B * B * B := Nat.mul_pos (Nat.mul_pos hB hB) hB
  have hK1 : (v + B) * d ≤ B * B * B - 1 := by rw [hv]; exact Nat.div_mul_le_self _ _
  have hK2 : B * B * B - 1 < (v + B) * d + d := by rw [hv]; exact Nat.lt_div_mul_add d0
  have zB : (0:ℤ) < B := by exact_mod_cast hB
  have zd0 : (0:ℤ) < d := by exact_mod_cast d0
  have zdB : (d:ℤ) < (B:ℤ)^2 := by have : (d:ℤ) < ((B * B : ℕ) : ℤ) := by exact_mod_cast hdB
                                   rw [sq]; exact_mod_cast this
  have z1 : ((v + B : ℕ) : ℤ) * d ≤ (B:ℤ)^3 - 1 := by
    have h : (v + B) * d + 1 ≤ B * B * B := by omega
    have : (((v + B) * d + 1 : ℕ) : ℤ) ≤ ((B * B * B : ℕ) : ℤ) := by exact_mod_cast h
    push_cast at this ⊢; linarith [show (B:ℤ)^3 = B * B * B by ring]
  have z2 : (B:ℤ)^3 - 1 < ((v + B : ℕ) : ℤ) * d + d := by
    have h : B * B * B < (v + B) * d + d + 1 := by omega
    have : ((B * B * B : ℕ) : ℤ) < (((v + B) * d + d + 1 : ℕ) : ℤ) := by exact_mod_cast h
    push_cast at this ⊢; linarith [show (B:ℤ)^3 = B * B * B by ring]
  have zQ : ((v + B : ℕ) : ℤ) * u2 + u1 = (q:ℤ) * B + q0 := by
    have : (v + B) * u2 + u1 = q * B + q0 := by rw [hq]; ring
    exact_mod_cast this
  obtain ⟨t1, t2, t3⟩ := candidate3 (B := B) (d := d) (K := (v + B : ℕ)) (u2 := u2) (u1 := u1) (u0 := u0) (q0 := q0) (q1 := q) zB
    (by exact_mod_cast hBd) zdB z1 z2 (by push_cast; linarith [Int.natCast_nonneg v]) (by positivity) (by positivity) (by exact_mod_cast h1)
    (by positivity) (by exact_mod_cast h0) (by exact_mod_cast hU) zQ (by positivity) (by exact_mod_cast hq0)
  set t : ℤ := ((u2:ℤ) * B + u1) * B + u0 - ((q:ℤ) + 1) * d with ht
  have eN : ((B * B : ℕ) : ℤ) = (B:ℤ)^2 := by push_cast; ring
  rw [eN] at hR
  have zN : (0:ℤ) < (B:ℤ)^2 := by positivity
  have zq0 : (q0:ℤ) * B < (B:ℤ)^2 := by rw [sq]; exact mul_lt_mul_of_pos_right (by exact_mod_cast hq0) zB
  have tN : t < (B:ℤ)^2 := by rcases t3 with h | h <;> linarith
  have zRB : (R:ℤ) < (B:ℤ)^2 := by rw [← eN]; exact_mod_cast hRB
  have rv : (R:ℤ) = if t < 0 then t + (B:ℤ)^2 else t := by
    have base : (R:ℤ) = t % (B:ℤ)^2 := by rw [← hR.eq]; exact (Int.emod_eq_of_lt (by positivity) zRB).symm
    rw [base]
    split
    · next hn => rw [← Int.add_mul_emod_self_left t ((B:ℤ)^2) 1, mul_one]
                 exact Int.emod_eq_of_lt (by linarith) (by linarith)
    · next hn => exact Int.emod_eq_of_lt (not_lt.mp hn) tN
  obtain ⟨g1, g2, g3⟩ := corrected3 (N := (B:ℤ)^2) (d := d) (q1 := (q:ℤ) + 1) (t := t) (R := R) (q0 * B ≤ R)
    (by rw [← eN]; exact_mod_cast hd) zdB t1 tN rv
    (fun hn => by have : (q0:ℤ) * B ≤ R := by rw [rv, ite_eq_left hn]; linarith
                  exact_mod_cast this)
    (fun hn hf => by
      have h : (q0:ℤ) * B ≤ R := by exact_mod_cast hf
      rw [rv, ite_eq_right (not_lt.mpr hn)] at h
      rcases t3 with h' | h' <;> linarith)
  -- The program takes the same branches, and its quotient is right modulo B.
  have eS : (S:ℤ) = if q0 * B ≤ R then ((R:ℤ) + d) % (B:ℤ)^2 else R := by
    show ((if q0 * B ≤ R then (R + d) % (B * B) else R : ℕ) : ℤ) = _
    by_cases g : q0 * B ≤ R
    · rw [ite_eq_left g, ite_eq_left g, ← eN]; push_cast; rfl
    · rw [ite_eq_right g, ite_eq_right g]
  rw [← eS] at g1 g2 g3
  set Q : ℤ := if q0 * B ≤ R then (q:ℤ) + 1 - 1 else (q:ℤ) + 1
  have cq1 : (((q + 1) % B : ℕ) : ℤ) ≡ (q:ℤ) + 1 [ZMOD B] := by push_cast; exact Int.mod_modEq _ _
  have ca : (a:ℤ) ≡ Q [ZMOD B] := by
    show ((if q0 * B ≤ R then ((q + 1) % B + (B - 1)) % B else (q + 1) % B : ℕ) : ℤ) ≡ (if q0 * B ≤ R then (q:ℤ) + 1 - 1 else (q:ℤ) + 1) [ZMOD B]
    by_cases g : q0 * B ≤ R
    · rw [ite_eq_left g, ite_eq_left g]
      have e1 : ((((q + 1) % B + (B - 1)) % B : ℕ) : ℤ) ≡ (((q + 1) % B : ℕ) : ℤ) + (B - 1) [ZMOD B] := by
        push_cast [Nat.cast_sub hB]; exact Int.mod_modEq _ _
      calc ((((q + 1) % B + (B - 1)) % B : ℕ) : ℤ) ≡ (((q + 1) % B : ℕ) : ℤ) + (B - 1) [ZMOD B] := e1
        _ ≡ ((q:ℤ) + 1) + (B - 1) [ZMOD B] := cq1.add_right _
        _ ≡ (q:ℤ) + 1 - 1 [ZMOD B] := Int.modEq_iff_dvd.mpr ⟨-1, by ring⟩
    · rw [ite_eq_right g, ite_eq_right g]; exact cq1
  have aB : a < B := by
    show (if q0 * B ≤ R then ((q + 1) % B + (B - 1)) % B else (q + 1) % B) < B
    split <;> exact Nat.mod_lt _ hB
  have b2 : d ≤ S ↔ (d:ℤ) ≤ S := by norm_cast
  have eS' : (S':ℤ) = if (d:ℤ) ≤ S then (S:ℤ) - d else S := by
    show ((if d ≤ S then S - d else S : ℕ) : ℤ) = _
    by_cases g : d ≤ S
    · rw [ite_eq_left g, ite_eq_left (b2.mp g), Nat.cast_sub g]
    · rw [ite_eq_right g, ite_eq_right (mt b2.mpr g)]
  have ca' : (a':ℤ) ≡ (if (d:ℤ) ≤ S then Q + 1 else Q) [ZMOD B] := by
    show ((if d ≤ S then (a + 1) % B else a : ℕ) : ℤ) ≡ _ [ZMOD B]
    by_cases g : d ≤ S
    · rw [ite_eq_left g, ite_eq_left (b2.mp g)]; push_cast
      exact (Int.mod_modEq _ _).trans (ca.add_right 1)
    · rw [ite_eq_right g, ite_eq_right (mt b2.mpr g)]; exact ca
  rw [← eS'] at g1 g2 g3
  set Q' : ℤ := if (d:ℤ) ≤ S then Q + 1 else Q
  have aB' : a' < B := by
    show (if d ≤ S then (a + 1) % B else a) < B
    split; exacts [Nat.mod_lt _ hB, aB]
  -- The exact quotient is a digit, so it is the program's.
  have hv' : Q' * d + S' = ((u2:ℤ) * B + u1) * B + u0 := by rw [g1, ht]; ring
  have uB : ((u2:ℤ) * B + u1) * B + u0 < d * B := by
    have : (u2 * B + u1) * B + u0 < d * B := by
      calc (u2 * B + u1) * B + u0 < (u2 * B + u1) * B + B := by omega
        _ = (u2 * B + u1 + 1) * B := by ring
        _ ≤ d * B := Nat.mul_le_mul_right _ hU
    exact_mod_cast this
  have Q0 : 0 ≤ Q' := by
    by_contra hc
    have : Q' * d ≤ -1 * d := mul_le_mul_of_nonneg_right (by linarith [Int.add_one_le_iff.mpr (not_le.mp hc)]) zd0.le
    have : (0:ℤ) ≤ ((u2:ℤ) * B + u1) * B + u0 := by positivity
    linarith
  have Q1 : Q' < B := by
    by_contra hc
    have : (B:ℤ) * d ≤ Q' * d := mul_le_mul_of_nonneg_right (not_lt.mp hc) zd0.le
    linarith [mul_comm (d:ℤ) B]
  have eq : (a':ℤ) = Q' := by
    have h := ca'.eq
    rwa [Int.emod_eq_of_lt (by positivity) (by exact_mod_cast aB'), Int.emod_eq_of_lt Q0 Q1] at h
  constructor
  · rw [← eq] at hv'; exact_mod_cast hv'
  · exact_mod_cast g3

/-- The sum v·u₂ + (u₂·B + u₁) has two digits. -/
theorem sum_fits {B d v u2 u1 : ℕ} (hB : 0 < B) (hv : v + B = (B * B * B - 1) / d) (hU : u2 * B + u1 < d) :
    v * u2 + (u2 * B + u1) < B * B := by
  have hK1 : (v + B) * d ≤ B * B * B - 1 := by rw [hv]; exact Nat.div_mul_le_self _ _
  have hBBB : 1 ≤ B * B * B := Nat.mul_pos (Nat.mul_pos hB hB) hB
  have h1 : (v + B) * (u2 * B + u1) ≤ (v + B) * d := Nat.mul_le_mul_left _ hU.le
  have h2 : (v * u2 + (u2 * B + u1)) * B ≤ (v + B) * (u2 * B + u1) := by
    have e : (v + B) * (u2 * B + u1) = (v * u2 + (u2 * B + u1)) * B + v * u1 := by ring
    omega
  have h3 : (v * u2 + (u2 * B + u1)) * B < B * B * B := by omega
  exact Nat.lt_of_mul_lt_mul_right h3

/-- The remainder that the program builds in three steps, modulo B². -/
theorem rest_congr {B d1 d0 u2 u1 u0 q r1 x y : ℤ} (h1 : r1 ≡ u1 - d1 * q [ZMOD B]) (hx : x ≡ (r1 * B + u0) - (d1 * B + d0) [ZMOD B * B])
    (hy : y ≡ x - d0 * q [ZMOD B * B]) : y ≡ (u2 * B + u1) * B + u0 - (q + 1) * (d1 * B + d0) [ZMOD B * B] := by
  obtain ⟨c, hc⟩ := (Int.modEq_iff_dvd.mp h1)
  obtain ⟨e, he⟩ := (Int.modEq_iff_dvd.mp hx)
  obtain ⟨f, hf⟩ := (Int.modEq_iff_dvd.mp hy)
  apply Int.modEq_iff_dvd.mpr
  exact ⟨u2 + c + e + f, by linear_combination B * hc + he + hf⟩


/-! ### The reciprocal of two digits

`reciprocal_3by2` starts with the reciprocal of the high digit and corrects it for the low digit, at most twice in each of
two stages. -/

/-- After the first stage: v is the largest number with (B + v)·d₁ + d₀ < B², and p is what it leaves, modulo B. -/
def Middle (B d1 d0 v p : ℕ) : Prop := v < B ∧ p < B ∧ B ≤ p + d1 ∧ (B + v) * d1 + d0 + B = B * B + p

/-- The first stage, as the program takes it. -/
theorem middle_stage {B d1 d0 v : ℕ} (h2 : B ≤ 2 * d1) (hd1 : d1 < B) (hd0 : d0 < B) (hv : v + B = (B * B - 1) / d1) :
    let p := (d1 * v % B + d0) % B
    (¬ p < d0 → Middle B d1 d0 v p) ∧
    (p < d0 → ¬ d1 ≤ p → 1 ≤ v ∧ Middle B d1 d0 (v - 1) ((p + (B - d1)) % B)) ∧
    (p < d0 → d1 ≤ p → 2 ≤ v ∧ Middle B d1 d0 (v - 2) ((p - d1 + (B - d1)) % B)) := by
  have hB : 0 < B := by omega
  have hd : 0 < d1 := by omega
  have hBB : B ≤ B * B := Nat.le_mul_of_pos_left _ hB
  -- k = B² − (B + v)·d₁ lies between 1 and d₁.
  have h3 : (v + B) * d1 ≤ B * B - 1 := by rw [hv]; exact Nat.div_mul_le_self _ _
  have h4 : B * B - 1 < (v + B) * d1 + d1 := by
    have := Nat.lt_div_mul_add (a := B * B - 1) hd
    rwa [← hv] at this
  obtain ⟨k, hk⟩ : ∃ k, (v + B) * d1 + k = B * B := ⟨B * B - (v + B) * d1, by omega⟩
  have k1 : 1 ≤ k := by omega
  have k2 : k ≤ d1 := by omega
  have e1 : (v + B) * d1 = d1 * v + B * d1 := by ring
  obtain ⟨c, hc⟩ : ∃ c, B = c + d1 + 1 := ⟨B - d1 - 1, by omega⟩
  have e2 : B * B = B * c + B * d1 + B := by nth_rewrite 2 [hc]; ring
  have hmod : d1 * v % B = B - k := by
    rw [show d1 * v = B * c + (B - k) by omega, Nat.mul_add_mod, Nat.mod_eq_of_lt (by omega)]
  have vB : v < B := by
    by_contra hc'
    have : B * d1 ≤ v * d1 := Nat.mul_le_mul_right _ (not_lt.mp hc')
    have : B * B ≤ B * (2 * d1) := Nat.mul_le_mul_left _ h2
    have : B * (2 * d1) = B * d1 + B * d1 := by ring
    have : d1 * v = v * d1 := Nat.mul_comm _ _
    omega
  intro p
  have hp : p = (B - k + d0) % B := by show (d1 * v % B + d0) % B = _; rw [hmod]
  by_cases h : d0 < k
  · -- Nothing to correct.
    have hp : p = B - k + d0 := by rw [hp, Nat.mod_eq_of_lt (by omega)]
    refine ⟨fun _ => ⟨vB, by omega, by omega, ?_⟩, fun h' => by omega, fun h' => by omega⟩
    rw [Nat.add_comm B v, hp]; omega
  · have hp : p = d0 - k := by
      rw [hp, show B - k + d0 = d0 - k + B by omega, Nat.add_mod_right, Nat.mod_eq_of_lt (by omega)]
    have v1 : 1 ≤ v := by
      by_contra hc'
      have : d1 * v = 0 := by rw [show v = 0 by omega, Nat.mul_zero]
      omega
    obtain ⟨w, rfl⟩ : ∃ w, v = w + 1 := ⟨v - 1, by omega⟩
    have e3 : d1 * (w + 1) = d1 * w + d1 := by ring
    refine ⟨fun h' => by omega, fun _ h' => ⟨v1, by omega, Nat.mod_lt _ hB, ?_, ?_⟩, fun _ h' => ?_⟩
    · rw [Nat.mod_eq_of_lt (by omega)]; omega
    · rw [Nat.mod_eq_of_lt (by omega), hp, show (B + (w + 1 - 1)) * d1 = B * d1 + d1 * w by rw [Nat.add_sub_cancel]; ring]; omega
    · have w1 : 1 ≤ w := by
        by_contra hc'
        have : d1 * w = 0 := by rw [show w = 0 by omega, Nat.mul_zero]
        omega
      obtain ⟨u, rfl⟩ : ∃ u, w = u + 1 := ⟨w - 1, by omega⟩
      have e4 : d1 * (u + 1) = d1 * u + d1 := by ring
      refine ⟨by omega, by omega, Nat.mod_lt _ hB, ?_, ?_⟩
      · rw [Nat.mod_eq_of_lt (by omega)]; omega
      · rw [Nat.mod_eq_of_lt (by omega), hp, show (B + (u + 1 + 1 - 2)) * d1 = B * d1 + d1 * u by rw [show u + 1 + 1 - 2 = u by omega]; ring]; omega

/-- What makes v the reciprocal. -/
theorem reciprocal_of {B d v : ℕ} (hd : 0 < d) (h1 : (B + v) * d < B * B * B) (h2 : B * B * B ≤ (B + v) * d + d) :
    v + B = (B * B * B - 1) / d := by
  symm; rw [Nat.div_eq_iff hd, Nat.add_comm v B]
  constructor
  · omega
  · omega

/-- The second stage, as the program takes it. -/
theorem low_stage {B d1 d0 v p t1 t0 : ℕ} (h2 : B ≤ 2 * d1) (hd1 : d1 < B) (hd0 : d0 < B) (hm : Middle B d1 d0 v p)
    (ht : v * d0 = t1 * B + t0) (h0 : t0 < B) :
    let d := d1 * B + d0
    let p' := (p + t1) % B
    (¬ p' < t1 → v + B = (B * B * B - 1) / d) ∧
    (p' < t1 → ¬ d ≤ p' * B + t0 → 1 ≤ v ∧ v - 1 + B = (B * B * B - 1) / d) ∧
    (p' < t1 → d ≤ p' * B + t0 → 2 ≤ v ∧ v - 2 + B = (B * B * B - 1) / d) := by
  intro d p'
  obtain ⟨vB, pB, hp1, hm⟩ := hm
  have hB : 0 < B := by omega
  have hd : 0 < d := by show 0 < d1 * B + d0; have := Nat.mul_pos (show 0 < d1 by omega) hB; omega
  have d2 : B * B ≤ 2 * d := by
    calc B * B ≤ 2 * d1 * B := Nat.mul_le_mul_right _ h2
      _ ≤ 2 * d := by show _ ≤ 2 * (d1 * B + d0); rw [Nat.mul_assoc]; omega
  have hdB : d + 1 ≤ B * B := by
    calc d + 1 ≤ d1 * B + B := by show d1 * B + d0 + 1 ≤ _; omega
      _ = (d1 + 1) * B := by ring
      _ ≤ B * B := Nat.mul_le_mul_right _ hd1
  -- (B + v)·d in terms of p: S = B³ − (B + v)·d = B·(B − p) − (t₁·B + t₀).
  have key : (B + v) * d + B * B = B * B * B + (p * B + t1 * B + t0) := by
    have : (B + v) * d + B * B = ((B + v) * d1 + d0 + B) * B + v * d0 := by show (B + v) * (d1 * B + d0) + B * B = _; ring
    rw [this, hm, ht]; ring
  have hBp : B * B ≤ p * B + d1 * B := by rw [← Nat.add_mul]; exact Nat.mul_le_mul_right _ hp1
  have hdd : d = d1 * B + d0 := rfl
  have t1B : t1 < B := by
    by_contra hc
    have h3 : B * B ≤ t1 * B := Nat.mul_le_mul_right _ (not_lt.mp hc)
    have h4 : v * d0 ≤ B * d0 := Nat.mul_le_mul_right _ vB.le
    have h5 : B * d0 < B * B := Nat.mul_lt_mul_of_pos_left hd0 hB
    omega
  -- One step down.
  have down : ∀ {w : ℕ}, 1 ≤ w → (B + (w - 1)) * d + d = (B + w) * d := by
    intro w hw
    obtain ⟨u, rfl⟩ : ∃ u, w = u + 1 := ⟨w - 1, by omega⟩
    rw [Nat.add_sub_cancel]; ring
  -- A number that is too big is not 0.
  have pos : ∀ {w : ℕ}, B * B * B ≤ (B + w) * d → 1 ≤ w := by
    intro w hw
    by_contra hc
    rw [show w = 0 by omega, Nat.add_zero] at hw
    have : B * (d + 1) ≤ B * (B * B) := Nat.mul_le_mul_left _ hdB
    have e1 : B * (B * B) = B * B * B := by ring
    have e2 : B * (d + 1) = B * d + B := by ring
    omega
  by_cases h : p + t1 < B
  · -- No carry.
    have hp' : p' = p + t1 := Nat.mod_eq_of_lt h
    refine ⟨fun _ => reciprocal_of hd ?_ (by omega), fun h' => by omega, fun h' => by omega⟩
    have : (p + t1 + 1) * B ≤ B * B := Nat.mul_le_mul_right _ h
    have e1 : (p + t1 + 1) * B = p * B + t1 * B + B := by ring
    omega
  · have hp' : p' = p + t1 - B := by
      show (p + t1) % B = _
      rw [show p + t1 = p + t1 - B + B by omega, Nat.add_mod_right, Nat.mod_eq_of_lt (by omega)]; omega
    have key' : (B + v) * d = B * B * B + (p' * B + t0) := by
      have : p * B + t1 * B = p' * B + B * B := by rw [← Nat.add_mul, ← Nat.add_mul, hp']; congr 1; omega
      omega
    have v1 := pos (w := v) (by omega)
    have s1 := down v1
    have hp2 : p' * B + t0 < B * B := by
      calc p' * B + t0 < p' * B + B := by omega
        _ = (p' + 1) * B := by ring
        _ ≤ B * B := Nat.mul_le_mul_right _ (Nat.mod_lt _ hB)
    refine ⟨fun h' => by omega, fun _ h' => ⟨v1, reciprocal_of hd (by omega) (by omega)⟩, fun _ h' => ?_⟩
    have v2 := pos (w := v - 1) (by omega)
    have s2 := down v2
    rw [show v - 1 - 1 = v - 2 by omega] at s2
    exact ⟨by omega, reciprocal_of hd (by omega) (by omega)⟩

end DivDigit
