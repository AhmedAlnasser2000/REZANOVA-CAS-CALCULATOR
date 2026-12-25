-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- One answer. The theorems about `Dyadic` say which value comes out and what is charged. Here: that settles the answer
completely, so two builds that both satisfy them (32-bit and 64-bit digits) give the same m, the same e and the same
charge. `H` and `H'` are the facts of the two builds. -/
import Aeneas
import Mathlib.Tactic
import Proofs.Dyadic
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs

namespace Dyadics

/-- The same value is the same m and the same e. -/
theorem one_answer (H H' : Facts ops) {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H' b)
    (h : value H a = value H' b) : H.val a.mant = H'.val b.mant ∧ a.exp = b.exp := by
  have := (one_form ha.2 hb.2).mp h
  exact ⟨congrArg Num.m this, IScalar.eq_of_val_eq (congrArg Num.e this)⟩

/-- The same reference is the same charge. -/
theorem one_charge {c d : rezanova_bigint.cost.Cost} {p : Price} (hc : Is c p) (hd : Is d p) : c = d := by
  cases c; cases d
  congr 1
  · exact UScalar.eq_of_val_eq (hc.1.trans hd.1.symm)
  · exact UScalar.eq_of_val_eq (hc.2.trans hd.2.symm)

/-! ### What `Paid` rejects -/

/-- A meter that refuses everything. -/
private def never : rezanova_bigint.cost.Meter Unit := { charge := fun _ _ => ok (.Err .Work, ()) }
/-- A meter that accepts everything and counts how often it is asked. -/
private def asked : rezanova_bigint.cost.Meter ℕ := { charge := fun n _ => ok (.Ok (), n + 1) }

/-- Work before the charge: rejected, because that work may fail. -/
example (p : Price) (Right : Unit → Prop) : ¬ Paid never () (some p) Right (do
    let _ ← (fail .panic : Result Unit)
    ok (.Err .Work, ())) := by
  rintro ⟨c, r, -, -, h⟩
  simp [never] at h

/-- Charging twice: rejected. -/
example (p : Price) (Right : Unit → Prop) : ¬ Paid asked 0 (some p) Right (ok (.Ok (), 2)) := by
  rintro ⟨c, r, -, -, h⟩
  simp [asked] at h

/-- Charging when the reference says `Range`: rejected. -/
example (Right : Unit → Prop) : ¬ Paid asked 0 none Right (ok (.Err .Range, 1)) := by
  intro h
  simp [Paid] at h

end Dyadics
