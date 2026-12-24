(** Shared by all proofs: the meaning of a translated step, of a loop, and of a row of 64-bit words. *)
Require Import Primitives.
Import Primitives.
From Stdlib Require Import ZArith Lia List Bool ClassicalDedekindReals.
Import ListNotations.
Open Scope Z_scope.

(** * Steps that may panic *)

(** [m] neither panics nor runs forever, and its result satisfies [Q]. *)
Definition returns {A} (m : result A) (Q : A -> Prop) : Prop := exists r, m = Ok r /\ Q r.

Lemma returns_ok {A} (r : A) (Q : A -> Prop) : Q r -> returns (Ok r) Q.
Proof. intros H. exists r. auto. Qed.

Lemma returns_bind {A B} (m : result A) (f : A -> result B) (P : A -> Prop) (Q : B -> Prop) :
  returns m P -> (forall r, P r -> returns (f r) Q) -> returns (bind m f) Q.
Proof. intros (r & -> & Hr) Hf. exact (Hf r Hr). Qed.

Lemma returns_weaken {A} (m : result A) (P Q : A -> Prop) : returns m P -> (forall r, P r -> Q r) -> returns m Q.
Proof. intros (r & E & Hr) H. exists r. auto. Qed.

(** * Loops *)

Lemma loop_fuel_more {A B} (f : A -> result (control_flow A B)) n : forall x m,
  (n <= m)%nat -> loop_fuel n f x <> Fail_ OutOfFuel -> loop_fuel m f x = loop_fuel n f x.
Proof.
  induction n as [|n IH]; intros x m Hm H; [now destruct H|].
  destruct m as [|m]; [lia|]. cbn in *.
  destruct (f x) as [[y|r]|e]; auto. apply IH; [lia | exact H].
Qed.

