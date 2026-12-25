/- How strong are the statements of the handoff's section 6? A small model: `ℤ` stands for the big integer.
Checked with Lean 4.36.0 and the pinned Aeneas library and Mathlib. This is a study, not product code. -/
import Aeneas
import Mathlib.Tactic
import Mathlib.Data.Nat.Size
open Aeneas Aeneas.Std Result

namespace Strength

inductive Stop | Work | Memory | Range
structure Cost where (work words : ℕ)
/-- What Aeneas makes of `trait Meter { fn charge(&mut self, amount) -> Result<(), Stop> }`. -/
structure Meter (M : Type) where charge : M → Cost → Result (Except Stop Unit × M)

structure D where (m e : ℤ)
def value (d : D) : ℚ := d.m * 2^d.e
/-- Any validity predicate that forces one form per number. -/
structure Limits where
  Valid : D → Prop
  oneForm : ∀ x y, Valid x → Valid y → value x = value y → x = y
  pre : D → D → Prop              -- the range check, as a mathematical predicate
  cost : D → D → Cost             -- the published formula
variable (L : Limits)

abbrev Op := ∀ {M : Type}, Meter M → D → D → M → Result (Except Stop D × M)

/-- Section 6, statements 1, 2 and 4, read literally, for `add`. `edge` is "the edge case above". -/
structure Weak (edge : D → D → Prop) (f : Op) : Prop where
  exact_ : ∀ {M} (I : Meter M) m m' a b, L.Valid a → L.Valid b → L.pre a b →
    I.charge m (L.cost a b) = ok (.ok (), m') →
    ∃ res, f I a b m = ok (res, m') ∧
      ((∃ r, res = .ok r ∧ L.Valid r ∧ value r = value a + value b) ∨ (res = .error .Range ∧ edge a b))
  refused : ∀ {M} (I : Meter M) m m' s a b, L.Valid a → L.Valid b →
    I.charge m (L.cost a b) = ok (.error s, m') → f I a b m = ok (.error s, m')
  noPanic : ∀ {M} (I : Meter M) m a b, L.Valid a → L.Valid b →
    (∃ x, I.charge m (L.cost a b) = ok x) → ∃ x, f I a b m = ok x

/-- The complete statement: four cases, and nothing left open. -/
structure Strong (f : Op) : Prop where
  range : ∀ {M} (I : Meter M) m a b, L.Valid a → L.Valid b → ¬ L.pre a b → f I a b m = ok (.error .Range, m)
  refused : ∀ {M} (I : Meter M) m m' s a b, L.Valid a → L.Valid b → L.pre a b →
    I.charge m (L.cost a b) = ok (.error s, m') → f I a b m = ok (.error s, m')
  done : ∀ {M} (I : Meter M) m m' a b, L.Valid a → L.Valid b → L.pre a b →
    I.charge m (L.cost a b) = ok (.ok (), m') →
    (∃ r, L.Valid r ∧ value r = value a + value b ∧ f I a b m = ok (.ok r, m')) ∨
    ((¬ ∃ r, L.Valid r ∧ value r = value a + value b) ∧ f I a b m = ok (.error .Range, m'))

/-- **The complete statement leaves one result**: two programs that satisfy it agree everywhere (for a meter that
answers). -/
theorem strong_unique {f g : Op} (hf : Strong L f) (hg : Strong L g) {M} (I : Meter M) (m : M) (a b : D)
    (ha : L.Valid a) (hb : L.Valid b) (hI : ∃ x, I.charge m (L.cost a b) = ok x) : f I a b m = g I a b m := by
  by_cases h : L.pre a b
  · obtain ⟨⟨ans, m'⟩, hc⟩ := hI
    rcases ans with s | ⟨⟨⟩⟩
    · rw [hf.refused I m m' s a b ha hb h hc, hg.refused I m m' s a b ha hb h hc]
    · rcases hf.done I m m' a b ha hb h hc with ⟨r, hr, hv, e⟩ | ⟨hn, e⟩ <;>
      rcases hg.done I m m' a b ha hb h hc with ⟨r', hr', hv', e'⟩ | ⟨hn', e'⟩
      · rw [e, e', L.oneForm r r' hr hr' (hv.trans hv'.symm)]
      · exact absurd ⟨r, hr, hv⟩ hn'
      · exact absurd ⟨r', hr', hv'⟩ hn
      · rw [e, e']
  · rw [hf.range I m a b ha hb h, hg.range I m a b ha hb h]

open Classical in
/-- The reference: what the program must compute. -/
noncomputable def ref : Op := fun I a b m =>
  if L.pre a b then do
    let (ans, m') ← I.charge m (L.cost a b)
    match ans with
    | .error s => ok (.error s, m')
    | .ok () => if h : ∃ r, L.Valid r ∧ value r = value a + value b then ok (.ok h.choose, m') else ok (.error .Range, m')
  else ok (.error .Range, m)

/-- The complete statement is not empty: the reference satisfies it. -/
theorem ref_strong : Strong L (ref L) where
  range I m a b _ _ h := by simp [ref, h]
  refused I m m' s a b _ _ h hc := by simp [ref, h, hc]
  done I m m' a b _ _ h hc := by
    by_cases hx : ∃ r, L.Valid r ∧ value r = value a + value b
    · exact .inl ⟨hx.choose, hx.choose_spec.1, hx.choose_spec.2, by simp [ref, h, hc, hx]⟩
    · exact .inr ⟨hx, by simp [ref, h, hc, hx]⟩

open Classical in
/-- A wrong program: when the size check fails it pays and answers 0. -/
noncomputable def wrong : Op := fun I a b m =>
  if L.pre a b then ref L I a b m else do
    let (ans, m') ← I.charge m (L.cost a b)
    match ans with
    | .error s => ok (.error s, m')
    | .ok () => ok (.ok ⟨0, 0⟩, m')

/-- **The wrong program satisfies section 6 as written.** -/
theorem wrong_weak : Weak L (fun a b => ¬ ∃ r, L.Valid r ∧ value r = value a + value b) (wrong L) where
  exact_ I m m' a b ha hb h hc := by
    rcases (ref_strong L).done I m m' a b ha hb h hc with ⟨r, hr, hv, e⟩ | ⟨hn, e⟩
    · exact ⟨_, by simpa [wrong, h] using e, .inl ⟨r, rfl, hr, hv⟩⟩
    · exact ⟨_, by simpa [wrong, h] using e, .inr ⟨rfl, hn⟩⟩
  refused I m m' s a b ha hb hc := by
    by_cases h : L.pre a b
    · simpa [wrong, h] using (ref_strong L).refused I m m' s a b ha hb h hc
    · simp [wrong, h, hc]
  noPanic I m a b ha hb hI := by
    obtain ⟨⟨ans, m'⟩, hc⟩ := hI
    by_cases h : L.pre a b <;> rcases ans with s | ⟨⟨⟩⟩ <;> simp [wrong, ref, h, hc]
    split <;> simp

/-- It fails the complete statement as soon as one valid pair is out of range. -/
theorem wrong_not_strong (hx : ∃ a b, L.Valid a ∧ L.Valid b ∧ ¬ L.pre a b) : ¬ Strong L (wrong L) := by
  rintro h
  obtain ⟨a, b, ha, hb, hp⟩ := hx
  have := h.range (M := Unit) ⟨fun m _ => ok (.ok (), m)⟩ () a b ha hb hp
  simp [wrong, hp] at this

/-- Statement 2 read literally ("exactly one charge", for all valid inputs) contradicts "a refusal for `Range` charges
nothing": no program can do both when some valid pair is out of range. -/
theorem literal_two_contradicts {edge} {f : Op} (hx : ∃ a b, L.Valid a ∧ L.Valid b ∧ ¬ L.pre a b)
    (hw : Weak L edge f) : ¬ Strong L f := by
  rintro h
  obtain ⟨a, b, ha, hb, hp⟩ := hx
  have h1 := h.range (M := Unit) ⟨fun m _ => ok (.error .Work, m)⟩ () a b ha hb hp
  have h2 := hw.refused (M := Unit) ⟨fun m _ => ok (.error .Work, m)⟩ () () .Work a b ha hb rfl
  rw [h1] at h2; simp at h2

/-- A meter that writes down every charge. A statement for *any* meter holds for this one, so it also says how many
charges there were, and which. -/
def log : Meter (List Cost) := ⟨fun l c => ok (.ok (), l ++ [c])⟩
theorem one_charge {f : Op} (hf : Strong L f) (a b : D) (ha : L.Valid a) (hb : L.Valid b) (h : L.pre a b) :
    ∃ res, f log a b [] = ok (res, [L.cost a b]) := by
  rcases hf.done log [] [L.cost a b] a b ha hb h rfl with ⟨r, _, _, e⟩ | ⟨_, e⟩ <;> exact ⟨_, e⟩
theorem no_charge {f : Op} (hf : Strong L f) (a b : D) (ha : L.Valid a) (hb : L.Valid b) (h : ¬ L.pre a b) :
    f log a b [] = ok (.error .Range, []) := hf.range log [] a b ha hb h

/-- **"Charged first" cannot be seen in the translation.** If the work cannot fail, doing it before or after the charge
gives equal Lean functions. -/
theorem order_invisible {M : Type} (I : Meter M) (m : M) (c : Cost) (work : Result D) (r : D) (hw : work = ok r) :
    (do let x ← work
        let (ans, m') ← I.charge m c
        match ans with | .error s => ok (Except.error s, m') | .ok () => ok (Except.ok x, m')) =
    (do let (ans, m') ← I.charge m c
        match ans with | .error s => ok (Except.error s, m') | .ok () => do let x ← work; ok (Except.ok x, m')) := by
  subst hw
  simp only [bind_tc_ok]
  congr 1; funext ⟨ans, m'⟩
  rcases ans with _ | _ <;> simp

/-- The two orders again, with the work left open: it may be anything, a panic included. -/
def chargeFirst {M : Type} (I : Meter M) (c : Cost) (work : Result D) (m : M) : Result (Except Stop D × M) := do
  let (ans, m') ← I.charge m c
  match ans with | .error s => ok (.error s, m') | .ok () => do let x ← work; ok (.ok x, m')
def workFirst {M : Type} (I : Meter M) (c : Cost) (work : Result D) (m : M) : Result (Except Stop D × M) := do
  let x ← work
  let (ans, m') ← I.charge m c
  match ans with | .error s => ok (.error s, m') | .ok () => ok (.ok x, m')
/-- **A way to see the order after all:** state the refusal for *every* `work`. Charging first passes, -/
theorem chargeFirst_refuses {M} (I : Meter M) (c : Cost) (work : Result D) (m m' : M) (s : Stop)
    (h : I.charge m c = ok (.error s, m')) : chargeFirst I c work m = ok (.error s, m') := by simp [chargeFirst, h]
/-- and working first fails. -/
theorem workFirst_caught : ¬ ∀ work : Result D,
    workFirst (M := Unit) ⟨fun m _ => ok (.error .Work, m)⟩ ⟨1, 1⟩ work () = ok (.error .Work, ()) := by
  intro h; simpa [workFirst] using h (.fail .panic)
#print axioms workFirst_caught

/-- **Two assumptions that look harmless exclude each other**: "addition is exact for all inputs" and "`bit_len`, a
64-bit number, is exact for all inputs". Doubling 1 again and again leaves the 64-bit range. -/
theorem exact_add_and_bitlen_clash (B : Type) (num : B → ℤ) (one : B) (h1 : num one = 1)
    (add : B → B → Result B) (hadd : ∀ a b, ∃ c, add a b = ok c ∧ num c = num a + num b)
    (bitLen : B → Result U64) (hbl : ∀ a, ∃ n, bitLen a = ok n ∧ n.val = Nat.size (num a).natAbs) : False := by
  have dbl : ∀ k : ℕ, ∃ x, num x = 2^k := by
    intro k
    induction k with
    | zero => exact ⟨one, by simpa using h1⟩
    | succ k ih =>
      obtain ⟨x, hx⟩ := ih
      obtain ⟨c, _, hc⟩ := hadd x x
      exact ⟨c, by rw [hc, hx, pow_succ]; ring⟩
  have big : ∀ k : ℕ, k < 2^64 := by
    intro k
    obtain ⟨x, hx⟩ := dbl k
    obtain ⟨n, _, hn⟩ := hbl x
    have : (num x).natAbs = 2^k := by rw [hx, Int.natAbs_pow]; rfl
    rw [this] at hn
    have h2 : k < Nat.size (2^k) := Nat.lt_size.2 le_rfl
    have h3 : n.val < 2^64 := by scalar_tac
    omega
  exact absurd (big (2^64)) (lt_irrefl _)

#print axioms strong_unique
#print axioms ref_strong
#print axioms wrong_weak
#print axioms wrong_not_strong
#print axioms literal_two_contradicts
#print axioms one_charge
#print axioms order_invisible
#print axioms exact_add_and_bitlen_clash
end Strength
