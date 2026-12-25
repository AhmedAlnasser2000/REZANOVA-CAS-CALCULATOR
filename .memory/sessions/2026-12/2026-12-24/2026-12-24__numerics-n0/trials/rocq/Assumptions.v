(** Prints what each main theorem rests on. check.sh compares the output with assumptions.txt. *)
From Stdlib Require Import ZArith Reals.
Require Import Primitives.
Import Primitives.
Require Import S2_rad_mul S3_exp_series S1_round_shr S4a_mul_basecase.
Open Scope Z_scope.
Print Assumptions rad_mul_correct.
Print Assumptions exp_series_correct.
Print Assumptions round_shr_correct.
Print Assumptions mul_basecase_into_correct.
