/- S1: `round_shr` (samples/src/lib.rs), about the translation in `Gen/Samples.lean`. -/
import Aeneas
import Mathlib.Basic.Real.Basic
import Mathlib.Tactic
import Gen.Samples
import Trial.Val
open Aeneas Aeneas.Std Result

set_option maxRecDepth 4096

namespace RoundShr
open Words

/-! ## The first loop: `⌊val m / 2^k⌋`, word by word -/

/-- `word` reads a word of the number, 0 past the end. -/
@[local step]
private theorem word_spec (m : Slice U64) (i : Usize) :
    samples.word m i ⦃ r => r.val = val m / 2^(64*i.val) % 2^64 ⦄ := by
  unfold samples.word
  rw [val_word]
  step*
  have h : i.val < m.length := by scalar_tac
  simp [r_post, h, of]

/-- Joining the top of one word with the bottom of the next. -/
private lemma join_words (M b : ℕ) (hb : b < 64) :
    M / 2^b % 2^64 = (M / 2^64 % 2^64) * 2^(64-b) % 2^64 + (M % 2^64) / 2^b := by
  have e : 2^64 = 2^b * 2^(64-b) := by rw [← pow_add]; congr 1; omega
  have h1 : (M / 2^64 % 2^64) * 2^(64-b) % 2^64 = (M / 2^64 % 2^b) * 2^(64-b) := by
    rw [show (2:ℕ)^64 = 2^b * 2^(64-b) from e, Nat.mul_mod_mul_right,
      Nat.mod_mod_of_dvd _ (Dvd.intro _ rfl)]
  rw [h1]
  conv_lhs => rw [show (2:ℕ)^64 = 2^(64-b) * 2^b by rw [e, mul_comm], Nat.mod_mul, Nat.div_div_eq_div_mul, ← e]
  conv_rhs => rw [show M % 2^64 = M % (2^b * 2^(64-b)) by rw [← e], Nat.mod_mul_right_div_self]
  ring

/-- The shifted word is the disjoint union of the two parts. -/
private lemma shift_or (lo hi b M : ℕ) (hb0 : 0 < b) (hb : b < 64) (hlo : lo = M % 2^64)
    (hhi : hi = M / 2^64 % 2^64) :
    lo / 2^b ||| hi * 2^(64-b) % 2^64 = M / 2^b % 2^64 := by
  have h3 : lo / 2^b < 2^(64-b) := by
    apply Nat.div_lt_of_lt_mul
    rw [← pow_add, show b + (64-b) = 64 by omega, hlo]
    exact Nat.mod_lt _ (by positivity)
  have h5 : hi * 2^(64-b) % 2^64 = (hi % 2^b) * 2^(64-b) := by
    rw [show (2:ℕ)^64 = 2^b * 2^(64-b) by rw [← pow_add]; congr 1; omega, Nat.mul_mod_mul_right]
  rw [join_words M b hb, ← hlo, ← hhi, Nat.or_comm, h5, ← Nat.shiftLeft_eq, Nat.shiftLeft_add_eq_or_of_lt h3]

/-- What holds before round `i` of the first loop: the words below `i` are those of `⌊val m / 2^k⌋`. -/
private def Inv0 (m : Slice U64) (k : ℕ) (st : Slice U64 × Usize) : Prop :=
  st.1.length = m.length ∧ st.2.val ≤ m.length ∧
  ∀ j < st.2.val, of st.1 j = val m / 2^k / 2^(64*j) % 2^64

