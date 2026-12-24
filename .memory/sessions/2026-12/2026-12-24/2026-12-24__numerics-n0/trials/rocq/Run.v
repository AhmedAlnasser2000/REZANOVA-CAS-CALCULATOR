(** Running translated code inside Rocq on given inputs, loops included. Used for tests (ModelCheck.v) and to show
    that the theorems are false for the faulty programs (faults/), not in the proofs of the theorems. *)
From Stdlib Require Import ZArith List ClassicalDedekindReals.
Require Import Primitives.
Import Primitives.
Require Import Common.
Import ListNotations.
Open Scope Z_scope.

(** One turn of a loop. *)
Lemma loop_turn {A B} (f : A -> result (control_flow A B)) x o r :
  f x = Ok o -> match o with Cont y => loop f y = Ok r | Done r' => r' = r end -> loop f x = Ok r.
Proof.
  intros E H. destruct o as [y|r'].
  - unfold loop in H. destruct (sig_forall_dec _ _) as [[n Hn]|_]; [|discriminate].
    apply (loop_enough f x (S n)). cbn. now rewrite E.
  - subst r'. apply (loop_enough f x 1). cbn. now rewrite E.
Qed.

(** Proves [e = Ok ?r], finding [?r]. *)
Ltac run :=
  lazymatch goal with
  | |- loop ?f ?x = Ok _ => eapply loop_turn; [run | cbv beta iota; first [reflexivity | run]]
  | |- ?e = ?rhs =>
    let t := eval lazy head beta iota zeta delta -[loop] in e in
    lazymatch t with
    | Ok ?v => let w := eval lazy beta iota zeta delta -[Z.le Z.lt] in v in exact (@eq_refl _ (Ok w))
    | context C [@loop ?A ?B ?f ?x] =>
      (* the first loop met, then the rest of the program with its result in place *)
      let H := fresh in eassert (H : @loop A B f x = @Ok B _) by run;
      let rest := constr:(fun l : result B => ltac:(let y := context C [l] in exact y)) in
      let v := lazymatch type of H with _ = ?v => v end in
      let after := eval cbv beta in (rest v) in
      refine (@eq_trans _ e after rhs (f_equal rest H) _); clear H; run
    end
  end.

(** A row of numbers as a slice of words. *)
Definition row (l : list Z) : slice u64 :=
  slice_of_list (map (fun z => scalar_or_default z (0%u64)) l) (exist _ [] le_0_usize_max).
Definition numbers (s : slice u64) : list Z := map to_Z (words s).