(** If some number of turns is enough, that is the loop's result. *)
Lemma loop_enough {A B} (f : A -> result (control_flow A B)) x n r :
  loop_fuel n f x = Ok r -> loop f x = Ok r.
Proof.
  intros H. unfold loop.
  destruct (sig_forall_dec _ _) as [[m Hm]|Hnone]; [|rewrite Hnone in H; discriminate].
  destruct (Nat.le_ge_cases n m) as [L|L].
  - rewrite (loop_fuel_more f n x m L); congruence.
  - rewrite <- (loop_fuel_more f m x n L Hm). exact H.
Qed.

(** The rule for loops: [Inv] holds at every turn, [fuel] goes down, and leaving gives [Q]. *)
Lemma returns_loop {A B} (f : A -> result (control_flow A B)) (Inv : A -> Prop) (fuel : A -> nat) (Q : B -> Prop) :
  (forall x, Inv x -> returns (f x) (fun o =>
     match o with Cont y => Inv y /\ (fuel y < fuel x)%nat | Done r => Q r end)) ->
  forall x, Inv x -> returns (loop f x) Q.
Proof.
  intros Step.
  assert (H : forall n x, (fuel x < n)%nat -> Inv x -> exists r, loop_fuel n f x = Ok r /\ Q r).
  { induction n as [|n IH]; intros x Hn Hx; [lia|]. cbn.
    destruct (Step x Hx) as ([y|r] & -> & Ho); [|eauto].
    destruct Ho as [Hy Hf]. apply IH; [lia | exact Hy]. }
  intros x Hx. destruct (H (S (fuel x)) x (Nat.lt_succ_diag_r _) Hx) as (r & E & Hr).
  exists r. split; [exact (loop_enough f x _ r E) | exact Hr].
Qed.

(** * Numbers *)

Lemma u64_range (x : u64) : 0 <= to_Z x < 2 ^ 64.
Proof. destruct x as [z H]. cbn in *. unfold u64_min, u64_max in H. lia. Qed.
Lemma u32_range (x : u32) : 0 <= to_Z x < 2 ^ 32.
Proof. destruct x as [z H]. cbn in *. unfold u32_min, u32_max in H. lia. Qed.
Lemma u128_range (x : u128) : 0 <= to_Z x < 2 ^ 128.
Proof. destruct x as [z H]. cbn in *. unfold u128_min, u128_max in H. lia. Qed.
Lemma usize_range (x : usize) : 0 <= to_Z x <= usize_max.
Proof. destruct x as [z H]. exact H. Qed.
Lemma usize_max_large : 2 ^ 32 - 1 <= usize_max.
Proof. exact usize_max_bound. Qed.

Lemma mk_scalar_returns ty z :
  scalar_min ty <= z <= scalar_max ty -> returns (mk_scalar ty z) (fun r => to_Z r = z).
Proof.
  intros H. unfold mk_scalar. destruct (Sumbool.sumbool_of_bool _) as [E|E].
  - eexists. split; reflexivity.
  - exfalso. unfold scalar_in_bounds, scalar_ge_min, scalar_le_max in E.
    apply andb_false_iff in E. destruct E as [E|E]; apply orb_false_iff in E; destruct E as [_ E];
      apply Z.leb_gt in E; lia.
Qed.

Lemma add_returns {ty} (x y : scalar ty) :
  scalar_min ty <= to_Z x + to_Z y <= scalar_max ty -> returns (scalar_add x y) (fun r => to_Z r = to_Z x + to_Z y).
Proof. apply mk_scalar_returns. Qed.
Lemma sub_returns {ty} (x y : scalar ty) :
  scalar_min ty <= to_Z x - to_Z y <= scalar_max ty -> returns (scalar_sub x y) (fun r => to_Z r = to_Z x - to_Z y).
Proof. apply mk_scalar_returns. Qed.
Lemma mul_returns {ty} (x y : scalar ty) :
  scalar_min ty <= to_Z x * to_Z y <= scalar_max ty -> returns (scalar_mul x y) (fun r => to_Z r = to_Z x * to_Z y).
Proof. apply mk_scalar_returns. Qed.

Definition unsigned (ty : scalar_ty) : Prop := scalar_signed ty = false.

Lemma unsigned_min ty : unsigned ty -> scalar_min ty = 0.
Proof. destruct ty; cbn; intros H; try discriminate H; reflexivity. Qed.

Lemma scalar_range {ty} (x : scalar ty) : scalar_min ty <= to_Z x <= scalar_max ty.
Proof. exact (proj2_sig x). Qed.

Lemma div_returns {ty} (x y : scalar ty) :
  unsigned ty -> 0 < to_Z y -> returns (scalar_div x y) (fun r => to_Z r = to_Z x / to_Z y).
Proof.
  intros U Hy. unfold scalar_div. rewrite (proj2 (Z.eqb_neq _ 0)) by lia.
  apply mk_scalar_returns. pose proof (scalar_range x) as H. rewrite (unsigned_min ty U) in *.
  split; [apply Z.div_pos; lia|]. pose proof (Z.div_le_upper_bound (to_Z x) (to_Z y) (to_Z x) Hy). nia.
Qed.

Lemma rem_returns {ty} (x y : scalar ty) :
  unsigned ty -> 0 < to_Z y -> returns (scalar_rem x y) (fun r => to_Z r = to_Z x mod to_Z y).
Proof.
  intros U Hy. unfold scalar_rem. rewrite (proj2 (Z.eqb_neq _ 0)) by lia.
  pose proof (scalar_range x) as H. pose proof (scalar_range y) as H'. rewrite (unsigned_min ty U) in *.
  rewrite Z.rem_mod_nonneg by lia.
  apply mk_scalar_returns. rewrite (unsigned_min ty U). pose proof (Z.mod_pos_bound (to_Z x) (to_Z y) Hy). lia.
Qed.

(** Unsigned types of a known width. *)
Definition fixed_unsigned (ty : scalar_ty) : Prop :=
  unsigned ty /\ 0 < scalar_bits ty /\ scalar_max ty = 2 ^ scalar_bits ty - 1.
Lemma fixed_u32 : fixed_unsigned U32. Proof. repeat split. Qed.
Lemma fixed_u64 : fixed_unsigned U64. Proof. repeat split. Qed.
Lemma fixed_u128 : fixed_unsigned U128. Proof. repeat split. Qed.

Lemma wrap_unsigned ty z : unsigned ty -> wrap ty z = z mod 2 ^ scalar_bits ty.
Proof. intros U. unfold wrap. rewrite U. reflexivity. Qed.

Lemma wrap_returns ty z : fixed_unsigned ty -> returns (mk_scalar ty (wrap ty z)) (fun r => to_Z r = z mod 2 ^ scalar_bits ty).
Proof.
  intros (U & P & M). rewrite (wrap_unsigned ty z U). apply mk_scalar_returns.
  rewrite (unsigned_min ty U), M. assert (0 < 2 ^ scalar_bits ty) by (apply Z.pow_pos_nonneg; lia).
  pose proof (Z.mod_pos_bound z (2 ^ scalar_bits ty)). lia.
Qed.

Lemma cast_returns s t (x : scalar s) :
  fixed_unsigned t -> returns (scalar_cast s t x) (fun r => to_Z r = to_Z x mod 2 ^ scalar_bits t).
Proof. apply wrap_returns. Qed.

Lemma cast_same_returns s t (x : scalar s) :
  fixed_unsigned t -> 0 <= to_Z x < 2 ^ scalar_bits t -> returns (scalar_cast s t x) (fun r => to_Z r = to_Z x).
Proof.
  intros F H. eapply returns_weaken; [exact (cast_returns s t x F)|]. cbn. intros r ->. now apply Z.mod_small.
Qed.

Lemma shl_returns {ty c} (x : scalar ty) (k : scalar c) :
  fixed_unsigned ty -> 0 <= to_Z k < scalar_bits ty ->
  returns (scalar_shl x k) (fun r => to_Z r = (to_Z x * 2 ^ to_Z k) mod 2 ^ scalar_bits ty).
Proof.
  intros F H. unfold scalar_shl. rewrite (proj2 (Z.leb_le _ _)), (proj2 (Z.ltb_lt _ _)) by lia.
  now apply wrap_returns.
Qed.

Lemma shr_returns {ty c} (x : scalar ty) (k : scalar c) :
  fixed_unsigned ty -> 0 <= to_Z k < scalar_bits ty ->
  returns (scalar_shr x k) (fun r => to_Z r = to_Z x / 2 ^ to_Z k).
Proof.
  intros (U & P & M) H. unfold scalar_shr. rewrite (proj2 (Z.leb_le _ _)), (proj2 (Z.ltb_lt _ _)) by lia.
  apply mk_scalar_returns. pose proof (scalar_range x) as R. rewrite (unsigned_min ty U) in *.
  assert (0 < 2 ^ to_Z k) by (apply Z.pow_pos_nonneg; lia).
  split; [apply Z.div_pos; lia|]. pose proof (Z.div_le_upper_bound (to_Z x) (2 ^ to_Z k) (to_Z x)). nia.
Qed.

(** [|] and [&] of two numbers below [2^w] stay below [2^w]. *)
Lemma bits_small w z : 0 <= w -> 0 <= z -> (forall i, w <= i -> Z.testbit z i = false) -> z < 2 ^ w.
Proof.
  intros Hw Hz H. assert (E : z mod 2 ^ w = z).
  { apply Z.bits_inj'. intros i Hi. destruct (Z.lt_ge_cases i w) as [L|L].
    - now apply Z.mod_pow2_bits_low.
    - rewrite (H i L). now apply Z.mod_pow2_bits_high. }
  rewrite <- E. apply Z.mod_pos_bound. now apply Z.pow_pos_nonneg.
Qed.
Lemma small_bits w z i : 0 <= z < 2 ^ w -> w <= i -> Z.testbit z i = false.
Proof.
  intros Hz Hi. assert (0 <= w) by (destruct (Z.lt_ge_cases w 0) as [L|]; [rewrite (Z.pow_neg_r 2 w L) in Hz; lia | lia]).
  rewrite <- (Z.mod_small z (2 ^ w) Hz). apply Z.mod_pow2_bits_high. lia.
Qed.

Lemma or_value {ty} (x y : scalar ty) : fixed_unsigned ty -> to_Z (scalar_or x y) = Z.lor (to_Z x) (to_Z y).
Proof.
  intros (U & P & M). unfold scalar_or, scalar_or_default.
  pose proof (scalar_range x) as Rx. pose proof (scalar_range y) as Ry. rewrite (unsigned_min ty U), M in *.
  assert (0 <= Z.lor (to_Z x) (to_Z y)) by (apply Z.lor_nonneg; lia).
  assert (Z.lor (to_Z x) (to_Z y) < 2 ^ scalar_bits ty).
  { apply bits_small; [lia | assumption |]. intros i Hi.
    rewrite Z.lor_spec, (small_bits (scalar_bits ty) (to_Z x) i), (small_bits (scalar_bits ty) (to_Z y) i); auto; lia. }
  destruct (mk_scalar_returns ty (Z.lor (to_Z x) (to_Z y))) as (r & -> & Hr); [rewrite (unsigned_min ty U), M; lia|exact Hr].
Qed.

Lemma and_value {ty} (x y : scalar ty) : fixed_unsigned ty -> to_Z (scalar_and x y) = Z.land (to_Z x) (to_Z y).
Proof.
  intros (U & P & M). unfold scalar_and, scalar_or_default.
  pose proof (scalar_range x) as Rx. pose proof (scalar_range y) as Ry. rewrite (unsigned_min ty U), M in *.
  assert (0 <= Z.land (to_Z x) (to_Z y)) by (apply Z.land_nonneg; lia).
  assert (Z.land (to_Z x) (to_Z y) < 2 ^ scalar_bits ty).
  { apply bits_small; [lia | assumption |]. intros i Hi.
    rewrite Z.land_spec, (small_bits (scalar_bits ty) (to_Z x) i); auto; lia. }
  destruct (mk_scalar_returns ty (Z.land (to_Z x) (to_Z y))) as (r & -> & Hr); [rewrite (unsigned_min ty U), M; lia|exact Hr].
Qed.

Lemma eqb_spec {ty} (x y : scalar ty) : reflect (to_Z x = to_Z y) (scalar_eqb x y).
Proof. apply Z.eqb_spec. Qed.
Lemma neqb_spec {ty} (x y : scalar ty) : reflect (to_Z x <> to_Z y) (scalar_neqb x y).
Proof. unfold scalar_neqb. destruct (Z.eqb_spec (to_Z x) (to_Z y)); constructor; auto. Qed.
Lemma ltb_spec {ty} (x y : scalar ty) : reflect (to_Z x < to_Z y) (scalar_ltb x y).
Proof. apply Z.ltb_spec0. Qed.
Lemma leb_spec {ty} (x y : scalar ty) : reflect (to_Z x <= to_Z y) (scalar_leb x y).
Proof. apply Z.leb_spec0. Qed.
Lemma gtb_spec {ty} (x y : scalar ty) : reflect (to_Z x > to_Z y) (scalar_gtb x y).
Proof. unfold scalar_gtb. rewrite Z.gtb_ltb. destruct (Z.ltb_spec0 (to_Z y) (to_Z x)); constructor; lia. Qed.
Lemma geb_spec {ty} (x y : scalar ty) : reflect (to_Z x >= to_Z y) (scalar_geb x y).
Proof. unfold scalar_geb. rewrite Z.geb_leb. destruct (Z.leb_spec0 (to_Z y) (to_Z x)); constructor; lia. Qed.

(** Takes one step of a translated body, by the given fact about that step. *)
Tactic Notation "step" uconstr(fact) "as" simple_intropattern(r) simple_intropattern(H) :=
  eapply returns_bind; [eapply fact | cbn beta; intros r H].

(** * Slices as lists *)

(** The words of a slice. *)
Definition words (s : slice u64) : list u64 := slice_to_list s.

(** The number a row of words stands for: val(w) = Σ w[i]·2^(64·i). *)
Fixpoint val (w : list u64) : Z :=
  match w with
  | [] => 0
  | x :: rest => to_Z x + 2 ^ 64 * val rest
  end.

Lemma slice_length {T} (s : slice T) : Z.of_nat (length (slice_to_list s)) <= usize_max.
Proof. exact (proj2_sig s). Qed.

Lemma len_value {T} (s : slice T) : to_Z (slice_len s) = Z.of_nat (length (slice_to_list s)).
Proof. reflexivity. Qed.

Lemma slice_of_list_value {T} (l : list T) (d : slice T) :
  Z.of_nat (length l) <= usize_max -> slice_to_list (slice_of_list l d) = l.
Proof.
  intros H. unfold slice_of_list. destruct (Sumbool.sumbool_of_bool _) as [E|E]; [reflexivity|]. exfalso.
  unfold scalar_le_max in E. apply orb_false_iff in E. destruct E as [_ E]. apply Z.leb_gt in E. cbn in E. lia.
Qed.

Lemma list_update_split {T} (l : list T) : forall n x, (n < length l)%nat ->
  slice_list_update l n x = firstn n l ++ x :: skipn (S n) l.
Proof.
  induction l as [|y l IH]; cbn; intros n x H; [lia|].
  destruct n as [|n]; [reflexivity|]. cbn. f_equal. apply IH. lia.
Qed.
Lemma list_update_length {T} (l : list T) : forall n x, length (slice_list_update l n x) = length l.
Proof. induction l as [|y l IH]; intros [|n] x; cbn; auto. Qed.

Lemma index_returns {T} (s : slice T) (i : usize) :
  to_Z i < Z.of_nat (length (slice_to_list s)) ->
  returns (slice_index_usize s i) (fun x => nth_error (slice_to_list s) (Z.to_nat (to_Z i)) = Some x).
Proof.
  intros H. pose proof (usize_range i). unfold slice_index_usize.
  destruct (nth_error _ _) as [x|] eqn:E; [exists x; auto|]. apply nth_error_None in E. lia.
Qed.

Lemma update_returns {T} (s : slice T) (i : usize) x :
  to_Z i < Z.of_nat (length (slice_to_list s)) ->
  returns (slice_update_usize s i x) (fun s' =>
    slice_to_list s' = firstn (Z.to_nat (to_Z i)) (slice_to_list s) ++ x :: skipn (S (Z.to_nat (to_Z i))) (slice_to_list s)).
Proof.
  intros H. pose proof (usize_range i). unfold slice_update_usize. rewrite (proj2 (Z.ltb_lt _ _) H).
  eexists. split; [reflexivity|]. unfold slice_update. rewrite slice_of_list_value.
  - apply list_update_split. lia.
  - rewrite list_update_length. apply slice_length.
Qed.

(** * The value of a row of words *)

Lemma val_app l1 l2 : val (l1 ++ l2) = val l1 + 2 ^ (64 * Z.of_nat (length l1)) * val l2.
Proof.
  induction l1 as [|x l1 IH]; cbn [app val length]; [change (2 ^ (64 * Z.of_nat 0)) with 1; lia|]. rewrite IH.
  replace (64 * Z.of_nat (S (length l1))) with (64 + 64 * Z.of_nat (length l1)) by lia.
  rewrite Z.pow_add_r by lia. ring.
Qed.

Lemma val_bounds l : 0 <= val l < 2 ^ (64 * Z.of_nat (length l)).
Proof.
  induction l as [|x l IH]; cbn [val length]; [change (2 ^ (64 * Z.of_nat 0)) with 1; lia|]. pose proof (u64_range x).
  replace (64 * Z.of_nat (S (length l))) with (64 + 64 * Z.of_nat (length l)) by lia.
  rewrite Z.pow_add_r by lia. nia.
Qed.

Lemma val_split l n : (n <= length l)%nat ->
  val l = val (firstn n l) + 2 ^ (64 * Z.of_nat n) * val (skipn n l).
Proof.
  intros H. rewrite <- (firstn_skipn n l) at 1. rewrite val_app, firstn_length_le by exact H. reflexivity.
Qed.

Lemma skipn_nth {T} (l : list T) : forall n x, nth_error l n = Some x -> skipn n l = x :: skipn (S n) l.
Proof. induction l as [|y l IH]; intros [|n] x H; cbn in *; try discriminate; [congruence | now apply IH]. Qed.

Lemma firstn_nth {T} (l : list T) n x : nth_error l n = Some x -> firstn (S n) l = firstn n l ++ [x].
Proof.
  revert n. induction l as [|y l IH]; intros [|n] H; cbn in *; try discriminate; [congruence|].
  f_equal. now apply IH.
Qed.

Lemma div_pow2_twice z a b : 0 <= a -> 0 <= b -> z / 2 ^ a / 2 ^ b = z / 2 ^ (a + b).
Proof. intros Ha Hb. rewrite Z.pow_add_r by lia. apply Z.div_div; [apply Z.pow_nonzero | apply Z.pow_pos_nonneg]; lia. Qed.

(** Word [j], or 0 past the end. *)
Definition digit (l : list u64) (j : nat) : Z := match nth_error l j with Some x => to_Z x | None => 0 end.

Lemma digit_value l : forall j, digit l j = (val l / 2 ^ (64 * Z.of_nat j)) mod 2 ^ 64.
Proof.
  induction l as [|x l IH]; intros j.
  - unfold digit. rewrite nth_error_nil. cbn [val]. now rewrite Z.div_0_l by (apply Z.pow_nonzero; lia).
  - pose proof (u64_range x). destruct j as [|j]; cbn [val].
    + unfold digit. cbn [nth_error]. change (2 ^ (64 * Z.of_nat 0)) with 1.
      rewrite Z.div_1_r, Z.mul_comm, Z.mod_add by lia. symmetry. now apply Z.mod_small.
    + change (digit (x :: l) (S j)) with (digit l j). rewrite IH.
      replace (64 * Z.of_nat (S j)) with (64 + 64 * Z.of_nat j) by lia.
      rewrite <- div_pow2_twice by lia. do 2 f_equal.
      rewrite (Z.mul_comm (2 ^ 64)), Z.div_add by lia. rewrite Z.div_small by lia. lia.
Qed.

Lemma digit_nth l j x : nth_error l j = Some x -> digit l j = to_Z x.
Proof. intros H. unfold digit. now rewrite H. Qed.

(** The first [j] words are the value modulo 2^(64·j). *)
Lemma val_firstn l j : (j <= length l)%nat -> val (firstn j l) = val l mod 2 ^ (64 * Z.of_nat j).
Proof.
  intros H. rewrite (val_split l j H), Z.mul_comm, Z.mod_add by (apply Z.pow_nonzero; lia).
  symmetry. apply Z.mod_small. pose proof (val_bounds (firstn j l)) as B. now rewrite firstn_length_le in B.
Qed.

(** Replacing word [i] changes the value by the difference at its place. *)
Lemma val_replace l i old x : nth_error l i = Some old ->
  val (firstn i l ++ x :: skipn (S i) l) = val l + 2 ^ (64 * Z.of_nat i) * (to_Z x - to_Z old).
Proof.
  intros H. assert (L : (i < length l)%nat) by (apply nth_error_Some; congruence).
  rewrite (val_split l i) by lia. rewrite (skipn_nth l i old H), val_app, firstn_length_le by lia. cbn [val]. lia.
Qed.

Lemma replace_length {T} (l : list T) i x : (i < length l)%nat -> length (firstn i l ++ x :: skipn (S i) l) = length l.
Proof. intros H. rewrite length_app, firstn_length_le by lia. cbn [length]. rewrite length_skipn. lia. Qed.
