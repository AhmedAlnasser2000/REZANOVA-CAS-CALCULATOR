-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The sizes of the products of a long sum (`crates/rezanova-numerics/src/sum.rs`): the top of each product and of its radius,
the highest of them, and the price, all as in `SumReference.lean`. A top that does not fit in 64 bits stays at the largest
number. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
import Proofs.Read
import Proofs.Ball
import Proofs.RoundedCost
import Proofs.SumReference
import Proofs.SumLists
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Dyadics Balls

set_option maxRecDepth 8192

namespace Sums

variable (H : Facts ops)

/-! ### Balls and rounded numbers as factors -/

/-- What the sums use of a kind of factor: a middle, a radius, and the fees of its own operations. -/
structure Kind {T : Type} (F : sum.Factor T) where
  Fine : T → Prop
  mid : T → dyadic.Dyadic
  rad : T → radius.Radius
  extra : U64
  middle : ∀ x, F.middle x = ok (mid x)
  radius : ∀ x, F.radius x = ok (rad x)
  good : ∀ {x}, Fine x → Good H (mid x)
  stored : ∀ {x}, Fine x → Radii.Stored (rad x)
  extra_ok : F.EXTRA = ok extra
  extra_le : extra.val ≤ 16

variable {H} {T : Type} {F : sum.Factor T}

/-- x · y as the reference sees it. -/
noncomputable def Kind.term (K : Kind H F) (x y : T) : Term := ⟨num H (K.mid x), pair (K.rad x), num H (K.mid y), pair (K.rad y)⟩

/-! ### Tops in 64 bits -/

theorem none_val : sum.NONE.val = -2^63 := by unfold sum.NONE; simp [core.num.I64.MIN, I64.rMin]

/-- The top of one factor. -/
def Single (t : I64) : WithBot ℤ → Prop
  | ⊥ => t = sum.NONE
  | (x : ℤ) => t.val = x ∧ -2^62 < x ∧ x < 2^62 + 2^29

/-- The top of a product, or the highest of several: too large a number is the largest one. -/
def High (t : I64) : WithBot ℤ → Prop
  | ⊥ => t = sum.NONE
  | (x : ℤ) => t.val = min x (2^63 - 1) ∧ -2^63 < x

theorem saturating_val (a b : I64) : (core.num.I64.saturating_add a b).val = max (-2^63) (min (2^63 - 1) (a.val + b.val)) := by
  have hr : ∀ z : ℤ, -2^63 ≤ z → z ≤ 2^63 - 1 → (BitVec.ofInt 64 z).toInt = z := by
    intro z h1 h2
    rw [BitVec.toInt_ofInt, Int.bmod_eq_of_le (by omega) (by omega)]
  have hmin : IScalar.min .I64 = -2^63 := by simp [I64.min, I64.numBits]
  have hmax : IScalar.max .I64 = 2^63 - 1 := by simp [I64.max, I64.numBits]
  unfold core.num.I64.saturating_add IScalar.saturating_add
  rw [hmin, hmax]
  exact hr _ (by omega) (by omega)

theorem higher_spec {a b : I64} {v w : WithBot ℤ} (ha : High a v) (hb : High b w) : sum.higher a b ⦃ r => High r (max v w) ⦄ := by
  unfold sum.higher
  have hn := none_val
  have key : (b.val ≤ a.val ∧ (High a (max v w))) ∨ (a.val < b.val ∧ High b (max v w)) := by
    cases v with
    | bot =>
      have ha' : a.val = -2^63 := by rw [show a = _ from ha, hn]
      cases w with
      | bot => exact Or.inl ⟨by rw [show b = _ from hb, hn, ha'], ha⟩
      | coe y =>
        obtain ⟨h1, h2⟩ := hb
        exact Or.inr ⟨by omega, by rw [max_eq_right bot_le]; exact ⟨h1, h2⟩⟩
    | coe x =>
      obtain ⟨g1, g2⟩ := ha
      cases w with
      | bot =>
        have hb' : b.val = -2^63 := by rw [show b = _ from hb, hn]
        exact Or.inl ⟨by omega, by rw [max_eq_left bot_le]; exact ⟨g1, g2⟩⟩
      | coe y =>
        obtain ⟨h1, h2⟩ := hb
        rw [← WithBot.coe_max]
        by_cases h : b.val ≤ a.val
        · exact Or.inl ⟨h, by show a.val = min (max x y) _ ∧ _ < max x y; omega⟩
        · exact Or.inr ⟨by omega, by show b.val = min (max x y) _ ∧ _ < max x y; omega⟩
  split
  · next h =>
    have h : b.val ≤ a.val := (IScalar.le_equiv _ _).mp h
    rw [WP.spec_ok]
    rcases key with k | k
    · exact k.2
    · omega
  · next h =>
    have h : ¬ b.val ≤ a.val := fun h' => h ((IScalar.le_equiv _ _).mpr h')
    rw [WP.spec_ok]
    rcases key with k | k
    · omega
    · exact k.2

