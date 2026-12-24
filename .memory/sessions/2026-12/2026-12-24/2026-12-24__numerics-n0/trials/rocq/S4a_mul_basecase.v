(** S4a: rezanova-bigint's schoolbook multiplication [mul_basecase_into] with what it calls, 64-bit digits. *)
From Stdlib Require Import ZArith Lia List.
Require Import Primitives.
Import Primitives.
Require Import Basecase_Funs.
Import Basecase_Funs.
Require Import Common.
Import ListNotations.
Open Scope Z_scope.

(** * One digit times one digit *)

(** [mul_add2]: [a·b + c + d] in two digits, low one first. It never overflows. *)
Lemma mul_add2_returns (a b c d : u64) :
  returns (limb_mul_add2 a b c d) (fun '(lo, hi) => to_Z lo + 2 ^ 64 * to_Z hi = to_Z a * to_Z b + to_Z c + to_Z d).
Proof.
  pose proof (u64_range a). pose proof (u64_range b). pose proof (u64_range c). pose proof (u64_range d).
  unfold limb_mul_add2. cbn zeta.
  set (total := to_Z a * to_Z b + to_Z c + to_Z d). assert (T : 0 <= total < 2 ^ 128) by (unfold total; nia).
  step (@mul_returns U128) as p1 E1;
    [cbn [scalar_min scalar_max]; unfold u128_min, u128_max; change (0 <= to_Z a * to_Z b <= 2 ^ 128 - 1); nia|].
  change (to_Z p1 = to_Z a * to_Z b) in E1.
  step (@add_returns U128) as p2 E2;
    [cbn [scalar_min scalar_max]; unfold u128_min, u128_max; change (0 <= to_Z p1 + to_Z c <= 2 ^ 128 - 1); nia|].
  change (to_Z p2 = to_Z p1 + to_Z c) in E2.
  step (@add_returns U128) as p E;
    [cbn [scalar_min scalar_max]; unfold u128_min, u128_max; change (0 <= to_Z p2 + to_Z d <= 2 ^ 128 - 1); nia|].
  change (to_Z p = to_Z p2 + to_Z d) in E. assert (Ep : to_Z p = total) by (unfold total; lia).
  step (cast_returns U128 U64 p fixed_u64) as lo Elo.
  step (shr_returns (ty := U128) p limb_LIMB_BITS fixed_u128) as h Eh; [cbn; lia|].
  change (to_Z limb_LIMB_BITS) with 64 in Eh.
  assert (Bh : 0 <= to_Z h < 2 ^ 64).
  { rewrite Eh, Ep. split; [apply Z.div_pos; lia | apply Z.div_lt_upper_bound; lia]. }
  step (cast_same_returns U128 U64 h fixed_u64 Bh) as hi Ehi.
  apply returns_ok. rewrite Elo, Ehi, Eh, Ep. cbn [scalar_bits]. pose proof (Z.div_mod total (2 ^ 64) ltac:(lia)). lia.
Qed.

(** * [for i in a..b] *)

Lemma range_next (i e : usize) :
  returns (core_ops_range_Range_Insts_CoreIterTraitsIteratorIterator_next Usize_Insts_CoreIterRangeStep
             {| core_ops_range_Range_start := i; core_ops_range_Range_end_ := e |})
    (fun '(o, r) => if to_Z i <? to_Z e
       then o = Some i /\ exists i1, to_Z i1 = to_Z i + 1 /\ r = {| core_ops_range_Range_start := i1; core_ops_range_Range_end_ := e |}
       else o = None).
Proof.
  pose proof (usize_range i). pose proof (usize_range e).
  unfold core_ops_range_Range_Insts_CoreIterTraitsIteratorIterator_next.
  assert (One : to_Z 1%usize = 1) by reflexivity. revert One. generalize (1%usize). intros one One. cbn.
  unfold Usize_Insts_CoreCmpPartialOrdUsize_partial_cmp, Z.ltb. cbn.
  destruct (to_Z i ?= to_Z e) eqn:C; cbn; try (apply returns_ok; reflexivity).
  rewrite Z.compare_lt_iff in C. unfold Usize_Insts_CoreIterRangeStep_forward_checked, usize_add.
  destruct (@add_returns Usize i one) as (i1 & -> & E1); [cbn [scalar_min scalar_max]; unfold usize_min; lia|].
  rewrite One in E1. cbn. apply returns_ok. split; [reflexivity|]. exists i1. split; [exact E1 | reflexivity].
Qed.

(** * A row times one digit *)

(** [mul_limb_add_in_place]: [acc += a·m], with the carry out of the top. *)
Lemma mul_limb_add_returns (acc a : slice u64) (m : u64) :
  (length (words a) <= length (words acc))%nat ->
  returns (nat_mul_mul_limb_add_in_place acc a m) (fun '(carry, acc') =>
    length (words acc') = length (words acc) /\
    val (words acc') + 2 ^ (64 * Z.of_nat (length (words a))) * to_Z carry = val (words acc) + val (words a) * to_Z m).
Proof.
  intros Hlen. unfold nat_mul_mul_limb_add_in_place, nat_mul_mul_limb_add_in_place_loop. cbn zeta.
  set (n := length (words a)) in *.
  apply returns_loop with
    (Inv := fun '(r, o, c) => core_ops_range_Range_end_ r = slice_len a /\
              length (words o) = length (words acc) /\
              let i := to_Z (core_ops_range_Range_start r) in
              i <= Z.of_nat n /\
              val (words o) + 2 ^ (64 * i) * to_Z c = val (words acc) + val (firstn (Z.to_nat i) (words a)) * to_Z m)
    (fuel := fun '(r, o, c) => (n - Z.to_nat (to_Z (core_ops_range_Range_start r)))%nat).
  2:{ cbn. change (to_Z 0%usize) with 0. change (to_Z 0%u64) with 0. repeat split; cbn; lia. }
  intros [[[i e] o] c] (He & Lo & Hi). cbn [core_ops_range_Range_start core_ops_range_Range_end_] in *. subst e.
  cbv zeta in Hi. destruct Hi as [Hi V]. pose proof (usize_range i) as I0.
  unfold nat_mul_mul_limb_add_in_place_loop_body.
  step range_next as [opt r1] Hr. rewrite len_value in Hr. fold (words a) in Hr. fold n in Hr.
  destruct (Z.ltb_spec (to_Z i) (Z.of_nat n)) as [L|L].
  - destruct Hr as [-> (i1 & E1 & ->)].
    step index_returns as x Ex; [fold (words a); fold n; lia|]. fold (words a) in Ex.
    step index_returns as y Ey; [fold (words o); lia|]. fold (words o) in Ey.
    step mul_add2_returns as [lo hi] Em.
    step update_returns as o1 Eo; [fold (words o); lia|]. fold (words o1) (words o) in Eo.
    apply returns_ok. cbn [core_ops_range_Range_start core_ops_range_Range_end_]. split; [|lia].
    split; [reflexivity|]. split; [rewrite Eo, replace_length; lia|]. cbv zeta. split; [lia|].
    rewrite Eo, (val_replace _ _ _ _ Ey), E1, Z2Nat.id by lia.
    replace (Z.to_nat (to_Z i + 1)) with (S (Z.to_nat (to_Z i))) by lia.
    rewrite (firstn_nth _ _ _ Ex), val_app, firstn_length_le, Z2Nat.id by (fold n; lia). cbn [val].
    replace (64 * (to_Z i + 1)) with (64 * to_Z i + 64) by lia. rewrite Z.pow_add_r by lia.
    set (P := 2 ^ (64 * to_Z i)) in *. set (B := 2 ^ 64) in *.
    replace (val (words o) + P * (to_Z lo - to_Z y) + P * B * to_Z hi)
      with (val (words o) + P * (to_Z lo + B * to_Z hi) - P * to_Z y) by ring.
    rewrite Em. rewrite Z.mul_0_r. lia.
  - subst opt. apply returns_ok. assert (Ei : to_Z i = Z.of_nat n) by lia.
    rewrite Ei, Nat2Z.id in V. unfold n in V at 2. rewrite firstn_all in V. split; [exact Lo | exact V].
Qed.

(** * [&mut out[j..j + n]] *)

(** The piece, and the whole row once a changed piece of the same length is back in its place. *)
Lemma index_mut_returns (out : slice u64) (j e : usize) (n : nat) :
  to_Z e = to_Z j + Z.of_nat n -> to_Z e <= Z.of_nat (length (words out)) ->
  returns (core_slice_index_Slice_index_mut (core_slice_index_SliceIndexRangeUsizeSliceInst u64) out
             {| core_ops_range_Range_start := j; core_ops_range_Range_end_ := e |})
    (fun '(piece, back) =>
       let at_j := Z.to_nat (to_Z j) in
       words piece = firstn n (skipn at_j (words out)) /\
       forall changed, length (words changed) = n ->
         words (back changed) = firstn at_j (words out) ++ words changed ++ skipn (at_j + n) (words out)).
Proof.
  intros He Hlen. pose proof (usize_range j) as J0. pose proof (slice_length out) as Hmax. fold (words out) in Hmax.
  unfold core_slice_index_Slice_index_mut. cbn. unfold core_slice_index_SliceIndexRangeUsizeSlice_index_mut.
  unfold range_fits, range_piece, range_put_back.
  cbn [core_ops_range_Range_start core_ops_range_Range_end_]. fold (words out).
  replace (Z.to_nat (to_Z e)) with (Z.to_nat (to_Z j) + n)%nat by lia. set (at_j := Z.to_nat (to_Z j)).
  rewrite (proj2 (Nat.leb_le _ _)), (proj2 (Nat.leb_le _ _)) by lia. cbn [andb].
  replace (at_j + n - at_j)%nat with n by lia.
  apply returns_ok. cbv zeta. split.
  - unfold words at 1. apply slice_of_list_value. rewrite length_firstn, length_skipn. lia.
  - intros changed Hc. unfold words at 1. fold (words changed). rewrite <- Hc at 1. rewrite firstn_all.
    apply slice_of_list_value. rewrite !length_app, firstn_length_le, length_skipn by lia. lia.
Qed.

(** * The rows added up *)

(** The loop over the shorter factor: after its first [j] digits, [out] holds [long · short[..j]]. *)
Lemma rows_returns (out long short : slice u64) :
  length (words out) = (length (words long) + length (words short))%nat ->
  val (words out) = 0 ->
  returns (nat_mul_mul_basecase_into_loop (words short, 0%usize) out long) (fun out' =>
    length (words out') = length (words out) /\ val (words out') = val (words long) * val (words short)).
Proof.
  intros Hlen Hzero. set (n := length (words long)) in *. set (s := length (words short)) in *.
  pose proof (slice_length out) as Hmax. fold (words out) in Hmax. rewrite Hlen in Hmax.
  unfold nat_mul_mul_basecase_into_loop.
  apply returns_loop with
    (Inv := fun '(it, o) => let j := Z.to_nat (to_Z (snd it)) in
              (j <= s)%nat /\ fst it = skipn j (words short) /\ length (words o) = (n + s)%nat /\
              val (words o) = val (words long) * val (firstn j (words short)))
    (fuel := fun '(it, o) => length (fst it)).
  2:{ cbn [fst snd]. change (to_Z 0%usize) with 0. cbn. rewrite Hzero. repeat split; [lia | exact Hlen | lia]. }
  intros [[rest count] o] I. cbn [fst snd] in I. cbv zeta in I. destruct I as (Lj & Hrest & Lo & V).
  pose proof (usize_range count) as C0. set (j := Z.to_nat (to_Z count)) in *.
  assert (Ej : to_Z count = Z.of_nat j) by lia.
  unfold nat_mul_mul_basecase_into_loop_body,
    core_iter_adapters_enumerate_Enumerate_Insts_CoreIterTraitsIteratorIteratorPairUsizeClause0_Item_next.
  assert (One : to_Z 1%usize = 1) by reflexivity. revert One. generalize (1%usize). intros one One.
  destruct rest as [|m rest]; cbn [bind core_iter_traits_iterator_Iterator_t_next
    core_slice_iter_Iter_Insts_CoreIterTraitsIteratorIteratorSharedAT
    core_slice_iter_Iter_Insts_CoreIterTraitsIteratorIteratorSharedAT_next].
  { apply returns_ok. assert (j = s).
    { assert (L : length (skipn j (words short)) = 0%nat) by now rewrite <- Hrest. rewrite length_skipn in L. fold s in L. lia. }
    split; [lia|]. rewrite V. subst j. replace (Z.to_nat (to_Z count)) with s by lia. unfold s. now rewrite firstn_all. }
  assert (Js : (j < s)%nat).
  { assert (L : length (skipn j (words short)) = S (length rest)) by now rewrite <- Hrest. rewrite length_skipn in L. fold s in L. lia. }
  assert (Em : nth_error (words short) j = Some m).
  { rewrite <- (Nat.add_0_r j), <- nth_error_skipn, <- Hrest. reflexivity. }
  assert (Hrest1 : rest = skipn (S j) (words short)).
  { rewrite (skipn_nth _ _ _ Em) in Hrest. congruence. }
  destruct (@add_returns Usize count one) as (count1 & Ec & Ec1); [cbn [scalar_min scalar_max]; unfold usize_min; lia|].
  rewrite One in Ec1. unfold usize_add at 1. rewrite Ec. cbn [bind].
  assert (Ej1 : Z.to_nat (to_Z count1) = S j) by lia.
  (* what the turn must do to the value *)
  assert (Goal1 : forall o1 : slice u64, length (words o1) = (n + s)%nat ->
            val (words o1) = val (words o) + 2 ^ (64 * Z.of_nat j) * (val (words long) * to_Z m) ->
            returns (Ok (@Cont _ (slice u64) ((rest, count1), o1))) (fun out0 => match out0 with
              | Cont y => (let '(it, o2) := y in let j0 := Z.to_nat (to_Z (snd it)) in
                  (j0 <= s)%nat /\ fst it = skipn j0 (words short) /\ length (words o2) = (n + s)%nat /\
                  val (words o2) = val (words long) * val (firstn j0 (words short))) /\
                  ((let '(it, _) := y in length (fst it)) < S (length rest))%nat
              | Done r => length (words r) = length (words out) /\ val (words r) = val (words long) * val (words short)
              end)).
  { intros o1 Lo1 Vo1. apply returns_ok. cbn [fst snd]. cbv zeta. rewrite Ej1. split; [|lia].
    split; [lia|]. split; [exact Hrest1|]. split; [exact Lo1|].
    rewrite Vo1, V, (firstn_nth _ _ _ Em), val_app, firstn_length_le by (fold s; lia). cbn [val]. ring. }
  destruct (eqb_spec m 0%u64) as [M0|M0].
  { change (to_Z 0%u64) with 0 in M0. apply Goal1; [exact Lo | rewrite M0; lia]. }
  step (@add_returns Usize) as e Ee; [cbn [scalar_min scalar_max]; unfold usize_min; rewrite len_value; fold (words long); fold n; lia|].
  rewrite len_value in Ee. fold (words long) in Ee. fold n in Ee.
  step (index_mut_returns o count e n Ee) as [piece back] [Hp Hb]; [lia|]. fold j in Hp, Hb.
  assert (Lp : length (words piece) = n) by (rewrite Hp, length_firstn, length_skipn; lia).
  step mul_limb_add_returns as [carry s1] [Ls1 Vs1]; [fold n; lia|]. fold n in Vs1.
  step (@add_returns Usize) as t Et; [cbn [scalar_min scalar_max]; unfold usize_min; rewrite len_value; fold (words long); fold n; lia|].
  rewrite len_value in Et. fold (words long) in Et. fold n in Et.
  specialize (Hb s1 ltac:(lia)).
  assert (Lb : length (words (back s1)) = (n + s)%nat)
    by (rewrite Hb, !length_app, firstn_length_le, length_skipn by lia; lia).
  step update_returns as o1 Eo; [fold (words (back s1)); lia|]. fold (words o1) (words (back s1)) in Eo.
  assert (At : Z.to_nat (to_Z t) = (j + n)%nat) by lia. rewrite At in Eo.
  apply Goal1; [rewrite Eo, replace_length; lia|].
  (* the digit that receives the carry was still 0 *)
  destruct (nth_error (words o) (j + n)) as [old|] eqn:Eold; [|apply nth_error_None in Eold; lia].
  assert (Old0 : to_Z old = 0).
  { rewrite <- (digit_nth _ _ _ Eold), digit_value, V. rewrite Z.div_small; [reflexivity|].
    pose proof (val_bounds (words long)) as B1. fold n in B1.
    pose proof (val_bounds (firstn j (words short))) as B2. rewrite firstn_length_le in B2 by (fold s; lia).
    replace (64 * Z.of_nat (j + n)) with (64 * Z.of_nat n + 64 * Z.of_nat j) by lia. rewrite Z.pow_add_r by lia. nia. }
  assert (Eold' : nth_error (words (back s1)) (j + n) = Some old).
  { rewrite Hb, app_assoc, nth_error_app2; rewrite length_app, firstn_length_le by lia; [|lia].
    replace (j + n - (j + length (words s1)))%nat with 0%nat by lia. now rewrite nth_error_skipn, Nat.add_0_r. }
  rewrite Eo, (val_replace _ _ _ _ Eold'), Old0, Hb, !val_app, firstn_length_le, Ls1, Lp by lia.
  assert (Vsplit : val (words o) = val (firstn j (words o)) +
            2 ^ (64 * Z.of_nat j) * (val (words piece) + 2 ^ (64 * Z.of_nat n) * val (skipn (j + n) (words o)))).
  { rewrite (val_split (words o) j) at 1 by lia. rewrite (val_split (skipn j (words o)) n) by (rewrite length_skipn; lia).
    now rewrite <- Hp, skipn_skipn, (Nat.add_comm n j). }
  rewrite Vsplit.
  replace (64 * Z.of_nat (j + n)) with (64 * Z.of_nat j + 64 * Z.of_nat n) by lia. rewrite Z.pow_add_r by lia.
  replace (val (words s1)) with (val (words piece) + val (words long) * to_Z m - 2 ^ (64 * Z.of_nat n) * to_Z carry) by lia.
  ring.
Qed.

(** * The theorem *)

Lemma val_zeros n : val (repeat 0%u64 n) = 0.
Proof. induction n as [|n IH]; [reflexivity|]. cbn [repeat val]. rewrite IH. reflexivity. Qed.

(** S4a. If [out] has as many digits as [a] and [b] together, then [mul_basecase_into] returns (it does not panic),
    and what it leaves in [out] is the product: [val(out) = val(a)·val(b)]. *)
Theorem mul_basecase_into_correct (out a b : slice u64) :
  length (words out) = (length (words a) + length (words b))%nat ->
  exists out' : slice u64, nat_mul_mul_basecase_into out a b = Ok out' /\
    length (words out') = length (words out) /\
    val (words out') = val (words a) * val (words b).
Proof.
  intros Hlen. pose proof (slice_length out) as Hmax. fold (words out) in Hmax.
  unfold nat_mul_mul_basecase_into. cbn zeta.
  step (@add_returns Usize) as sum Es;
    [cbn [scalar_min scalar_max]; unfold usize_min; rewrite !len_value; fold (words a) (words b); lia|].
  rewrite !len_value in Es. fold (words a) (words b) in Es.
  destruct (eqb_spec (slice_len out) sum) as [E|E]; rewrite len_value in E; fold (words out) in E; [cbn [massert bind] | lia].
  apply returns_bind with (P := fun o => length (words o) = length (words out) /\ val (words o) = 0).
  { unfold core_slice_Slice_fill. cbn [core_clone_Clone_clone core_clone_CloneU64 bind]. apply returns_ok.
    unfold words at 1 3. rewrite slice_of_list_value by (rewrite repeat_length; exact Hmax).
    split; [apply repeat_length | apply val_zeros]. }
  intros o [Lo Zo].
  destruct (geb_spec (slice_len a) (slice_len b)) as [G|G]; cbn [bind].
  - rewrite <- Lo. apply rows_returns; [lia | exact Zo].
  - rewrite <- Lo, Z.mul_comm. apply rows_returns; [lia | exact Zo].
Qed.
