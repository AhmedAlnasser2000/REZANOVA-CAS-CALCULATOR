/- Runs the translated functions on one input each and tests the statement there, in whole numbers. For the right code
every line says "holds". For the planted faults of `faults.sh` the line of that sample says "VIOLATED": the fault
makes the statement itself false, so no proof of it can exist. This file proves nothing. -/
import Gen.Samples
import Gen.Basecase
open Aeneas Aeneas.Std Result

def slice (l : List ℕ) : Slice U64 :=
  let w := l.map fun n => U64.ofNat (n % 2^64) (by have := Nat.mod_lt n (show 2^64 > 0 by decide); scalar_tac)
  if h : w.length ≤ Usize.max then .from w h else .from [] (by simp)
def number (s : Slice U64) : ℕ := (s.val.map (·.val)).foldr (fun d r => d + 2^64 * r) 0
def report (what : String) (r : Result α) (good : α → Bool) (sh : α → String) : String :=
  match r.match with
  | .ok a => s!"{what}: {sh a}: {if good a then "holds" else "VIOLATED"}"
  | _ => s!"{what}: panics or does not end: VIOLATED"

-- S1: 3/2 is a tie, so the result must be the even 2.
#eval report "S1 round_shr [3] by 1" (samples.round_shr (slice [7]) (slice [3]) 1#usize)
  (fun r => number r = 2) (fun r => s!"{number r}")
-- S2: a·b ≤ r·2^e and (r·2^e − a·b)·2^29 ≤ a·b, for a = b = 2^29 + 1.
#eval report "S2 rad_mul" (samples.rad_mul 536870913#u32 536870913#u32)
  (fun (r, e) => let p := 536870913^2; let v := r.val * 2^e.val; p ≤ v ∧ (v - p) * 2^29 ≤ p)
  (fun (r, e) => s!"({r.val}, {e.val})")
-- S3: the first seven terms alone (all positive) must not exceed the result by 8 units.
#eval report "S3 exp_series (2^56 - 1)" (samples.exp_series 72057594037927935#u64)
  (fun r => let x : ℚ := 72057594037927935 / 2^64
    ((List.range 7).map fun k => x^(k+1) / ((k+1).factorial : ℚ)).sum * 2^64 - (r.val : ℚ) < 8) (fun r => s!"{r.val}")
-- S4a: (2^64 − 1)², over old contents.
#eval report "S4a mul_basecase_into" (basecase.nat.mul.mul_basecase_into (slice [5, 5]) (slice [2^64 - 1])
  (slice [2^64 - 1])) (fun r => number r = (2^64 - 1)^2) (fun r => s!"{number r}")