theorem product_top_spec {a b : I64} {v w : WithBot ℤ} (ha : Single a v) (hb : Single b w) : sum.product_top a b ⦃ r => High r (v + w) ⦄ := by
  unfold sum.product_top
  have hn := none_val
  cases v with
  | bot => rw [ite_eq_left (show a = _ from ha), WP.spec_ok, WithBot.bot_add]; rfl
  | coe x =>
    obtain ⟨g1, g2, g3⟩ := ha
    rw [ite_eq_right (fun h => by rw [h, hn] at g1; omega)]
    cases w with
    | bot => rw [ite_eq_left (show b = _ from hb), WP.spec_ok, WithBot.add_bot]; rfl
    | coe y =>
      obtain ⟨h1, h2, h3⟩ := hb
      rw [ite_eq_right (fun h => by rw [h, hn] at h1; omega), WP.spec_ok, ← WithBot.coe_add]
      refine ⟨?_, by omega⟩
      rw [saturating_val, g1, h1]; omega

theorem number_top_spec {x : dyadic.Dyadic} (hx : Good H x) {n : U64} (hn : n.val = bits (H.val x.mant)) :
    sum.number_top x n ⦃ r => Single r (topOf (num H x)) ⦄ := by
  unfold sum.number_top topOf dyadic.Dyadic.exponent
  have hl := hx.bits_le; have he := hx.exp_lt
  by_cases h0 : H.val x.mant = 0
  · rw [ite_eq_left (UScalar.eq_of_val_eq (by rw [hn, h0, bits_zero]; rfl)), ite_eq_left (show (num H x).m = 0 from h0), WP.spec_ok]; rfl
  · have hb := bits_pos h0
    rw [ite_eq_right (fun h => by rw [h] at hn; have : (0#u64 : U64).val = 0 := rfl; omega), ite_eq_right (show ¬ (num H x).m = 0 from h0)]
    have hc := cast_up (k := n) (by omega)
    simp only [lift, bind_ok]
    step as ⟨t, ht⟩
    show t.val = x.exp.val + (bits (H.val x.mant) : ℤ) ∧ _ < x.exp.val + (bits (H.val x.mant) : ℤ) ∧ x.exp.val + (bits (H.val x.mant) : ℤ) < _
    omega

theorem pair_bits {r : radius.Radius} (hr : Radii.Fine r) (h0 : r.mant.val ≠ 0) : bits (pair r).m = 30 := by
  rcases hr with h | h
  · exact absurd h.1 h0
  · show bits (r.mant.val : ℤ) = 30
    have h1 : bits (r.mant.val : ℤ) ≤ 30 := bits_le.mpr (by rw [Int.natAbs_natCast]; exact h.2)
    by_contra hc
    have h2 := bits_le.mp (show bits (r.mant.val : ℤ) ≤ 29 by omega)
    rw [Int.natAbs_natCast] at h2; omega

theorem radius_top_spec {r : radius.Radius} (hr : Radii.Stored r) : sum.radius_top r ⦃ t => Single t (topOf (pair r)) ⦄ := by
  unfold sum.radius_top topOf radius.Radius.is_zero radius.Radius.top
  have hB := Radii.bits_val
  simp only [bind_ok]
  by_cases h0 : r.mant.val = 0
  · rw [ite_eq_left (by simpa using UScalar.eq_of_val_eq (show r.mant.val = (0#u32 : U32).val from h0)), ite_eq_left (pair_zero.mpr h0), WP.spec_ok]; rfl
  · rw [ite_eq_right (by simp only [decide_eq_true_eq]; intro h; exact h0 (by rw [h]; rfl)), ite_eq_right (mt pair_zero.mp h0), pair_bits hr.1 h0]
    have he := hr.2 h0
    have hc : (UScalar.hcast .I64 radius.BITS).val = 30 := by simp [hB]
    simp only [lift, bind_ok]
    step as ⟨t, ht⟩
    show t.val = r.exp.val + ((30 : ℕ) : ℤ) ∧ _ < r.exp.val + ((30 : ℕ) : ℤ) ∧ r.exp.val + ((30 : ℕ) : ℤ) < _
    push_cast; omega

theorem longer_spec (a b : U64) : sum.longer a b ⦃ r => r.val = max a.val b.val ⦄ := by
  unfold sum.longer
  split
  · next h => have h : b.val ≤ a.val := (UScalar.le_equiv _ _).mp h; rw [WP.spec_ok]; omega
  · next h => have h : ¬ b.val ≤ a.val := fun h' => h ((UScalar.le_equiv _ _).mpr h'); rw [WP.spec_ok]; omega

/-! ### One product -/

/-- The program's record of the highest tops, the longest factor and the longest product. -/
structure Sized (s : sum.Sizes) (top spread : WithBot ℤ) (long length : ℕ) (price : Price) : Prop where
  top : High s.top top
  spread : High s.spread spread
  long : s.bits.val = long
  length : s.length.val = length
  price : Is s.price price

/-- The longer factor of a product. -/
def long (t : Term) : ℕ := max (bits t.a.m) (bits t.b.m)

theorem Term_price_le {t : Term} (ha : bits t.a.m ≤ 2^28) (hb : bits t.b.m ≤ 2^28) {e w : ℕ} (he : e ≤ 16) (hw : w ≤ 2^23) :
    (t.price e w).work ≤ 2^32 ∧ (t.price e w).words ≤ 2^32 := by
  have h1 := W_small ha; have h2 := W_small hb
  have h3 := P_le h1 h2
  unfold Term.price productPrice
  dsimp only
  constructor <;> omega

/-- **`Sizes::of`.** -/
theorem of_sizes (K : Kind H F) {x y : T} (hx : K.Fine x) (hy : K.Fine y) (w : U64) (hw : w.val ≤ 2^23) :
    sum.Sizes.of F x y w ⦃ s => Sized s (K.term x y).top (K.term x y).spread (long (K.term x y)) (K.term x y).length
      ((K.term x y).price K.extra.val w.val) ⦄ := by
  have gx := K.good hx; have gy := K.good hy; have rx := K.stored hx; have ry := K.stored hy
  have lx := gx.bits_le; have ly := gy.bits_le
  have he := K.extra_le
  have hp := Term_price_le (t := K.term x y) lx ly he hw
  unfold sum.Sizes.of dyadic.Dyadic.mantissa
  simp only [K.middle, K.radius, K.extra_ok, bind_ok]
  step with (bit_len_spec H gx.fine) as ⟨m, hm, _⟩
  step with (bit_len_spec H gy.fine) as ⟨n, hn, _⟩
  step with (number_top_spec gx hm) as ⟨a, ha⟩
  step with (number_top_spec gy hn) as ⟨b, hb⟩
  step with (radius_top_spec rx) as ⟨r, hr⟩
  step with (radius_top_spec ry) as ⟨s, hs⟩
  step with (product_spec m n (by omega) (by omega)) as ⟨c, hc⟩
  obtain ⟨c1, c2⟩ := hc
  step with (product_top_spec ha hb) as ⟨t, ht⟩
  step with (product_top_spec ha hs) as ⟨u1, hu1⟩
  step with (product_top_spec hb hr) as ⟨u2, hu2⟩
  step with (higher_spec hu1 hu2) as ⟨u3, hu3⟩
  step with (product_top_spec hr hs) as ⟨u4, hu4⟩
  step with (higher_spec hu3 hu4) as ⟨u5, hu5⟩
  step with (longer_spec m n) as ⟨l, hl⟩
  step as ⟨len, hlen⟩
  rw [hm, hn] at c1 c2 hl hlen
  have p1 : (K.term x y).price K.extra.val w.val = ⟨c.work.val + K.extra.val + c.words.val + w.val, c.words.val + w.val⟩ := by rw [c1, c2]; rfl
  rw [p1] at hp ⊢
  dsimp only at hp
  step as ⟨i1, hi1⟩
  step as ⟨i2, hi2⟩
  simp only [lift, bind_ok]
  step as ⟨i3, hi3⟩
  refine ⟨ht, hu5, hl, hlen, ?_, by show i3.val = c.words.val + w.val; omega⟩
  show (core.num.U64.saturating_add c.work i2).val = c.work.val + K.extra.val + c.words.val + w.val
  rw [Meter.saturating_add_val, Meter.top, min_eq_left (by omega)]; omega

/-- **`Sizes::join`.** -/
theorem join_spec {s1 s2 : sum.Sizes} {t1 t2 u1 u2 : WithBot ℤ} {l1 l2 n1 n2 : ℕ} {p1 p2 : Price} (h1 : Sized s1 t1 u1 l1 n1 p1)
    (h2 : Sized s2 t2 u2 l2 n2 p2) (b1 : p1.work + p2.work < 2^63) (b2 : p1.words + p2.words < 2^63) :
    sum.Sizes.join s1 s2 ⦃ s => Sized s (max t1 t2) (max u1 u2) (max l1 l2) (max n1 n2) ⟨p1.work + p2.work, p1.words + p2.words⟩ ⦄ := by
  unfold sum.Sizes.join
  step with (higher_spec h1.top h2.top) as ⟨t, ht⟩
  step with (higher_spec h1.spread h2.spread) as ⟨u, hu⟩
  step with (longer_spec s1.bits s2.bits) as ⟨l, hl⟩
  step with (longer_spec s1.length s2.length) as ⟨n, hn⟩
  step with (plus_small h1.price h2.price b1 b2) as ⟨c, hc⟩
  exact ⟨ht, hu, by rw [hl, h1.long, h2.long], by rw [hn, h1.length, h2.length], hc⟩

/-! ### All products -/

/-- The factors of product i: number 0 is the start times 1. -/
def factorsAt (tm : sum.Terms T) (i : ℕ) : Option (T × T) :=
  if i = 0 then some (tm.start, tm.one) else (pick tm.xs (i - 1)).bind fun x => (pick tm.ys (i - 1)).map fun y => (x, y)

/-- Product i as the reference sees it. -/
noncomputable def Kind.at (K : Kind H F) (tm : sum.Terms T) (i : ℕ) : Term :=
  match factorsAt tm i with
  | some (x, y) => K.term x y
  | none => ⟨⟨0, 0⟩, ⟨0, 0⟩, ⟨0, 0⟩, ⟨0, 0⟩⟩

/-- The numbers of the products that count. -/
def range (tm : sum.Terms T) : Finset ℕ := Finset.Ico tm.first.val tm.end.val

/-- Products that `Terms::new` lets through. -/
structure Kind.Ready (K : Kind H F) (tm : sum.Terms T) : Prop where
  start : K.Fine tm.start
  one : K.Fine tm.one
  xs : ∀ x ∈ tm.xs.items.val, K.Fine x
  ys : ∀ y ∈ tm.ys.items.val, K.Fine y
  holdsX : Holds tm.xs (tm.end.val - 1)
  holdsY : Holds tm.ys (tm.end.val - 1)
  first : tm.first.val ≤ 1
  last : 1 ≤ tm.end.val
  most : tm.end.val - tm.first.val ≤ 2^26

theorem pick_mem {s : sum.Strided T} {i : ℕ} {x : T} (h : pick s i = some x) : x ∈ s.items.val := List.mem_of_getElem? h

theorem factors_spec {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm) (i : Usize) (hi : i.val < tm.end.val) :
    sum.Terms.factors F tm i ⦃ r => K.Fine r.1 ∧ K.Fine r.2 ∧ K.at tm i.val = K.term r.1 r.2 ⦄ := by
  unfold sum.Terms.factors
  split
  · next h0 =>
    have h0 : i.val = 0 := by rw [h0]; rfl
    rw [WP.spec_ok]
    refine ⟨h.start, h.one, ?_⟩
    unfold Kind.at factorsAt; rw [ite_eq_left h0]
  · next h0 =>
    have h0 : i.val ≠ 0 := fun h' => h0 (UScalar.eq_of_val_eq h')
    step as ⟨j, hj⟩
    have hj : j.val = i.val - 1 := by omega
    step with (at_spec h.holdsX j (by omega)) as ⟨x, hx⟩
    step with (at_spec h.holdsY j (by omega)) as ⟨y, hy⟩
    refine ⟨h.xs x (pick_mem hx), h.ys y (pick_mem hy), ?_⟩
    unfold Kind.at factorsAt
    rw [ite_eq_right h0, ← hj, hx, hy]; rfl

theorem Ico_next {a i : ℕ} (h : a ≤ i) : Finset.Ico a (i + 1) = insert i (Finset.Ico a i) := by
  ext k; simp only [Finset.mem_Ico, Finset.mem_insert]; omega

/-- The sizes of the products from `first` up to i. -/
noncomputable def upTo (K : Kind H F) (tm : sum.Terms T) (p w : ℕ) (I : Finset ℕ) (s : sum.Sizes) : Prop :=
  Sized s (I.sup fun i => (K.at tm i).top) (I.sup fun i => (K.at tm i).spread) (max p (I.sup fun i => long (K.at tm i)))
    (I.sup fun i => (K.at tm i).length)
    ⟨16 + w + ∑ i ∈ I, ((K.at tm i).price K.extra.val w).work, w + ∑ i ∈ I, ((K.at tm i).price K.extra.val w).words⟩

theorem at_bits {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm) (i : ℕ) :
    bits (K.at tm i).a.m ≤ 2^28 ∧ bits (K.at tm i).b.m ≤ 2^28 := by
  unfold Kind.at
  split
  · next x y hxy =>
    have : K.Fine x ∧ K.Fine y := by
      unfold factorsAt at hxy
      split at hxy
      · simp only [Option.some.injEq, Prod.mk.injEq] at hxy; exact ⟨hxy.1 ▸ h.start, hxy.2 ▸ h.one⟩
      · simp only [Option.bind_eq_some_iff, Option.map_eq_some_iff, Prod.mk.injEq] at hxy
        obtain ⟨x', hx, y', hy, rfl, rfl⟩ := hxy
        exact ⟨h.xs _ (pick_mem hx), h.ys _ (pick_mem hy)⟩
    exact ⟨(K.good this.1).bits_le, (K.good this.2).bits_le⟩
  · exact ⟨by show bits 0 ≤ _; rw [bits_zero]; omega, by show bits 0 ≤ _; rw [bits_zero]; omega⟩

theorem sum_price_le {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm) {w : ℕ} (hw : w ≤ 2^23) {I : Finset ℕ} (hI : I.card ≤ 2^26) :
    ∑ i ∈ I, ((K.at tm i).price K.extra.val w).work ≤ 2^58 ∧ ∑ i ∈ I, ((K.at tm i).price K.extra.val w).words ≤ 2^58 := by
  have hp := fun i => Term_price_le (t := K.at tm i) (at_bits h i).1 (at_bits h i).2 K.extra_le hw
  constructor
  · calc _ ≤ I.card • 2^32 := Finset.sum_le_card_nsmul _ _ _ fun i _ => (hp i).1
      _ ≤ 2^26 * 2^32 := by rw [smul_eq_mul]; exact Nat.mul_le_mul_right _ hI
      _ = 2^58 := by norm_num
  · calc _ ≤ I.card • 2^32 := Finset.sum_le_card_nsmul _ _ _ fun i _ => (hp i).2
      _ ≤ 2^26 * 2^32 := by rw [smul_eq_mul]; exact Nat.mul_le_mul_right _ hI
      _ = 2^58 := by norm_num

/-- **`all_sizes`** gives the highest tops, the longest lengths and the whole price. -/
theorem all_sizes_spec {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm) (p w : U64) (hw : w.val ≤ 2^23) :
    sum.Terms.all_sizes F tm p w ⦃ s => upTo K tm p.val w.val (range tm) s ⦄ := by
  unfold sum.Terms.all_sizes
  have hcall : cost.CALL.val = 16 := by simp [cost.CALL]
  step as ⟨i0, hi0⟩
  unfold sum.Terms.all_sizes_loop
  apply loop.spec_decr_nat (measure := fun (_, i) => tm.end.val - i.val)
    (inv := fun (s, i) => tm.first.val ≤ i.val ∧ i.val ≤ tm.end.val ∧ upTo K tm p.val w.val (Finset.Ico tm.first.val i.val) s)
  · rintro ⟨s, i⟩ ⟨h1, h2, h3⟩
    unfold sum.Terms.all_sizes_loop.body
    dsimp only at h1 h2 h3 ⊢
    split
    · next hlt =>
      have hlt : i.val < tm.end.val := (UScalar.lt_equiv _ _).mp hlt
      unfold sum.Terms.sizes
      step with (factors_spec h i hlt) as ⟨r, hx, hy, hat⟩
      obtain ⟨x, y⟩ := r
      dsimp only at hx hy hat ⊢
      step with (of_sizes K hx hy w hw) as ⟨s2, hs2⟩
      rw [← hat] at hs2
      have hcard : (Finset.Ico tm.first.val i.val).card ≤ 2^26 := by rw [Nat.card_Ico]; have := h.most; omega
      obtain ⟨g1, g2⟩ := sum_price_le h hw hcard
      obtain ⟨g3, g4⟩ := Term_price_le (t := K.at tm i.val) (at_bits h i.val).1 (at_bits h i.val).2 K.extra_le hw
      step with (join_spec h3 hs2 (by dsimp only; omega) (by dsimp only; omega)) as ⟨s3, hs3⟩
      step as ⟨j, hj⟩
      refine ⟨by omega, by omega, ?_, by omega⟩
      unfold upTo
      rw [hj, Ico_next h1]
      have hni : i.val ∉ Finset.Ico tm.first.val i.val := by simp
      simp only [Finset.sup_insert]
      obtain ⟨k1, k2, k3, k4, k5, k6⟩ := hs3
      refine ⟨by rw [max_comm] at k1; exact k1, by rw [max_comm] at k2; exact k2, by rw [k3]; exact (max_assoc _ _ _).trans (by rw [max_comm (Finset.sup _ _)]),
        by rw [max_comm] at k4; exact k4, ?_, ?_⟩
      · rw [k5]; show _ = 16 + w.val + ∑ i ∈ insert _ _, _; rw [Finset.sum_insert hni]; dsimp only; ring
      · rw [k6]; show _ = w.val + ∑ i ∈ insert _ _, _; rw [Finset.sum_insert hni]; dsimp only; ring
    · next hlt =>
      have hlt : ¬ i.val < tm.end.val := fun h' => hlt ((UScalar.lt_equiv _ _).mpr h')
      have : i.val = tm.end.val := by omega
      rw [WP.spec_ok]
      rw [this] at h3; exact h3
  · refine ⟨le_refl _, by have := h.first; have := h.last; omega, ?_⟩
    unfold upTo
    rw [Finset.Ico_self]
    refine ⟨rfl, rfl, by simp, rfl, ?_, ?_⟩
    · show i0.val = _; simp; omega
    · simp

end Sums