private theorem loop0_spec (out m : Slice U64) (n words : Usize) (bits : U32) (k : ℕ)
    (hlen : out.length = m.length) (hn : n.val = m.length) (hw : words.val = k / 64) (hb : bits.val = k % 64)
    (hov : n.val + words.val ≤ Usize.max) :
    samples.round_shr_loop0 out m n words bits 0#usize ⦃ r =>
      r.length = m.length ∧ val r = val m / 2^k ⦄ := by
  unfold samples.round_shr_loop0
  apply loop.spec_decr_nat (measure := fun (_, i) => n.val - i.val) (inv := Inv0 m k)
  · rintro ⟨o, i⟩ ⟨h1, h2, h3⟩
    unfold samples.round_shr_loop0.body
    simp only at h1 h2 h3 ⊢
    split
    · step
      step
      step
      step
      have hhi' : hi.val = val m / 2^(64*i1.val) / 2^64 % 2^64 := by
        rw [hi_post, i2_post, pow_succ_word, mul_comm, Nat.div_div_eq_div_mul]
      apply WP.spec_bind (Pₘ := fun r => r.val = val m / 2^(64*i1.val) / 2^bits.val % 2^64)
      · split
        · simp_all
        · step*
          rw [UScalar.val_or, i3_post, i5_post, i4_post, Nat.shiftRight_eq_div_pow, Nat.shiftLeft_eq]
          simp only [U64.size, U64.numBits]
          exact shift_or _ _ _ _ (by scalar_tac) (by scalar_tac) lo_post hhi'
      intro lo1 lo1_post
      step as ⟨s, s_post⟩
      step as ⟨i3, i3_post⟩
      refine ⟨⟨by simp [s_post, h1], by scalar_tac, ?_⟩, by scalar_tac⟩
      intro j hj
      rw [s_post, of_set _ _ _ (by scalar_tac)]
      split_ifs with hji
      · have e : k + 64 * i.val = 64 * i1.val + bits.val := by omega
        rw [lo1_post, hji, Nat.div_div_eq_div_mul, Nat.div_div_eq_div_mul, ← pow_add, ← pow_add, e]
      · exact h3 j (by scalar_tac)
    · simp only [WP.spec_ok]
      have hin : i.val = m.length := by scalar_tac
      refine ⟨h1, ?_⟩
      rw [val_eq, h1, sum_congr (fun j hj => h3 j (hin ▸ hj)), sum_words, Nat.mod_eq_of_lt]
      exact lt_of_le_of_lt (Nat.div_le_self _ _) (val_lt m)
  · exact ⟨hlen, by simp, by simp⟩
/-! ## The second loop: is anything left below the half? -/

private def Inv1 (m : Slice U64) (low0 : U64) (e : ℕ) (st : U64 × Usize) : Prop :=
  st.2.val ≤ e ∧ (st.1.val = 0 ↔ low0.val = 0 ∧ val m % 2^(64*st.2.val) = 0)

private theorem loop1_spec (m : Slice U64) (h : Usize) (low0 : U64) (hh : h.val / 64 ≤ m.length) :
    samples.round_shr_loop1 m h low0 0#usize ⦃ r =>
      r.val = 0 ↔ low0.val = 0 ∧ val m % 2^(64*(h.val/64)) = 0 ⦄ := by
  unfold samples.round_shr_loop1
  apply loop.spec_decr_nat (measure := fun (_, j) => h.val / 64 - j.val) (inv := Inv1 m low0 (h.val / 64))
  · rintro ⟨low, j⟩ ⟨h1, h2⟩
    unfold samples.round_shr_loop1.body
    simp only at h1 h2 ⊢
    step as ⟨e, he⟩
    split
    · step as ⟨w, hw⟩
      step as ⟨low1, hl1⟩
      step as ⟨j1, hj1⟩
      refine ⟨⟨by scalar_tac, ?_⟩, by scalar_tac⟩
      have hj : j.val < m.length := by scalar_tac
      have hwv : val m / 2^(64*j.val) % 2^64 = w.val := by
        rw [val_word, ite_eq_left hj, hw]; simp [of, hj]
      simp only [hl1, hj1, UScalar.val_or, Nat.or_eq_zero_iff, h2, pow_succ_word, mul_comm (2^64), Nat.mod_mul, hwv]
      simp [and_assoc]
    · simp only [WP.spec_ok]
      have : j.val = h.val / 64 := by scalar_tac
      rw [← this]; exact h2
  · exact ⟨by simp, by simp [Nat.mod_one]⟩

