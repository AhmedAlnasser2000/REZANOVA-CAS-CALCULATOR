(** S2: [rad_mul], the product of two radius mantissas, rounded up to 30 bits. *)
Require Import Primitives.
Import Primitives.
Require Import Samples_Funs.
Import Samples_Funs.
Require Import Common.
From Stdlib Require Import ZArith Lia Reals Lra.
Open Scope Z_scope.

(** The same facts over the integers: [q] is [p / 2^s] rounded up. *)
Lemma round_up_div p s : 0 <= p -> 0 <= s ->
  let q := (p + (2 ^ s - 1)) / 2 ^ s in p <= q * 2 ^ s < p + 2 ^ s.
Proof.
  intros Hp Hs q. subst q. assert (0 < 2 ^ s) by (apply Z.pow_pos_nonneg; lia).
  pose proof (Z.div_mod (p + (2 ^ s - 1)) (2 ^ s)). pose proof (Z.mod_pos_bound (p + (2 ^ s - 1)) (2 ^ s)). nia.
Qed.

Lemma rad_mul_integers (a b : u32) :
  2 ^ 29 <= to_Z a < 2 ^ 30 -> 2 ^ 29 <= to_Z b < 2 ^ 30 ->
  returns (rad_mul a b) (fun '(r, e) =>
    2 ^ 29 <= to_Z r < 2 ^ 30 /\ 0 <= to_Z e /\
    to_Z a * to_Z b <= to_Z r * 2 ^ to_Z e /\
    (to_Z r * 2 ^ to_Z e - to_Z a * to_Z b) * 2 ^ 29 <= to_Z a * to_Z b).
Proof.
  intros Ha Hb. unfold rad_mul.
  step (cast_same_returns U32 U64 a fixed_u64) as a' Ea; [cbn; lia|].
  step (cast_same_returns U32 U64 b fixed_u64) as b' Eb; [cbn; lia|].
  assert (P : 2 ^ 58 <= to_Z a * to_Z b < 2 ^ 60) by nia.
  step (@mul_returns U64) as p Ep; [cbn; unfold u64_min, u64_max; nia|]. rewrite Ea, Eb in Ep.
  step (shl_returns (ty := U64) _ _ fixed_u64) as top Etop; [cbn; lia|]. cbn in Etop.
  set (P0 := to_Z a * to_Z b) in *.
  apply returns_bind with (P := fun s => (to_Z s = 30 /\ 2 ^ 59 <= P0) \/ (to_Z s = 29 /\ P0 < 2 ^ 59)).
  { destruct (geb_spec p top); apply returns_ok; [left | right]; split; try reflexivity; lia. }
  intros s Hs.
  assert (S : 29 <= to_Z s <= 30) by lia.
  step (shl_returns (ty := U64) _ _ fixed_u64) as one Eone; [cbn; lia|].
  assert (Eone' : to_Z one = 2 ^ to_Z s).
  { rewrite Eone. change (to_Z 1%u64) with 1. rewrite Z.mul_1_l.
    apply Z.mod_small. cbn. destruct Hs as [[-> _]|[-> _]]; cbn; lia. }
  assert (T : 2 ^ 29 <= 2 ^ to_Z s <= 2 ^ 30) by (destruct Hs as [[-> _]|[-> _]]; lia).
  step (@sub_returns U64) as mask Emask; [cbn; unfold u64_min, u64_max; cbn; lia|]. change (to_Z 1%u64) with 1 in Emask.
  step (@add_returns U64) as sum Esum; [cbn; unfold u64_min, u64_max; lia|].
  step (shr_returns (ty := U64) _ _ fixed_u64) as q Eq; [cbn; lia|].
  assert (Q : to_Z q = (P0 + (2 ^ to_Z s - 1)) / 2 ^ to_Z s) by (rewrite Eq, Esum, Ep, Emask, Eone'; reflexivity).
  pose proof (round_up_div P0 (to_Z s)) as R. cbn zeta in R. rewrite <- Q in R. specialize (R ltac:(lia) ltac:(lia)).
  step (shl_returns (ty := U64) _ _ fixed_u64) as full Efull; [cbn; lia|]. cbn in Efull.
  destruct (eqb_spec q full) as [F|F]; rewrite Efull in F.
  - step (shl_returns (ty := U32) _ _ fixed_u32) as r Er; [cbn; lia|]. cbn in Er.
    step (@add_returns U32) as e Ee; [cbn; unfold u32_min, u32_max; lia|]. change (to_Z 1%u32) with 1 in Ee.
    apply returns_ok. rewrite Er, Ee, Z.pow_add_r by lia. rewrite F in R. lia.
  - step (cast_returns U64 U32 q fixed_u32) as r Er. cbn in Er.
    assert (B : 2 ^ 29 <= to_Z q <= 2 ^ 30) by (destruct Hs as [[Es L]|[Es L]]; rewrite Es in R; lia).
    rewrite Z.mod_small in Er by lia.
    apply returns_ok. rewrite Er. destruct Hs as [[Es L]|[Es L]]; rewrite Es in *; lia.
Qed.

(** S2. For all [a] and [b] in [2^29, 2^30), [rad_mul] returns (it does not panic, so nothing overflows) a pair
    [(r, e)] with [2^29 <= r < 2^30] and [a·b <= r·2^e <= a·b + a·b / 2^29] over the reals. *)
Theorem rad_mul_correct (a b : u32) :
  2 ^ 29 <= to_Z a < 2 ^ 30 -> 2 ^ 29 <= to_Z b < 2 ^ 30 ->
  exists r e : u32, rad_mul a b = Ok (r, e) /\
    2 ^ 29 <= to_Z r < 2 ^ 30 /\
    (let product := (IZR (to_Z a) * IZR (to_Z b))%R in
     let result := (IZR (to_Z r) * powerRZ 2 (to_Z e))%R in
     product <= result <= product + product / 2 ^ 29)%R.
Proof.
  intros Ha Hb. destruct (rad_mul_integers a b Ha Hb) as ([r e] & E & Hr & He & L & U).
  exists r, e. split; [exact E|]. split; [exact Hr|]. cbn zeta.
  replace (powerRZ 2 (to_Z e)) with (IZR (2 ^ to_Z e))
    by (rewrite <- (Z2Nat.id (to_Z e) He), <- pow_powerRZ, pow_IZR; reflexivity).
  rewrite <- !mult_IZR. split; [now apply IZR_le|].
  apply IZR_le in U. rewrite mult_IZR, minus_IZR in U.
  replace (2 ^ 29)%R with (IZR (2 ^ 29)) by (rewrite pow_IZR; reflexivity).
  assert (0 < IZR (2 ^ 29))%R by (apply IZR_lt; lia).
  apply (Rmult_le_reg_r (IZR (2 ^ 29))); [assumption|].
  rewrite Rmult_plus_distr_r. unfold Rdiv. rewrite (Rmult_assoc _ (/ _)), Rinv_l by lra. lra.
Qed.
