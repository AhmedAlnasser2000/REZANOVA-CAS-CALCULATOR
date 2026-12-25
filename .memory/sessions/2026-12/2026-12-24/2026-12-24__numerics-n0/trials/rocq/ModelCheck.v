(** A test of the definitions we gave Rust's functions, not a proof about all inputs: the translated code, run by
    Rocq, gives what the real Rust program printed for the same inputs (rustc 1.100.1). *)
From Stdlib Require Import ZArith List.
Require Import Primitives.
Import Primitives.
Require Import Samples_Funs.
Import Samples_Funs.
Require Import Basecase_Funs.
Import Basecase_Funs.
Require Import Common Run.
Import ListNotations.
Open Scope Z_scope.

Goal exists r e, rad_mul 759250125%u32 759250125%u32 = Ok (r, e) /\ (to_Z r, to_Z e) = (536870913, 30).
Proof. do 2 eexists. split; [run | reflexivity]. Qed.
Goal exists r e, rad_mul 1073741823%u32 1073741823%u32 = Ok (r, e) /\ (to_Z r, to_Z e) = (1073741823, 30).
Proof. do 2 eexists. split; [run | reflexivity]. Qed.
Goal exists s, exp_series 72057594037927935%u64 = Ok s /\ to_Z s = 72198514957318095.
Proof. eexists. split; [run | reflexivity]. Qed.
Goal exists s, exp_series 123456789012345%u64 = Ok s /\ to_Z s = 123457202137085.
Proof. eexists. split; [run | reflexivity]. Qed.

(** A tie that goes up to the even number, and a shift that is not a whole number of words. *)
Goal exists o, round_shr (row [7; 7; 7]) (row [9223372036854775808; 3; 18446744073709551615]) 64%usize = Ok o /\
  numbers o = [4; 18446744073709551615; 0].
Proof. eexists. split; [run | reflexivity]. Qed.
Goal exists o, round_shr (row [7; 7]) (row [18446744073709551615; 18446744073709551610]) 67%usize = Ok o /\
  numbers o = [2305843009213693951; 0].
Proof. eexists. split; [run | reflexivity]. Qed.

Goal exists o, nat_mul_mul_basecase_into (row [7; 7; 7; 7; 7]) (row [18446744073709551615; 0])
    (row [18446744073709551615; 0; 18446744073709551614]) = Ok o /\
  numbers o = [1; 18446744073709551614; 2; 18446744073709551613; 0].
Proof. eexists. split; [run | reflexivity]. Qed.

(** Overflow, a shift that is too long, division by zero and an index past the end panic in the model, as they do in
    Rust, and [as] keeps the low bits. *)
Goal u64_add 18446744073709551615%u64 1%u64 = Fail_ Failure. Proof. reflexivity. Qed.
Goal u64_shl 1%u64 64%u32 = Fail_ Failure. Proof. reflexivity. Qed.
Goal u64_rem 5%u64 0%u64 = Fail_ Failure. Proof. reflexivity. Qed.
Goal slice_index_usize (row [1; 2]) 2%usize = Fail_ Failure. Proof. reflexivity. Qed.
Goal slice_update_usize (row [1; 2]) 2%usize 7%u64 = Fail_ Failure. Proof. reflexivity. Qed.
Goal match scalar_cast U128 U64 18446744073709551621%u128 with Ok s => to_Z s | _ => 0 end = 5. Proof. reflexivity. Qed.
(** The debug assertion: a product row of the wrong length. *)
Goal nat_mul_mul_basecase_into (row [7]) (row [1]) (row [2]) = Fail_ Failure. Proof. reflexivity. Qed.