/-! ## The third loop: adding the carry -/

private def Inv2 (out : Slice U64) (c0 : ℕ) (st : Slice U64 × U64 × Usize) : Prop :=
  st.1.length = out.length ∧ st.2.2.val ≤ out.length ∧ st.2.1.val ≤ 1 ∧
  sum (of st.1) st.2.2.val + st.2.1.val * 2^(64*st.2.2.val) = sum (of out) st.2.2.val + c0 ∧
  ∀ j ≥ st.2.2.val, of st.1 j = of out j

private theorem loop2_spec (out : Slice U64) (n : Usize) (c0 : U64) (hn : n.val = out.length) (hc : c0.val ≤ 1) :
    samples.round_shr_loop2 out n c0 0#usize ⦃ r =>
      r.length = out.length ∧ ∃ c ≤ 1, val r + c * 2^(64*out.length) = val out + c0.val ⦄ := by
  unfold samples.round_shr_loop2
  apply loop.spec_decr_nat (measure := fun (_, _, i) => n.val - i.val) (inv := Inv2 out c0.val)
  · rintro ⟨o, c, i⟩ ⟨h1, h2, h3, h4, h5⟩
    unfold samples.round_shr_loop2.body
    simp only at h1 h2 h3 h4 h5 ⊢
    split
    · step as ⟨w, hw⟩
      step as ⟨s, ov, hs⟩
      step as ⟨o1, ho1⟩
      rw [show (if ov = true then ok 1#u64 else ok 0#u64) = ok (if ov then 1#u64 else 0#u64) by split <;> rfl]
      step as ⟨i1, hi1⟩
      have hi : i.val < o.length := by scalar_tac
      -- One word of the addition: `s + carry'·2^64 = out[i] + carry`.
      have key : s.val + (if ov then 1#u64 else 0#u64).val * 2^64 = of out i.val + c.val := by
        have hwi : w.val = of out i.val := by rw [← h5 i.val le_rfl, hw]; simp [of, hi]
        rw [← hwi]
        split at hs
        · have e : U64.size = 2^64 := by simp [U64.size, U64.numBits]
          rw [e] at hs
          simp only [hs.2, ite_true]; exact hs.1
        · simp [hs.2, hs.1]
      refine ⟨⟨by simp [ho1, h1], by scalar_tac, by split <;> simp, ?_, ?_⟩, by scalar_tac⟩
      · simp only [hi1, ho1, sum_succ, pow_succ_word]
        rw [of_set _ _ _ hi, ite_eq_left rfl,
          sum_congr (g := of o) (fun j hj => by rw [of_set _ _ _ hi, ite_eq_right (by omega)])]
        generalize 2^(64*i.val) = P at h4 ⊢
        calc _ = sum (of o) i.val + (s.val + (if ov then 1#u64 else 0#u64).val * 2^64) * P := by ring
          _ = (sum (of o) i.val + c.val * P) + of out i.val * P := by rw [key]; ring
          _ = _ := by rw [h4]; ring
      · intro j hj
        simp only [hi1] at hj
        simp only [ho1]
        rw [of_set _ _ _ hi, ite_eq_right (by omega)]
        exact h5 j (by omega)
    · simp only [WP.spec_ok]
      have hin : i.val = out.length := by scalar_tac
      refine ⟨h1, c.val, h3, ?_⟩
      rw [val_eq, val_eq, h1, ← hin]; exact h4
  · exact ⟨rfl, by simp, hc, by simp, by simp⟩
/-! ## The rounding decision -/

/-- The bit below the cut, and whether anything is left below it, read from one word and the words under it. -/
private lemma half_eq (N h : ℕ) : N / 2^(64*(h/64)) % 2^64 / 2^(h%64) % 2 = N / 2^h % 2 := by
  have hb : h % 64 < 64 := Nat.mod_lt _ (by norm_num)
  have e : (2:ℕ)^64 = 2^(h%64) * 2^(64 - h%64) := by rw [← pow_add]; congr 1; omega
  have e2 : (2:ℕ) ∣ 2^(64 - h%64) := dvd_pow_self 2 (by omega)
  rw [e, Nat.mod_mul_right_div_self, Nat.mod_mod_of_dvd _ e2, Nat.div_div_eq_div_mul, ← pow_add,
    Nat.div_add_mod]

private lemma rest_eq (N h : ℕ) :
    (N / 2^(64*(h/64)) % 2^64 % 2^(h%64) = 0 ∧ N % 2^(64*(h/64)) = 0) ↔ N % 2^h = 0 := by
  have hb : h % 64 < 64 := Nat.mod_lt _ (by norm_num)
  have e : (2:ℕ)^h = 2^(64*(h/64)) * 2^(h%64) := by rw [← pow_add, Nat.div_add_mod]
  rw [Nat.mod_mod_of_dvd _ (pow_dvd_pow 2 hb.le), e, Nat.mod_mul]
  constructor
  · rintro ⟨h1, h2⟩; simp [h1, h2]
  · intro h; simp at h; tauto

/-- The lowest word decides whether the number is odd. -/
private lemma odd_eq (out : Slice U64) (hn : 1 ≤ out.length) : of out 0 % 2 = val out % 2 := by
  have := val_word out 0
  rw [ite_eq_left (by omega)] at this
  rw [← this]; simp only [mul_zero, pow_zero, Nat.div_one]
  exact Nat.mod_mod_of_dvd _ (by norm_num)

/-- What the statement says, for whole numbers. -/
private def Rounded (R N k : ℕ) : Prop :=
  2*N ≤ 2*(R*2^k) + 2^k ∧ 2*(R*2^k) ≤ 2*N + 2^k ∧
  ((2*N = 2*(R*2^k) + 2^k ∨ 2*(R*2^k) = 2*N + 2^k) → Even R) ∧ (2^k ∣ N → R*2^k = N)

private lemma rounded (N k : ℕ) (hk : 0 < k) (up : Prop) [Decidable up]
    (hup : up ↔ N / 2^(k-1) % 2 = 1 ∧ (N % 2^(k-1) ≠ 0 ∨ N / 2^k % 2 = 1)) :
    Rounded (N / 2^k + if up then 1 else 0) N k := by
  obtain ⟨h, rfl⟩ : ∃ h, k = h + 1 := ⟨k-1, by omega⟩
  simp only [Nat.add_sub_cancel] at hup
  have hN := Nat.div_add_mod N (2^h)
  have hL := Nat.mod_lt N (Nat.two_pow_pos h)
  have hF : N / 2^(h+1) = N / 2^h / 2 := by rw [Nat.div_div_eq_div_mul, pow_succ]
  have hP := Nat.two_pow_pos h
  rw [hF] at hup ⊢
  unfold Rounded
  rw [Nat.dvd_iff_mod_eq_zero, pow_succ, Nat.mod_mul]
  generalize N / 2^h = Q at *
  generalize N % 2^h = L at *
  generalize 2^h = P at *
  subst hN
  obtain ⟨F, r, hr, rfl⟩ : ∃ F r, r < 2 ∧ Q = 2*F + r := ⟨Q/2, Q%2, by omega, by omega⟩
  have e1 : (2*F + r)/2 = F := by omega
  have e2 : (2*F + r)%2 = r := by omega
  clear hF
  rw [e1, e2] at hup
  rw [e1, e2]
  have hPF : P * (2*F + r) = 2*(F*P) + r*P := by ring
  have hRP : ∀ c, (F + c) * (P*2) = 2*(F*P) + 2*(c*P) := fun c => by ring
  rw [hPF, hRP]
  generalize F*P = T
  by_cases h : up
  · obtain ⟨rfl, hL'⟩ := hup.mp h
    simp only [h, ite_true, one_mul]
    refine ⟨by omega, by omega, fun ht => ?_, fun hd => ?_⟩
    · rw [Nat.even_iff]; omega
    · omega
  · have hn := fun h' => h (hup.mpr h')
    simp only [h, ite_false, zero_mul, mul_zero, add_zero]
    have : r = 0 ∨ r = 1 := by omega
    rcases this with rfl | rfl
    · refine ⟨by omega, by omega, fun ht => ?_, fun hd => ?_⟩ <;> omega
    · have : L = 0 ∧ F % 2 = 0 := by
        by_contra hc; exact hn ⟨rfl, by omega⟩
      refine ⟨by omega, by omega, fun ht => ?_, fun hd => ?_⟩
      · rw [Nat.even_iff]; exact this.2
      · omega

/-- **S1.** `round_shr out m k` returns (no overflow, no panic) and leaves in `out` the number `val m / 2^k` rounded
to nearest, ties to even: it is within half a unit, `|val r·2^k − val m| ≤ 2^k / 2`; a tie gives an even result; and
it is exact when `2^k` divides `val m`.

`hslice` is not a condition on the caller: Rust guarantees it for every slice (at most `isize::MAX` bytes), but the
tool's model of slices only knows `length ≤ usize::MAX`. -/
theorem round_shr_spec (out m : Slice U64) (k : Usize)
    (hlen : out.length = m.length) (hm : 1 ≤ m.length) (hk : k.val < 64 * m.length)
    (hslice : 8 * m.length ≤ Isize.max) :
    samples.round_shr out m k ⦃ r =>
      r.length = m.length ∧
      |(val r : ℝ) * 2^k.val - (val m : ℝ)| ≤ 2^k.val / 2 ∧
      (|(val r : ℝ) * 2^k.val - (val m : ℝ)| = 2^k.val / 2 → Even (val r)) ∧
      (2^k.val ∣ val m → val r * 2^k.val = val m) ⦄ := by
  have hov : m.length + k.val / 64 ≤ Usize.max := by
    have : Isize.max ≤ Usize.max := by
      rw [Isize.max_def, Usize.max_def]
      rcases System.Platform.numBits_eq with h | h <;> simp [Isize.numBits, Usize.numBits, h]
    omega
  have hN := val_lt m
  have hpow : 2 ≤ 2^(64*m.length) := by
    calc 2 = 2^1 := rfl
      _ ≤ _ := Nat.pow_le_pow_right (by norm_num) (by omega)
  suffices H : samples.round_shr out m k ⦃ r => r.length = m.length ∧ Rounded (val r) (val m) k.val ⦄ by
    refine WP.spec_mono H ?_
    rintro r ⟨h1, h2, h3, h4, h5⟩
    have h2' : 2*(val m : ℝ) ≤ 2*(val r * 2^k.val) + 2^k.val := by exact_mod_cast h2
    have h3' : 2*(val r * 2^k.val) ≤ 2*(val m : ℝ) + 2^k.val := by exact_mod_cast h3
    refine ⟨h1, abs_le.mpr ⟨by linarith, by linarith⟩, fun ht => h4 ?_, h5⟩
    rcases abs_choice ((val r : ℝ) * 2^k.val - (val m : ℝ)) with e | e <;> rw [e] at ht
    · right; exact_mod_cast (by linarith : 2*((val r:ℝ) * 2^k.val) = 2*(val m : ℝ) + 2^k.val)
    · left; exact_mod_cast (by linarith : 2*(val m : ℝ) = 2*((val r:ℝ) * 2^k.val) + 2^k.val)
  unfold samples.round_shr
  step as ⟨words, hwords⟩
  step as ⟨i, hi⟩
  step as ⟨bits, hbits⟩
  have hbits' : bits.val = k.val % 64 := by
    rw [hbits, ← hi]
    simp only [UScalar.cast_val_eq]
    exact Nat.mod_eq_of_lt (by scalar_tac)
  have h0 := loop0_spec out m m.len words bits k.val hlen (by simp) hwords hbits' (by simpa [hwords] using hov)
  step with h0 as ⟨out1, hl1, hv1⟩
  split
  · have hk0 : 0 < k.val := by scalar_tac
    step as ⟨h, hh⟩
    step as ⟨q, hq⟩
    step as ⟨w, hw⟩
    step as ⟨b, hb⟩
    step as ⟨i4, hi4⟩
    step as ⟨half, hhalf⟩
    step as ⟨w', hw'⟩
    step as ⟨i6, hi6⟩
    have hb64 : b.val < 64 := by scalar_tac
    have hi6' : i6.val = 2^b.val := by
      rw [hi6, Nat.shiftLeft_eq, one_mul, Nat.mod_eq_of_lt]
      simp only [U64.size, U64.numBits]
      exact Nat.pow_lt_pow_right (by norm_num) hb64
    have hi6p : 1 ≤ i6.val := by rw [hi6']; exact Nat.one_le_two_pow
    step as ⟨i7, hi7⟩
    step as ⟨low, hlow⟩
    have h1 := loop1_spec m h low (by scalar_tac)
    step with h1 as ⟨low1, hlow1⟩
    have hkh : k.val - 1 = h.val := by omega
    have hqm : q.val < m.length := by rw [hq, hh]; omega
    have hwv : val m / 2^(64*(h.val/64)) % 2^64 = w.val := by
      rw [← hq, val_word, ite_eq_left hqm, hw, of_eq _ _ hqm]
    have hhalf' : half.val = val m / 2^(k.val-1) % 2 := by
      rw [hhalf, UScalar.val_and, hi4, Nat.shiftRight_eq_div_pow, hkh, ← half_eq, hwv, hb]
      exact Nat.and_one_is_mod _
    have hlow' : low.val = w.val % 2^(h.val % 64) := by
      rw [hlow, UScalar.val_and, hi7, hi6', Nat.and_two_pow_sub_one_eq_mod, hb, hw', ← hw]
    rw [hlow', ← hwv, rest_eq, ← hkh] at hlow1
    apply WP.spec_bind (Pₘ := fun up => up = true ↔ half.val = 1 ∧ (low1.val ≠ 0 ∨ val out1 % 2 = 1))
    · have hn1 : 0 < out1.length := by omega
      rw [← odd_eq out1 hn1, of_eq _ _ hn1]
      have hone (x : U64) : (x &&& 1#u64).val = x.val % 2 := by rw [UScalar.val_and]; exact Nat.and_one_is_mod _
      step*
    intro up hup
    rw [hhalf', Ne, hlow1, hv1] at hup
    rw [show (if up = true then ok 1#u64 else ok 0#u64) = ok (if up then 1#u64 else 0#u64) by split <;> rfl]
    have h3 := loop2_spec out1 m.len (if up then 1#u64 else 0#u64) (by simp [hl1]) (by split <;> simp)
    step with h3 as ⟨r, hr, c, hc, hv⟩
    refine ⟨by omega, ?_⟩
    -- The last carry is zero: the shifted number leaves room for it.
    have hF : 2 * (val m / 2^k.val) ≤ val m := by
      calc 2 * (val m / 2^k.val) ≤ 2^k.val * (val m / 2^k.val) :=
            Nat.mul_le_mul_right _ (by simpa using Nat.pow_le_pow_right (n := 2) (by norm_num) hk0)
        _ ≤ _ := Nat.mul_div_le _ _
    have hcu : (if up then 1#u64 else 0#u64).val = if up = true then 1 else 0 := by split <;> rfl
    rw [hcu, hv1, hl1] at hv
    have hc0 : c = 0 := by
      by_contra hne
      have : c = 1 := by omega
      subst this
      have : (if up = true then 1 else 0) ≤ 1 := by split <;> simp
      omega
    rw [hc0, zero_mul, add_zero] at hv
    rw [hv]
    exact rounded (val m) k.val hk0 (up = true) hup
  · have : k.val = 0 := by scalar_tac
    simp only [WP.spec_ok]
    refine ⟨hl1, ?_⟩
    rw [hv1, this]
    simp [Rounded]
end RoundShr
