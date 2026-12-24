(** S3: [exp_series], e^X − 1 in units of 2^−64, against the real exponential function of Rocq's library. *)
Require Import Primitives.
Import Primitives.
Require Import Samples_Funs.
Import Samples_Funs.
Require Import Common.
From Stdlib Require Import ZArith Lia Reals Lra.
From Coquelicot Require Import Rcomplements.
From Interval Require Import Tactic.
Set Bullet Behavior "Strict Subproofs". (* one of the libraries above turns this off *)
Open Scope Z_scope.

(** [⌊a·b / 2^64⌋] *)
Lemma mul_high_returns (a b : u64) : returns (mul_high a b) (fun r => to_Z r = to_Z a * to_Z b / 2 ^ 64).
Proof.
  pose proof (u64_range a). pose proof (u64_range b). unfold mul_high.
  step (cast_same_returns U64 U128 a fixed_u128) as a' Ea; [cbn; lia|].
  step (cast_same_returns U64 U128 b fixed_u128) as b' Eb; [cbn; lia|].
  assert (P : 0 <= to_Z a * to_Z b < 2 ^ 128) by nia.
  step (@mul_returns U128) as p Ep; [cbn; unfold u128_min, u128_max; rewrite Ea, Eb; lia|]. rewrite Ea, Eb in Ep.
  step (shr_returns (ty := U128) _ _ fixed_u128) as h Eh; [cbn; lia|].
  change (to_Z 64%i32) with 64 in Eh. rewrite Ep in Eh.
  assert (0 <= to_Z h < 2 ^ 64).
  { rewrite Eh. split; [apply Z.div_pos; lia | apply Z.div_lt_upper_bound; lia]. }
  eapply returns_weaken; [exact (cast_same_returns U128 U64 h fixed_u64 ltac:(assumption))|].
  cbn beta. intros r ->. exact Eh.
Qed.

(** * The series over the reals *)
Open Scope R_scope.

(** The term X^n / n! and the sum of the terms 0 to n, as Rocq's library writes them in its definition of [exp]. *)
Definition term (X : R) (n : nat) : R := / INR (fact n) * X ^ n.
Definition partial (X : R) (n : nat) : R := sum_f_R0 (term X) n.

Lemma term_next X n : term X (S n) = term X n * X / INR (S n).
Proof.
  unfold term. rewrite fact_simpl, mult_INR. cbn [pow].
  assert (INR (fact n) <> 0) by apply INR_fact_neq_0. assert (INR (S n) <> 0) by (apply not_0_INR; discriminate).
  field. auto.
Qed.

(** Leaving terms out makes the sum smaller, *)
Lemma partial_below_exp X n : 0 <= X -> partial X n <= exp X.
Proof.
  intros HX. unfold partial, exp. destruct (exist_exp X) as [e He]. cbn.
  apply (sum_incr (term X) n e He). intros i. unfold term.
  apply Rmult_le_pos; [left; apply Rinv_0_lt_compat, INR_fact_lt_0 | now apply pow_le].
Qed.

(** and after the seventh term by less than one unit of 2^−64, for X <= 2^−8: each further term is at most half of
    the one before it. *)
Lemma term_nonneg X n : 0 <= X -> 0 <= term X n.
Proof.
  intros HX. unfold term. apply Rmult_le_pos; [left; apply Rinv_0_lt_compat, INR_fact_lt_0 | now apply pow_le].
Qed.

Lemma term_small X m : 0 <= X <= / 2 ^ 8 -> term X (8 + m) <= / 2 ^ 64 * (/ 2) ^ S m.
Proof.
  intros HX. induction m as [|m IH].
  - assert (P : X ^ 8 <= (/ 2 ^ 8) ^ 8) by (apply pow_incr; exact HX).
    unfold term. change (fact (8 + 0)) with (fact 8). replace (INR (fact 8)) with 40320 by (rewrite INR_IZR_INZ; reflexivity).
    change (8 + 0)%nat with 8%nat. pose proof (pow_le X 8 (proj1 HX)). lra.
  - replace (8 + S m)%nat with (S (8 + m)) by lia. rewrite term_next.
    pose proof (term_nonneg X (8 + m) (proj1 HX)) as T.
    assert (N : 1 <= INR (S (8 + m))) by (change 1 with (INR 1); apply le_INR; lia).
    assert (I : 0 < / INR (S (8 + m)) <= 1).
    { split; [apply Rinv_0_lt_compat; lra|]. rewrite <- Rinv_1. apply Rinv_le_contravar; lra. }
    assert (F : X * / INR (S (8 + m)) <= / 2) by nra.
    change ((/ 2) ^ S (S m)) with (/ 2 * (/ 2) ^ S m). unfold Rdiv. rewrite Rmult_assoc.
    apply Rle_trans with (term X (8 + m) * / 2); [now apply Rmult_le_compat_l | lra].
Qed.

Lemma partial_tail X m : 0 <= X <= / 2 ^ 8 -> partial X (7 + m) <= partial X 7 + / 2 ^ 64 * (1 - (/ 2) ^ m).
Proof.
  intros HX. induction m as [|m IH]; [replace (7 + 0)%nat with 7%nat by lia; cbn [pow]; lra|].
  replace (7 + S m)%nat with (S (7 + m)) by lia. unfold partial at 1. rewrite tech5. fold (partial X (7 + m)).
  pose proof (term_small X m HX) as T. replace (8 + m)%nat with (S (7 + m)) in T by lia.
  change ((/ 2) ^ S m) with (/ 2 * (/ 2) ^ m) in *. lra.
Qed.

Lemma exp_below_partial X : 0 <= X <= / 2 ^ 8 -> exp X - partial X 7 <= / 2 ^ 64.
Proof.
  intros HX. destruct (Rle_or_lt (exp X - partial X 7) (/ 2 ^ 64)) as [|C]; [assumption|exfalso].
  unfold exp in C. destruct (exist_exp X) as [e He]. cbn [proj1_sig] in C.
  destruct (He (e - partial X 7 - / 2 ^ 64)) as [N HN]; [lra|].
  specialize (HN (7 + N)%nat ltac:(lia)). change (Rabs (partial X (7 + N) - e) < e - partial X 7 - / 2 ^ 64) in HN.
  pose proof (partial_tail X N HX) as T. assert (0 < (/ 2) ^ N) by (apply pow_lt; lra).
  apply Rabs_def2 in HN. lra.
Qed.

(** CoqInterval proves the same bound in one line. The theorem below does not use this version, because it rests on
    Rocq's axioms about 63-bit machine integers as well. *)
Lemma exp_below_partial_by_interval X : 0 <= X <= / 2 ^ 8 -> exp X - partial X 7 <= / 2 ^ 64.
Proof.
  intros HX. unfold partial, term. cbn [sum_f_R0 fact Nat.mul Nat.add]. rewrite !INR_IZR_INZ. cbn [Z.of_nat Pos.of_succ_nat Pos.succ].
  interval with (i_taylor X, i_prec 100, i_degree 12).
Qed.

(** * The loop *)

(** One turn, over the reals: rounding down twice loses less than 1. *)
Lemma turn_floor (t x k : Z) : (0 <= t)%Z -> (0 <= x)%Z -> (0 < k)%Z ->
  let r := (t * x / 2 ^ 64 / k)%Z in IZR t * (IZR x / 2 ^ 64) / IZR k - 1 < IZR r <= IZR t * (IZR x / 2 ^ 64) / IZR k.
Proof.
  intros Ht Hx Hk. cbv zeta. rewrite Z.div_div by lia. set (d := (2 ^ 64 * k)%Z). set (p := (t * x)%Z).
  assert (D : (0 < d)%Z) by (unfold d; lia).
  assert (DR : 0 < IZR d) by now apply IZR_lt.
  replace (IZR t * (IZR x / 2 ^ 64) / IZR k) with (IZR p / IZR d).
  2:{ unfold p, d. rewrite !mult_IZR. replace (IZR (2 ^ 64)) with (2 ^ 64)%R by (rewrite pow_IZR; reflexivity).
      field. apply not_0_IZR. lia. }
  pose proof (Z.div_mod p d ltac:(lia)) as E. pose proof (Z.mod_pos_bound p d D) as B.
  assert (E' : IZR p = IZR d * IZR (p / d) + IZR (p mod d)) by (rewrite <- mult_IZR, <- plus_IZR; now f_equal).
  assert (B1 : 0 <= IZR (p mod d)) by (apply IZR_le; lia). assert (B2 : IZR (p mod d) < IZR d) by (apply IZR_lt; lia).
  split.
  - apply (Rmult_lt_reg_r (IZR d)); [exact DR|]. rewrite Rmult_minus_distr_r. unfold Rdiv. rewrite Rmult_assoc, Rinv_l; lra.
  - apply (Rmult_le_reg_r (IZR d)); [exact DR|]. unfold Rdiv. rewrite Rmult_assoc, Rinv_l; lra.
Qed.

(** After the terms 1 to n: [t] is term n and [s] the sum, each a little low; and both are small. *)
Definition invariant (x : Z) (state : u64 * u64 * u64) : Prop :=
  let '(t, s, k) := state in
  let X := IZR x / 2 ^ 64 in
  exists n : nat, (1 <= n <= 7)%nat /\ to_Z k = Z.of_nat (S n) /\
    (0 <= to_Z t <= x)%Z /\ (0 <= to_Z s <= Z.of_nat n * x)%Z /\
    0 <= term X n * 2 ^ 64 - IZR (to_Z t) <= 1.01 /\
    0 <= (partial X n - 1) * 2 ^ 64 - IZR (to_Z s) <= INR (n - 1) * 1.01.

Lemma exp_series_steps (x : u64) : (to_Z x < 2 ^ 56)%Z ->
  returns (exp_series x) (fun s =>
    0 <= (partial (IZR (to_Z x) / 2 ^ 64) 7 - 1) * 2 ^ 64 - IZR (to_Z s) <= 6 * 1.01).
Proof.
  intros Hx. pose proof (u64_range x) as Hx0. unfold exp_series, exp_series_loop.
  set (X := IZR (to_Z x) / 2 ^ 64).
  assert (HX : 0 <= X <= / 2 ^ 8).
  { unfold X. assert (0 <= IZR (to_Z x)) by (apply IZR_le; lia).
    assert (IZR (to_Z x) < 2 ^ 56) by (replace (2 ^ 56) with (IZR (2 ^ 56)) by (rewrite pow_IZR; reflexivity); now apply IZR_lt).
    lra. }
  apply returns_loop with (Inv := invariant (to_Z x)) (fuel := fun '(t, s, k) => Z.to_nat (8 - to_Z k)).
  - intros [[t s] k] (n & Hn & Ek & Bt & Bs & Dt & Ds). fold X in Dt, Ds. unfold exp_series_loop_body.
    destruct (leb_spec k 7%u64) as [L|L]; change (to_Z 7%u64) with 7%Z in L.
    + step mul_high_returns as i Ei.
      step (@div_returns U64) as t1 Et; [reflexivity | lia |]. rewrite Ei in Et.
      assert (Bt1 : (0 <= to_Z t1 <= to_Z x)%Z).
      { rewrite Et, Z.div_div by lia. split; [apply Z.div_pos; nia|]. apply Z.div_le_upper_bound; nia. }
      step (@add_returns U64) as s1 Es; [cbn; unfold u64_min, u64_max; nia|].
      step (@add_returns U64) as k1 Ek1; [cbn; unfold u64_min, u64_max; change (to_Z 1%u64) with 1%Z; lia|].
      change (to_Z 1%u64) with 1%Z in Ek1.
      apply returns_ok. split; [|lia].
      exists (S n). repeat split; try lia; try nia.
      all: pose proof (turn_floor (to_Z t) (to_Z x) (to_Z k) ltac:(lia) ltac:(lia) ltac:(lia)) as F; cbv zeta in F;
        rewrite <- Et, Ek, <- INR_IZR_INZ in F; fold X in F;
        assert (HS : 2 <= INR (S n)) by (change 2 with (INR 2); apply le_INR; lia);
        fold X; rewrite ?Es, ?plus_IZR, ?term_next;
        set (N := INR (S n)) in *; set (T := term X n) in *;
        assert (G : 0 <= (T * 2 ^ 64 - IZR (to_Z t)) * X / N <= 0.01)
          by (split; [apply Rmult_le_pos; [nra | left; apply Rinv_0_lt_compat; lra] |
                      apply Rle_div_l; [lra | nra]]);
        assert (H : T * X / N * 2 ^ 64 = (T * 2 ^ 64 - IZR (to_Z t)) * X / N + IZR (to_Z t) * X / N) by (field; lra).
      1, 2: lra.
      all: unfold partial; rewrite tech5; fold (partial X n); rewrite term_next; fold T; fold N; try lra.
      replace (INR (S n - 1)) with (INR (n - 1) + 1) by (rewrite <- S_INR; f_equal; lia). lra.
    + apply returns_ok. assert (n = 7)%nat by lia. subst n. change (INR (7 - 1)) with (INR 6) in Ds.
      replace (INR 6) with 6 in Ds by (rewrite INR_IZR_INZ; reflexivity). exact Ds.
  - exists 1%nat. change (to_Z 2%u64) with 2%Z. fold X.
    replace (term X 1) with X by (unfold term; cbn; field).
    replace (partial X 1) with (1 + X) by (unfold partial, term; cbn; field).
    replace (IZR (to_Z x)) with (X * 2 ^ 64) by (unfold X; field; lra). cbn [INR Nat.sub].
    repeat split; try lia; lra.
Qed.

(** S3. For all [x] below 2^56, with X = x / 2^64: [exp_series] returns (it does not panic, so nothing overflows) a
    number [s] with [0 <= (e^X − 1)·2^64 − s < 8], where [exp] is the exponential of Rocq's real numbers. *)
Theorem exp_series_correct (x : u64) :
  (to_Z x < 2 ^ 56)%Z ->
  exists s : u64, exp_series x = Ok s /\
    0 <= (exp (IZR (to_Z x) / 2 ^ 64) - 1) * 2 ^ 64 - IZR (to_Z s) < 8.
Proof.
  intros Hx. destruct (exp_series_steps x Hx) as (s & E & Ds). exists s. split; [exact E|].
  pose proof (u64_range x) as Hx0. set (X := IZR (to_Z x) / 2 ^ 64) in *.
  assert (HX : 0 <= X <= / 2 ^ 8).
  { unfold X. assert (0 <= IZR (to_Z x)) by (apply IZR_le; lia).
    assert (IZR (to_Z x) < 2 ^ 56) by (replace (2 ^ 56) with (IZR (2 ^ 56)) by (rewrite pow_IZR; reflexivity); now apply IZR_lt).
    lra. }
  pose proof (partial_below_exp X 7 (proj1 HX)). pose proof (exp_below_partial X HX). lra.
Qed.
