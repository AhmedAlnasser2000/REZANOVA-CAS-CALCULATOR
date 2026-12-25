-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Dividing two digits by one with a precomputed reciprocal, as mathematics for any digit size B (step B2). The method and the
bounds of the candidate remainder are Möller's and Granlund's ("Improved division by invariant integers", 2011, Algorithm 4);
the proof here is our own. No Rust. -/
import Mathlib.Tactic

namespace DivDigit

/-- The candidate: with K = ⌊(B² − 1) / d⌋, P = K·u₁ + u₀, and the remainder r that belongs to the quotient ⌊P / B⌋ + 1. -/
theorem candidate {B d K u1 u0 q0 q1 : ℤ} (hd : 0 < d) (hdB : d < B) (hK1 : K * d ≤ B^2 - 1) (hK2 : B^2 - 1 < K * d + d)
    (h1 : 0 ≤ u1) (h1' : u1 < d) (h0 : 0 ≤ u0) (h0' : u0 < B) (hP : K * u1 + u0 = q1 * B + q0) (hq : 0 ≤ q0) (hq' : q0 < B) :
    -d ≤ (u1 * B + u0) - (q1 + 1) * d ∧ q0 - B < (u1 * B + u0) - (q1 + 1) * d ∧
      ((u1 * B + u0) - (q1 + 1) * d < B - d ∨ (u1 * B + u0) - (q1 + 1) * d < q0) := by
  have hB : 0 < B := by linarith
  obtain ⟨k, hk⟩ : ∃ k, K * d = B^2 - k := ⟨B^2 - K * d, by ring⟩
  have k1 : 1 ≤ k := by linarith
  have k2 : k ≤ d := by linarith
  set r := (u1 * B + u0) - (q1 + 1) * d with hr
  -- B·r, with the quotient put in.
  have key : B * r = u1 * k + u0 * (B - d) + q0 * d - B * d := by
    have e1 : q1 * B = K * u1 + u0 - q0 := by linarith
    have : B * r = B * (u1 * B + u0) - (q1 * B + B) * d := by rw [hr]; ring
    rw [this, e1]
    have : (K * u1 + u0 - q0 + B) * d = u1 * (K * d) + (u0 - q0 + B) * d := by ring
    rw [this, hk]; ring
  have p1 : 0 ≤ u1 * k := mul_nonneg h1 (by linarith)
  have p2 : 0 ≤ u0 * (B - d) := mul_nonneg h0 (by linarith)
  have p3 : 0 ≤ q0 * d := mul_nonneg hq hd.le
  refine ⟨?_, ?_, ?_⟩
  · by_contra hc
    have : B * r ≤ B * (-d - 1) := mul_le_mul_of_nonneg_left (by linarith [Int.add_one_le_iff.mpr (not_le.mp hc)]) hB.le
    nlinarith
  · by_contra hc
    have h2 : B * r ≤ B * (q0 - B) := mul_le_mul_of_nonneg_left (not_lt.mp hc) hB.le
    have h3 : 0 < (B - q0) * (B - d) := mul_pos (by linarith) (by linarith)
    nlinarith
  · by_contra hc
    obtain ⟨c1, c2⟩ := not_or.mp hc
    have c1 := not_lt.mp c1; have c2 := not_lt.mp c2
    -- B·r is below (B − d)² + d·q₀, a mean of B − d and q₀ times B.
    have h2 : u1 * k ≤ (d - 1) * d := mul_le_mul (by linarith) k2 (by linarith) (by linarith)
    have h3 : u0 * (B - d) ≤ (B - 1) * (B - d) := mul_le_mul_of_nonneg_right (by linarith) (by linarith)
    have h4 : (B - d) * (B - d) ≤ (B - d) * r := mul_le_mul_of_nonneg_left c1 (by linarith)
    have h5 : d * q0 ≤ d * r := mul_le_mul_of_nonneg_left c2 hd.le
    nlinarith

/-- What the two corrections make of the candidate. `r` is the candidate remainder modulo B, as the program holds it. -/
theorem corrected {B d q0 q1 t r : ℤ} (hd : B ≤ 2 * d) (hdB : d < B) (hq' : q0 < B)
    (t1 : -d ≤ t) (t2 : q0 - B < t) (t3 : t < B - d ∨ t < q0) (hr : r = if t < 0 then t + B else t) :
    let q' := if q0 < r then q1 - 1 else q1
    let r' := if q0 < r then (r + d) % B else r
    let q'' := if d ≤ r' then q' + 1 else q'
    let r'' := if d ≤ r' then r' - d else r'
    q'' * d + r'' = q1 * d + t ∧ 0 ≤ r'' ∧ r'' < d ∧ 0 ≤ r ∧ r < B := by
  intro q' r' q'' r''
  have hB : 0 < B := by linarith
  by_cases h0 : t < 0
  · -- The candidate is one too high.
    have e : r = t + B := by rw [hr, ite_eq_left h0]
    have g : q0 < r := by linarith
    have e2 : (r + d) % B = t + d := by
      rw [e, show t + B + d = (t + d) + B * 1 by ring, Int.add_mul_emod_self_left]
      exact Int.emod_eq_of_lt (by linarith) (by linarith)
    have hr' : r' = t + d := by show (if q0 < r then _ else _) = _; rw [ite_eq_left g, e2]
    have hq2 : q' = q1 - 1 := by show (if q0 < r then _ else _) = _; rw [ite_eq_left g]
    have g2 : ¬ d ≤ r' := by rw [hr']; linarith
    have hr2 : r'' = t + d := by show (if d ≤ r' then _ else _) = _; rw [ite_eq_right g2, hr']
    have hq3 : q'' = q1 - 1 := by show (if d ≤ r' then _ else _) = _; rw [ite_eq_right g2, hq2]
    rw [hr2, hq3, e]; exact ⟨by ring, by linarith, by linarith, by linarith, by linarith⟩
  · have e : r = t := by rw [hr, ite_eq_right h0]
    have h0 := not_lt.mp h0
    by_cases g : q0 < r
    · -- Taken back for nothing, and then added again.
      have t4 : t < B - d := by rcases t3 with h | h; exacts [h, by linarith]
      have e2 : (r + d) % B = t + d := by rw [e]; exact Int.emod_eq_of_lt (by linarith) (by linarith)
      have hr' : r' = t + d := by show (if q0 < r then _ else _) = _; rw [ite_eq_left g, e2]
      have hq2 : q' = q1 - 1 := by show (if q0 < r then _ else _) = _; rw [ite_eq_left g]
      have g2 : d ≤ r' := by rw [hr']; linarith
      have hr2 : r'' = t := by show (if d ≤ r' then _ else _) = _; rw [ite_eq_left g2, hr']; ring
      have hq3 : q'' = q1 := by show (if d ≤ r' then _ else _) = _; rw [ite_eq_left g2, hq2]; ring
      rw [hr2, hq3, e]; exact ⟨by ring, h0, by linarith, h0, by linarith⟩
    · have hr' : r' = t := by show (if q0 < r then _ else _) = _; rw [ite_eq_right g, e]
      have hq2 : q' = q1 := by show (if q0 < r then _ else _) = _; rw [ite_eq_right g]
      have tB : t < B := by rcases t3 with h | h <;> linarith
      by_cases g2 : d ≤ r'
      · have hr2 : r'' = t - d := by show (if d ≤ r' then _ else _) = _; rw [ite_eq_left g2, hr']
        have hq3 : q'' = q1 + 1 := by show (if d ≤ r' then _ else _) = _; rw [ite_eq_left g2, hq2]
        rw [hr'] at g2
        rw [hr2, hq3, e]; exact ⟨by ring, by linarith, by linarith, h0, tB⟩
      · have hr2 : r'' = t := by show (if d ≤ r' then _ else _) = _; rw [ite_eq_right g2, hr']
        have hq3 : q'' = q1 := by show (if d ≤ r' then _ else _) = _; rw [ite_eq_right g2, hq2]
        rw [hr'] at g2
        rw [hr2, hq3, e]; exact ⟨rfl, h0, not_le.mp g2, h0, tB⟩

/-- The sum of the product with u₁ and one more on top, in two digits. -/
theorem digits {B P h l : ℕ} (hB : 0 < B) (hs : h * B + l = (P + B) % (B * B)) (hl : l < B) :
    l = P % B ∧ h = (P / B + 1) % B := by
  have e : (P + B) % (B * B) = (P / B + 1) % B * B + P % B := by
    rw [Nat.mod_mul, Nat.add_mod_right, Nat.add_div_right _ hB]; ring
  rw [e] at hs
  have hm := Nat.mod_lt P hB
  have h1 : l = P % B := by
    have := congrArg (· % B) hs
    simp only [Nat.add_mod, Nat.mul_mod_left, zero_add, Nat.mod_mod] at this
    rwa [Nat.mod_eq_of_lt hl] at this
  refine ⟨h1, ?_⟩
  rw [h1] at hs
  exact Nat.eq_of_mul_eq_mul_right hB (Nat.add_right_cancel hs)

/-- **The program of `div_2by1`,** with every operation modulo B: the quotient and the remainder are exact. -/
theorem two_by_one {B d v u1 u0 h l r0 : ℕ} (hd : B ≤ 2 * d) (hdB : d < B) (hu : u1 < d) (h0 : u0 < B)
    (hv : v + B = (B * B - 1) / d) (hs : h * B + l = (v * u1 + ((u1 + 1) * B + u0)) % (B * B)) (hl : l < B) (hh : h < B)
    (hr : r0 = (u0 + (B - h * d % B)) % B) :
    let q := if l < r0 then (h + (B - 1)) % B else h
    let r := if l < r0 then (r0 + d) % B else r0
    let q' := if d ≤ r then (q + 1) % B else q
    let r' := if d ≤ r then r - d else r
    q' * d + r' = u1 * B + u0 ∧ r' < d := by
  intro q r q' r'
  have hB : 0 < B := by omega
  have d0 : 0 < d := by omega
  have hBB : 1 ≤ B * B := Nat.mul_pos hB hB
  -- K = v + B and P = K·u₁ + u₀.
  have hK1 : (v + B) * d ≤ B * B - 1 := by rw [hv]; exact Nat.div_mul_le_self _ _
  have hK2 : B * B - 1 < (v + B) * d + d := by rw [hv]; exact Nat.lt_div_mul_add d0
  have hP : v * u1 + ((u1 + 1) * B + u0) = ((v + B) * u1 + u0) + B := by ring
  rw [hP] at hs
  obtain ⟨e1, e2⟩ := digits hB hs hl
  set P := (v + B) * u1 + u0 with hPd
  have hm := Nat.mod_lt P hB
  have hdm := Nat.div_add_mod P B
  -- Over the integers.
  have z1 : ((v + B : ℕ) : ℤ) * d ≤ (B:ℤ)^2 - 1 := by
    have : (v + B) * d + 1 ≤ B * B := by omega
    have : (((v + B) * d + 1 : ℕ) : ℤ) ≤ ((B * B : ℕ) : ℤ) := by exact_mod_cast this
    push_cast at this ⊢; nlinarith
  have z2 : (B:ℤ)^2 - 1 < ((v + B : ℕ) : ℤ) * d + d := by
    have : B * B < (v + B) * d + d + 1 := by omega
    have : ((B * B : ℕ) : ℤ) < (((v + B) * d + d + 1 : ℕ) : ℤ) := by exact_mod_cast this
    push_cast at this ⊢; nlinarith
  have zP : ((v + B : ℕ) : ℤ) * u1 + u0 = ((P / B : ℕ) : ℤ) * B + ((P % B : ℕ) : ℤ) := by
    have : ((v + B) * u1 + u0 : ℕ) = P / B * B + P % B := by rw [← hPd, mul_comm (P / B)]; exact hdm.symm
    exact_mod_cast this
  obtain ⟨t1, t2, t3⟩ := candidate (B := B) (d := d) (K := (v + B : ℕ)) (u1 := u1) (u0 := u0) (q0 := (P % B : ℕ)) (q1 := (P / B : ℕ))
    (by exact_mod_cast d0) (by exact_mod_cast hdB) z1 z2 (by positivity) (by exact_mod_cast hu) (by positivity) (by exact_mod_cast h0) zP
    (by positivity) (by exact_mod_cast hm)
  set t : ℤ := ((u1:ℤ) * B + u0) - (((P / B : ℕ) : ℤ) + 1) * d with ht
  have zB : (0:ℤ) < B := by exact_mod_cast hB
  have zdB : (d:ℤ) < B := by exact_mod_cast hdB
  have zd2 : (B:ℤ) ≤ 2 * d := by exact_mod_cast hd
  have zm : ((P % B : ℕ) : ℤ) < B := by exact_mod_cast hm
  -- h is ⌊P / B⌋ + 1 modulo B.
  have ch : (h:ℤ) ≡ ((P / B : ℕ) : ℤ) + 1 [ZMOD B] := by
    have : (h:ℤ) = (((P / B : ℕ) : ℤ) + 1) % B := by rw [e2]; push_cast; rfl
    rw [this]; exact Int.mod_modEq _ _
  have cr : (r0:ℤ) ≡ t [ZMOD B] := by
    have hlt := Nat.mod_lt (h * d) hB
    have e3 : (r0:ℤ) = ((u0:ℤ) + (B - ((h * d % B : ℕ) : ℤ))) % B := by rw [hr]; push_cast [Nat.cast_sub hlt.le]; rfl
    have c1 : ((h * d % B : ℕ) : ℤ) ≡ (h:ℤ) * d [ZMOD B] := by push_cast; exact Int.mod_modEq _ _
    calc (r0:ℤ) ≡ (u0:ℤ) + (B - ((h * d % B : ℕ) : ℤ)) [ZMOD B] := by rw [e3]; exact Int.mod_modEq _ _
      _ ≡ (u0:ℤ) + (B - (h:ℤ) * d) [ZMOD B] := Int.ModEq.add_left _ (Int.ModEq.sub_left _ c1)
      _ ≡ (u0:ℤ) + (B - (((P / B : ℕ) : ℤ) + 1) * d) [ZMOD B] := Int.ModEq.add_left _ (Int.ModEq.sub_left _ (ch.mul_right _))
      _ ≡ t [ZMOD B] := by
        rw [ht]; apply Int.modEq_iff_dvd.mpr; exact ⟨u1 - 1, by ring⟩
  have r0B : (r0:ℤ) < B := by exact_mod_cast (hr ▸ Nat.mod_lt _ hB)
  have rv : (r0:ℤ) = if t < 0 then t + B else t := by
    have base : (r0:ℤ) = t % B := by rw [← cr.eq]; exact (Int.emod_eq_of_lt (by positivity) r0B).symm
    rw [base]
    split
    · next hn => rw [← Int.add_mul_emod_self_left t B 1, mul_one]; exact Int.emod_eq_of_lt (by linarith) (by linarith)
    · next hn => exact Int.emod_eq_of_lt (not_lt.mp hn) (by rcases t3 with h' | h' <;> linarith)
  obtain ⟨f1, f2, f3, _, _⟩ := corrected (B := B) (d := d) (q0 := (P % B : ℕ)) (q1 := ((P / B : ℕ) : ℤ) + 1) (t := t) (r := r0) zd2 zdB zm t1 t2 t3 rv
  -- The program takes the same branches.
  have b1 : l < r0 ↔ ((P % B : ℕ) : ℤ) < r0 := by rw [e1]; norm_cast
  have er : (r:ℤ) = if ((P % B : ℕ) : ℤ) < r0 then ((r0:ℤ) + d) % B else r0 := by
    show ((if l < r0 then (r0 + d) % B else r0 : ℕ) : ℤ) = _
    by_cases g : l < r0
    · rw [ite_eq_left g, ite_eq_left (b1.mp g)]; push_cast; rfl
    · rw [ite_eq_right g, ite_eq_right (mt b1.mpr g)]
  have cq : (q:ℤ) ≡ (if ((P % B : ℕ) : ℤ) < r0 then ((P / B : ℕ) : ℤ) + 1 - 1 else ((P / B : ℕ) : ℤ) + 1) [ZMOD B] := by
    show ((if l < r0 then (h + (B - 1)) % B else h : ℕ) : ℤ) ≡ _ [ZMOD B]
    by_cases g : l < r0
    · rw [ite_eq_left g, ite_eq_left (b1.mp g)]
      push_cast [Nat.cast_sub hB]
      calc ((h:ℤ) + (B - 1)) % B ≡ (h:ℤ) + (B - 1) [ZMOD B] := Int.mod_modEq _ _
        _ ≡ (((P / B : ℕ) : ℤ) + 1) + (B - 1) [ZMOD B] := ch.add_right _
        _ ≡ _ [ZMOD B] := Int.modEq_iff_dvd.mpr ⟨-1, by push_cast; ring⟩
    · rw [ite_eq_right g, ite_eq_right (mt b1.mpr g)]; exact ch
  rw [← er] at f1 f2 f3
  set Q : ℤ := if ((P % B : ℕ) : ℤ) < r0 then ((P / B : ℕ) : ℤ) + 1 - 1 else ((P / B : ℕ) : ℤ) + 1
  have b2 : d ≤ r ↔ (d:ℤ) ≤ r := by norm_cast
  have qB : q < B := by
    show (if l < r0 then (h + (B - 1)) % B else h) < B
    split; exacts [Nat.mod_lt _ hB, hh]
  have er' : (r':ℤ) = if (d:ℤ) ≤ r then (r:ℤ) - d else r := by
    show ((if d ≤ r then r - d else r : ℕ) : ℤ) = _
    by_cases g : d ≤ r
    · rw [ite_eq_left g, ite_eq_left (b2.mp g), Nat.cast_sub g]
    · rw [ite_eq_right g, ite_eq_right (mt b2.mpr g)]
  have cq' : (q':ℤ) ≡ (if (d:ℤ) ≤ r then Q + 1 else Q) [ZMOD B] := by
    show ((if d ≤ r then (q + 1) % B else q : ℕ) : ℤ) ≡ _ [ZMOD B]
    by_cases g : d ≤ r
    · rw [ite_eq_left g, ite_eq_left (b2.mp g)]; push_cast
      exact (Int.mod_modEq _ _).trans (cq.add_right 1)
    · rw [ite_eq_right g, ite_eq_right (mt b2.mpr g)]; exact cq
  rw [← er'] at f1 f2 f3
  set Q' : ℤ := if (d:ℤ) ≤ r then Q + 1 else Q
  have qB' : q' < B := by
    show (if d ≤ r then (q + 1) % B else q) < B
    split; exacts [Nat.mod_lt _ hB, qB]
  -- The exact quotient is a digit, so it is the program's.
  have hU : Q' * d + r' = (u1:ℤ) * B + u0 := by rw [f1, ht]; ring
  have zd0 : (0:ℤ) < d := by exact_mod_cast d0
  have uB : (u1:ℤ) * B + u0 < d * B := by
    have : u1 * B + u0 < d * B := by
      calc u1 * B + u0 < u1 * B + B := by omega
        _ = (u1 + 1) * B := by ring
        _ ≤ d * B := Nat.mul_le_mul_right _ hu
    exact_mod_cast this
  have Q0 : 0 ≤ Q' := by
    by_contra hc
    have : Q' * d ≤ -1 * d := mul_le_mul_of_nonneg_right (by linarith [Int.add_one_le_iff.mpr (not_le.mp hc)]) zd0.le
    have : (0:ℤ) ≤ (u1:ℤ) * B + u0 := by positivity
    linarith
  have Q1 : Q' < B := by
    by_contra hc
    have : (B:ℤ) * d ≤ Q' * d := mul_le_mul_of_nonneg_right (not_lt.mp hc) zd0.le
    linarith [mul_comm (d:ℤ) B]
  have eq : (q':ℤ) = Q' := by
    have h1 := cq'.eq
    rwa [Int.emod_eq_of_lt (by positivity) (by exact_mod_cast qB'), Int.emod_eq_of_lt Q0 Q1] at h1
  constructor
  · rw [← eq] at hU; exact_mod_cast hU
  · exact_mod_cast f3

end DivDigit
