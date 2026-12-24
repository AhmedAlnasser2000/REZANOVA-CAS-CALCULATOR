(** The one standard-library function that the samples call and Aeneas leaves to us. *)
Require Import Primitives.
Import Primitives.
Require Import Coq.ZArith.ZArith.
Require Import Samples_Types.
Include Samples_Types.
Module Samples_FunsExternal.

(** [u64::overflowing_add]: the sum's low 64 bits, and whether it went past them. It never panics. *)
Definition core_num_U64_overflowing_add (x y : u64) : result (u64 * bool) :=
  s <- mk_scalar U64 (wrap U64 (to_Z x + to_Z y));
  Ok (s, u64_max <? to_Z x + to_Z y).

End Samples_FunsExternal.
