(** S1: [round_shr], division by 2^k rounded to the nearest number, ties to even. *)
From Stdlib Require Import ZArith Lia List Bool.
Require Import Primitives.
Import Primitives.
Require Import Samples_Funs.
Import Samples_Funs.
Require Import Common.
Import ListNotations.
Open Scope Z_scope.

(** * Arithmetic behind the code *)

(** Two neighbouring words shifted together give 64 bits from the middle. *)
Lemma funnel_shift y b : 0 < b < 64 ->
  Z.lor ((y mod 2 ^ 64) / 2 ^ b) ((((y / 2 ^ 64) mod 2 ^ 64) * 2 ^ (64 - b)) mod 2 ^ 64) = (y / 2 ^ b) mod 2 ^ 64.
Proof.
  intros Hb. apply Z.bits_inj'. intros i Hi.
  rewrite Z.lor_spec, Z.div_pow2_bits by lia.
  destruct (Z.lt_ge_cases i 64) as [L|L].
  2:{ rewrite !(Z.mod_pow2_bits_high _ 64) by lia. reflexivity. }
  rewrite !(Z.mod_pow2_bits_low _ 64 i) by lia. rewrite Z.mul_pow2_bits, Z.div_pow2_bits by lia.
  destruct (Z.lt_ge_cases (i + b) 64) as [M|M].
  - rewrite Z.mod_pow2_bits_low by lia. rewrite (Z.testbit_neg_r _ (i - (64 - b))) by lia. apply orb_false_r.
  - rewrite Z.mod_pow2_bits_high by lia. rewrite Z.mod_pow2_bits_low, Z.div_pow2_bits by lia.
    rewrite orb_false_l. f_equal. lia.
Qed.

(** Bit [b] of a word is a bit of the whole number, *)
Lemma bit_of_word y b : 0 <= b < 64 -> ((y mod 2 ^ 64) / 2 ^ b) mod 2 = (y / 2 ^ b) mod 2.
Proof. intros H. rewrite <- !Z.testbit_spec' by lia. now rewrite Z.mod_pow2_bits_low by lia. Qed.

(** and so are the bits below it. *)
Lemma low_of_word y b : 0 <= b <= 64 -> (y mod 2 ^ 64) mod 2 ^ b = y mod 2 ^ b.
Proof.
  intros H. apply Z.bits_inj'. intros i Hi. destruct (Z.lt_ge_cases i b) as [L|L].
  - rewrite !(Z.mod_pow2_bits_low _ b) by lia. apply Z.mod_pow2_bits_low. lia.
  - now rewrite !(Z.mod_pow2_bits_high _ b) by lia.
Qed.

Lemma mod_pow2_split z a b : 0 <= a -> 0 <= b -> z mod 2 ^ (a + b) = z mod 2 ^ a + 2 ^ a * ((z / 2 ^ a) mod 2 ^ b).
Proof.
  intros Ha Hb. rewrite Z.pow_add_r by lia.
  apply Z.rem_mul_r; [apply Z.pow_nonzero | apply Z.pow_pos_nonneg]; lia.
Qed.

(** What S1 promises: [r] is [m / 2^k] rounded to nearest, a tie goes to the even number, and exact values stay exact. *)
Definition rounds_to_nearest_even (r m k : Z) : Prop :=
  2 * Z.abs (r * 2 ^ k - m) <= 2 ^ k /\
  (2 * Z.abs (r * 2 ^ k - m) = 2 ^ k -> Z.even r = true) /\
  ((2 ^ k | m) -> r * 2 ^ k = m).

(** The rule in the code: go up when the first dropped bit is 1 and either a later dropped bit is 1 or the kept part
    is odd. *)
Lemma rounding_rule m h (up : Z) : 0 <= h ->
  let half := (m / 2 ^ h) mod 2 in
  let rest := m mod 2 ^ h in
  let kept := m / 2 ^ (h + 1) in
  up = (if (half =? 1) && (negb (rest =? 0) || (kept mod 2 =? 1)) then 1 else 0) ->
  rounds_to_nearest_even (kept + up) m (h + 1).
Proof.
  intros Hh half rest kept Hup. set (K := 2 ^ h) in *. assert (HK : 0 < K) by (apply Z.pow_pos_nonneg; lia).
  assert (E : m = 2 * K * kept + K * half + rest).
  { unfold kept, half, rest. fold K. rewrite Z.pow_add_r by lia. fold K. change (2 ^ 1) with 2.
    rewrite <- Z.div_div by lia.
    pose proof (Z.div_mod m K ltac:(lia)). pose proof (Z.div_mod (m / K) 2 ltac:(lia)). nia. }
  assert (Hhalf : 0 <= half < 2) by (apply Z.mod_pos_bound; lia).
  assert (Hrest : 0 <= rest < K) by (apply Z.mod_pos_bound; lia).
  unfold rounds_to_nearest_even. replace (2 ^ (h + 1)) with (2 * K) by (rewrite Z.pow_add_r by lia; fold K; lia).
  assert (Hodd : (kept mod 2 =? 1) = Z.odd kept) by (rewrite Zmod_odd; destruct (Z.odd kept); reflexivity).
  rewrite Hodd in Hup. clearbody half rest kept.
  assert (Hexact : (2 * K | m) -> half = 0 /\ rest = 0).
  { intros [c Hc]. assert (K * half + rest = 2 * K * (c - kept)) by lia. assert (c = kept) by nia. subst c. nia. }
  destruct (Z.eqb_spec half 1) as [H1|H1]; destruct (Z.eqb_spec rest 0) as [H2|H2]; cbn in Hup;
    try destruct (Z.odd kept) eqn:Od; subst up; rewrite E;
    repeat split; intros; try (rewrite <- E in *; destruct (Hexact ltac:(assumption))); try lia; try nia;
    rewrite ?Z.add_0_r, <- ?Z.negb_odd, ?Z.odd_add, ?Od; try reflexivity;
    exfalso; assert (half = 0 \/ half = 1) as [->| ->] by lia; nia.
Qed.

(** * Words of a slice *)

Lemma word_returns (m : slice u64) (i : usize) :
  returns (word m i) (fun r => to_Z r = digit (words m) (Z.to_nat (to_Z i))).
Proof.
  pose proof (usize_range i). unfold word. destruct (ltb_spec i (slice_len m)) as [L|L]; rewrite len_value in L.
  - eapply returns_weaken; [exact (index_returns m i L)|]. cbn beta. intros x Hx. symmetry. now apply digit_nth.
  - apply returns_ok. change (to_Z 0%u64) with 0. unfold digit, words.
    now rewrite (proj2 (nth_error_None _ _)) by lia.
Qed.

(** * The loops *)

Section Loops.
Variables (m : slice u64) (k : usize).
Let n : nat := length (words m).
Let M : Z := val (words m).
Hypothesis k_small : to_Z k < 64 * Z.of_nat n.
Hypothesis fits : 8 * Z.of_nat n <= usize_max.

(** Loop 0 writes [M / 2^k], word by word. *)
Lemma loop0_returns (out : slice u64) (nn ws : usize) (bits : u32) :
  length (words out) = n -> to_Z nn = Z.of_nat n -> to_Z ws = to_Z k / 64 -> to_Z bits = to_Z k mod 64 ->
  returns (round_shr_loop0 out m nn ws bits 0%usize) (fun out' => length (words out') = n /\ val (words out') = M / 2 ^ to_Z k).
Proof.
  intros Hout Hn Hws Hbits. pose proof (usize_range k) as K0. pose proof (Z.div_mod (to_Z k) 64 ltac:(lia)) as Ek.
  pose proof (Z.mod_pos_bound (to_Z k) 64 ltac:(lia)) as Bk.
  assert (Wn : 0 <= to_Z k / 64 < Z.of_nat n) by (split; [apply Z.div_pos; lia | apply Z.div_lt_upper_bound; lia]).
  unfold round_shr_loop0.
  apply returns_loop with
    (Inv := fun '(o, i) => length (words o) = n /\ to_Z i <= Z.of_nat n /\
              val (firstn (Z.to_nat (to_Z i)) (words o)) = (M / 2 ^ to_Z k) mod 2 ^ (64 * to_Z i))
    (fuel := fun '(o, i) => (n - Z.to_nat (to_Z i))%nat).
  2:{ change (to_Z 0%usize) with 0. repeat split; [assumption | lia | now rewrite Z.mod_1_r]. }
  intros [o i] (Lo & Li & Vo). pose proof (usize_range i) as I0. unfold round_shr_loop0_body.
  destruct (ltb_spec i nn) as [L|L].
  2:{ apply returns_ok. split; [exact Lo|]. assert (Ei : to_Z i = Z.of_nat n) by lia.
      rewrite Ei, Nat2Z.id, <- Lo, firstn_all, Lo in Vo. rewrite Vo. apply Z.mod_small.
      pose proof (val_bounds (words m)) as B. fold M n in B. assert (1 <= 2 ^ to_Z k) by (apply (Z.pow_le_mono_r 2 0); lia).
      split; [apply Z.div_pos; lia|]. apply Z.div_lt_upper_bound; nia. }
  step (@add_returns Usize) as i1 E1; [cbn [scalar_min scalar_max]; unfold usize_min; lia|].
  step word_returns as lo Elo.
  step (@add_returns Usize) as i2 E2; [cbn [scalar_min scalar_max]; unfold usize_min; change (to_Z 1%usize) with 1; lia|].
  change (to_Z 1%usize) with 1 in E2.
  step word_returns as hi Ehi. rewrite digit_value in Elo, Ehi. fold M in Elo, Ehi. rewrite Z2Nat.id in Elo, Ehi by lia.
  set (Y := M / 2 ^ (64 * to_Z i1)) in *.
  replace (64 * to_Z i2) with (64 * to_Z i1 + 64) in Ehi by lia. rewrite <- div_pow2_twice in Ehi by lia. fold Y in Ehi.
  apply returns_bind with (P := fun w => to_Z w = (M / 2 ^ to_Z k / 2 ^ (64 * to_Z i)) mod 2 ^ 64).
  { replace (M / 2 ^ to_Z k / 2 ^ (64 * to_Z i)) with (Y / 2 ^ to_Z bits)
      by (unfold Y; rewrite !div_pow2_twice by lia; f_equal; f_equal; lia).
    destruct (eqb_spec bits 0%u32) as [Z0|Z0]; change (to_Z 0%u32) with 0 in Z0.
    - apply returns_ok. rewrite Elo, Z0. now rewrite Z.div_1_r.
    - step (shr_returns (ty := U64) lo bits fixed_u64) as a Ea; [cbn; lia|].
      step (@sub_returns U32) as c Ec; [cbn [scalar_min scalar_max]; unfold u32_min, u32_max; change (to_Z 64%u32) with 64; lia|].
      change (to_Z 64%u32) with 64 in Ec.
      step (shl_returns (ty := U64) hi c fixed_u64) as b Eb; [cbn; lia|].
      apply returns_ok. unfold u64_or. rewrite (or_value (ty := U64) a b fixed_u64), Ea, Eb, Elo, Ehi, Ec.
      apply funnel_shift. lia. }
  intros w Ew.
  step update_returns as o1 Eo; [fold (words o); lia|]. fold (words o1) (words o) in Eo.
  step (@add_returns Usize) as i3 E3; [cbn [scalar_min scalar_max]; unfold usize_min; change (to_Z 1%usize) with 1; lia|].
  change (to_Z 1%usize) with 1 in E3.
  apply returns_ok. split; [|lia]. split; [|split; [lia|]].
  - rewrite Eo. rewrite replace_length; lia.
  - rewrite E3. replace (Z.to_nat (to_Z i + 1)) with (S (Z.to_nat (to_Z i))) by lia.
    replace (firstn (S (Z.to_nat (to_Z i))) (words o1)) with (firstn (Z.to_nat (to_Z i)) (words o) ++ [w]).
    2:{ rewrite Eo. replace (S (Z.to_nat (to_Z i))) with (length (firstn (Z.to_nat (to_Z i)) (words o)) + 1)%nat
          by (rewrite firstn_length_le; lia). now rewrite firstn_app_2. }
    rewrite val_app, Vo, firstn_length_le by lia. cbn [val]. rewrite Z.mul_0_r, Z.add_0_r, Ew, Z2Nat.id by lia.
    replace (64 * (to_Z i + 1)) with (64 * to_Z i + 64) by lia. symmetry. apply mod_pow2_split; lia.
Qed.

(** Loop 1 finds out whether a word below the one with the half bit is not zero. *)
Lemma loop1_returns (h : usize) (low : u64) :
  to_Z h < 64 * Z.of_nat n ->
  returns (round_shr_loop1 m h low 0%usize) (fun r =>
    to_Z r = 0 <-> to_Z low = 0 /\ M mod 2 ^ (64 * (to_Z h / 64)) = 0).
Proof.
  intros Hh. pose proof (usize_range h) as H0.
  assert (Q : 0 <= to_Z h / 64 < Z.of_nat n) by (split; [apply Z.div_pos; lia | apply Z.div_lt_upper_bound; lia]).
  unfold round_shr_loop1.
  apply returns_loop with
    (Inv := fun '(r, j) => to_Z j <= to_Z h / 64 /\
              (to_Z r = 0 <-> to_Z low = 0 /\ val (firstn (Z.to_nat (to_Z j)) (words m)) = 0))
    (fuel := fun '(r, j) => (n - Z.to_nat (to_Z j))%nat).
  2:{ change (to_Z 0%usize) with 0. cbn. split; [lia | tauto]. }
  intros [r j] (Lj & Er). pose proof (usize_range j) as J0. unfold round_shr_loop1_body.
  step (@div_returns Usize) as q Eq; [reflexivity | change (to_Z 64%usize) with 64; lia |].
  change (to_Z 64%usize) with 64 in Eq.
  destruct (ltb_spec j q) as [L|L].
  - step index_returns as w Ew; [fold (words m); fold n; lia|]. fold (words m) in Ew.
    step (@add_returns Usize) as j1 E1; [cbn [scalar_min scalar_max]; unfold usize_min; change (to_Z 1%usize) with 1; lia|].
    change (to_Z 1%usize) with 1 in E1.
    apply returns_ok. split; [|lia]. split; [lia|].
    unfold u64_or. rewrite (or_value (ty := U64) r w fixed_u64), Z.lor_eq_0_iff, Er, E1.
    replace (Z.to_nat (to_Z j + 1)) with (S (Z.to_nat (to_Z j))) by lia.
    rewrite (firstn_nth _ _ _ Ew), val_app. cbn [val]. rewrite Z.mul_0_r, Z.add_0_r.
    pose proof (val_bounds (firstn (Z.to_nat (to_Z j)) (words m))). pose proof (u64_range w).
    assert (0 < 2 ^ (64 * Z.of_nat (length (firstn (Z.to_nat (to_Z j)) (words m))))) by (apply Z.pow_pos_nonneg; lia).
    split; [intros [[-> ->] ->]; split; lia | intros [-> S0]; nia].
  - apply returns_ok. replace (to_Z j) with (to_Z h / 64) in Er by lia.
    rewrite val_firstn, Z2Nat.id in Er by (fold n; lia). exact Er.
Qed.

(** Loop 2 adds the carry. *)
Lemma loop2_returns (out : slice u64) (nn : usize) (carry : u64) :
  length (words out) = n -> to_Z nn = Z.of_nat n -> 0 <= to_Z carry <= 1 ->
  val (words out) + to_Z carry < 2 ^ (64 * Z.of_nat n) ->
  returns (round_shr_loop2 out nn carry 0%usize) (fun out' =>
    length (words out') = n /\ val (words out') = val (words out) + to_Z carry).
Proof.
  intros Lout Hn Hc Hsmall. unfold round_shr_loop2.
  apply returns_loop with
    (Inv := fun '(o, c, i) => length (words o) = n /\ to_Z i <= Z.of_nat n /\ 0 <= to_Z c <= 1 /\
              val (words o) + 2 ^ (64 * to_Z i) * to_Z c = val (words out) + to_Z carry)
    (fuel := fun '(o, c, i) => (n - Z.to_nat (to_Z i))%nat).
  2:{ change (to_Z 0%usize) with 0. repeat split; try lia; assumption. }
  intros [[o c] i] (Lo & Li & Bc & Vo). pose proof (usize_range i) as I0. unfold round_shr_loop2_body.
  destruct (ltb_spec i nn) as [L|L].
  - step index_returns as w Ew; [fold (words o); lia|]. fold (words o) in Ew. pose proof (u64_range w).
    set (total := to_Z w + to_Z c).
    apply returns_bind with (P := fun '(s, b) => to_Z s = total mod 2 ^ 64 /\ b = (u64_max <? total)).
    { unfold core_num_U64_overflowing_add. step (wrap_returns U64 total fixed_u64) as s Es. apply returns_ok. now split. }
    intros [s b] [Es Eb].
    step update_returns as o1 Eo; [fold (words o); lia|]. fold (words o1) (words o) in Eo.
    apply returns_bind with (P := fun c1 => to_Z c1 = total / 2 ^ 64).
    { assert (T : 0 <= total <= 2 ^ 64) by lia. subst b.
      destruct (Z.ltb_spec u64_max total) as [G|G]; unfold u64_max in G; apply returns_ok.
      - change (to_Z 1%u64) with 1. replace total with (2 ^ 64) by lia. reflexivity.
      - change (to_Z 0%u64) with 0. symmetry. apply Z.div_small. lia. }
    intros c1 Ec.
    step (@add_returns Usize) as i1 E1; [cbn [scalar_min scalar_max]; unfold usize_min; change (to_Z 1%usize) with 1; lia|].
    change (to_Z 1%usize) with 1 in E1.
    pose proof (Z.div_mod total (2 ^ 64) ltac:(lia)) as D.
    apply returns_ok. split; [|lia]. split; [|split; [lia|split]].
    + rewrite Eo. rewrite replace_length; lia.
    + rewrite Ec. split; [apply Z.div_pos; lia|]. apply Z.lt_succ_r, Z.div_lt_upper_bound; lia.
    + rewrite Eo, (val_replace _ _ _ _ Ew), Z2Nat.id, E1, Es, Ec by lia.
      replace (64 * (to_Z i + 1)) with (64 * to_Z i + 64) by lia. rewrite Z.pow_add_r by lia. unfold total in *. nia.
  - apply returns_ok. split; [exact Lo|]. assert (Ei : to_Z i = Z.of_nat n) by lia. rewrite Ei in Vo.
    pose proof (val_bounds (words o)) as B. rewrite Lo in B. assert (to_Z c = 0) by nia. nia.
Qed.

End Loops.

(** * The theorem *)

(** A fact about every Rust slice that Aeneas's model leaves out (there a slice can have up to [usize::MAX] words):
    the whole slice fits in memory. *)
Definition fits_in_memory (w : slice u64) : Prop := 8 * Z.of_nat (length (words w)) <= usize_max.

(** S1. If [out] and [m] have the same length, at least 1, and [k] is below 64 times that length, then [round_shr]
    returns (it does not panic) the words of [val(m) / 2^k] rounded to nearest, a tie to even, exact when 2^k divides
    [val(m)]; see [rounds_to_nearest_even]. *)
Theorem round_shr_correct (out m : slice u64) (k : usize) :
  length (words out) = length (words m) ->
  (1 <= length (words m))%nat ->
  to_Z k < 64 * Z.of_nat (length (words m)) ->
  fits_in_memory m ->
  exists out' : slice u64, round_shr out m k = Ok out' /\
    length (words out') = length (words m) /\
    rounds_to_nearest_even (val (words out')) (val (words m)) (to_Z k).
Proof.
  intros Lout Ln Hk Hfits. unfold fits_in_memory in Hfits. set (M := val (words m)). pose proof (usize_range k) as K0.
  unfold round_shr. cbn zeta.
  step (@div_returns Usize) as ws Ews; [reflexivity | change (to_Z 64%usize) with 64; lia |].
  step (@rem_returns Usize) as r Er; [reflexivity | change (to_Z 64%usize) with 64; lia |].
  change (to_Z 64%usize) with 64 in Ews, Er. pose proof (Z.mod_pos_bound (to_Z k) 64 ltac:(lia)).
  step (cast_same_returns Usize U32 r fixed_u32) as bits Eb; [cbn; lia|]. rewrite Er in Eb.
  step (loop0_returns m k Hk Hfits out (slice_len m) ws bits Lout (len_value m) Ews Eb) as out1 [L1 V1]. fold M in V1.
  destruct (gtb_spec k 0%usize) as [P|P]; change (to_Z 0%usize) with 0 in P.
  2:{ apply returns_ok. split; [exact L1|]. assert (Ek : to_Z k = 0) by lia.
      rewrite V1, Ek. unfold rounds_to_nearest_even. change (2 ^ 0) with 1. rewrite Z.div_1_r. repeat split; intros; lia. }
  step (@sub_returns Usize) as h Eh; [cbn [scalar_min scalar_max]; unfold usize_min; change (to_Z 1%usize) with 1; lia|].
  change (to_Z 1%usize) with 1 in Eh.
  step (@div_returns Usize) as q Eq; [reflexivity | change (to_Z 64%usize) with 64; lia |].
  assert (Hq : 0 <= to_Z h / 64 < Z.of_nat (length (words m)))
    by (split; [apply Z.div_pos; lia | apply Z.div_lt_upper_bound; lia]).
  step index_returns as w Ew; [fold (words m); change (to_Z 64%usize) with 64 in Eq; lia|]. fold (words m) in Ew.
  step (@rem_returns Usize) as b Ebit; [reflexivity | change (to_Z 64%usize) with 64; lia |].
  change (to_Z 64%usize) with 64 in Eq, Ebit. pose proof (Z.mod_pos_bound (to_Z h) 64 ltac:(lia)) as Bb. rewrite <- Ebit in Bb.
  pose proof (Z.div_mod (to_Z h) 64 ltac:(lia)) as Dh. rewrite <- Ebit in Dh.
  apply digit_nth in Ew as Dw. rewrite digit_value, Eq, Z2Nat.id in Dw by lia. fold M in Dw. set (Y := M / 2 ^ (64 * (to_Z h / 64))) in *.
  step (shr_returns (ty := U64) w b fixed_u64) as sh Esh; [cbn; lia|].
  unfold slice_index_usize at 1. unfold words in Ew. rewrite Ew. cbn [bind].
  step (shl_returns (ty := U64) 1%u64 b fixed_u64) as one Eone; [cbn; lia|].
  change (to_Z 1%u64) with 1 in Eone. rewrite Z.mul_1_l, Z.mod_small in Eone
    by (cbn [scalar_bits]; split; [apply Z.pow_nonneg | apply Z.pow_lt_mono_r]; lia).
  assert (1 <= 2 ^ to_Z b < 2 ^ 64) by (split; [apply (Z.pow_le_mono_r 2 0) | apply Z.pow_lt_mono_r]; lia).
  step (@sub_returns U64) as mask Emask; [cbn [scalar_min scalar_max]; unfold u64_min, u64_max; change (to_Z 1%u64) with 1; lia|].
  change (to_Z 1%u64) with 1 in Emask.
  (* the half bit and the bits below it, as parts of M *)
  assert (Ehalf : to_Z (u64_and sh 1%u64) = (M / 2 ^ to_Z h) mod 2).
  { unfold u64_and. rewrite (and_value (ty := U64) _ _ fixed_u64), Esh, <- Dw. change (to_Z 1%u64) with (Z.ones 1).
    rewrite Z.land_ones by lia. change (2 ^ 1) with 2. rewrite bit_of_word by lia. unfold Y.
    rewrite div_pow2_twice by lia. do 2 f_equal. f_equal. lia. }
  assert (Elow : to_Z (u64_and w mask) = Y mod 2 ^ to_Z b).
  { unfold u64_and. rewrite (and_value (ty := U64) _ _ fixed_u64), Emask, Eone, <- Dw.
    replace (2 ^ to_Z b - 1) with (Z.ones (to_Z b)) by (rewrite Z.ones_equiv; lia).
    rewrite Z.land_ones by lia. apply low_of_word. lia. }
  step (loop1_returns m Hfits h (u64_and w mask)) as low1 Elow1; [lia|]. rewrite Elow in Elow1. fold M in Elow1.
  assert (Erest : to_Z low1 = 0 <-> M mod 2 ^ to_Z h = 0).
  { rewrite Elow1.
    replace (M mod 2 ^ to_Z h) with (M mod 2 ^ (64 * (to_Z h / 64)) + 2 ^ (64 * (to_Z h / 64)) * (Y mod 2 ^ to_Z b))
      by (rewrite Dh at 3; symmetry; apply mod_pow2_split; lia).
    assert (0 < 2 ^ (64 * (to_Z h / 64))) by (apply Z.pow_pos_nonneg; lia).
    pose proof (Z.mod_pos_bound M (2 ^ (64 * (to_Z h / 64))) ltac:(lia)).
    pose proof (Z.mod_pos_bound Y (2 ^ to_Z b) ltac:(lia)).
    set (low_words := M mod _) in *. set (low_bits := Y mod 2 ^ to_Z b) in *. clearbody low_words low_bits.
    split; [intros [-> ->]; lia | intros S0; assert (low_bits = 0) by nia; subst; lia]. }
  assert (Ek : to_Z k = to_Z h + 1) by lia.
  set (rule := ((M / 2 ^ to_Z h) mod 2 =? 1) && (negb (M mod 2 ^ to_Z h =? 0) || ((M / 2 ^ (to_Z h + 1)) mod 2 =? 1))).
  apply returns_bind with (P := fun up => up = rule).
  { unfold rule. rewrite <- Ehalf. destruct (eqb_spec (u64_and sh 1%u64) 1%u64) as [A|A]; change (to_Z 1%u64) with 1 in A.
    2:{ apply returns_ok. now rewrite (proj2 (Z.eqb_neq _ 1) A). }
    rewrite (proj2 (Z.eqb_eq _ 1) A). cbn [andb].
    destruct (neqb_spec low1 0%u64) as [B|B]; change (to_Z 0%u64) with 0 in B.
    { apply returns_ok. rewrite Erest in B. now rewrite (proj2 (Z.eqb_neq _ 0) B). }
    assert (B' : M mod 2 ^ to_Z h = 0) by (apply Erest; lia). rewrite (proj2 (Z.eqb_eq _ 0) B'). cbn [negb orb].
    step index_returns as w0 Ew0; [change (to_Z 0%usize) with 0; fold (words out1); lia|].
    change (to_Z 0%usize) with 0 in Ew0. fold (words out1) in Ew0.
    apply returns_ok. unfold scalar_eqb, u64_and. rewrite (and_value (ty := U64) _ _ fixed_u64). change (to_Z 1%u64) with (Z.ones 1).
    rewrite Z.land_ones by lia. apply digit_nth in Ew0. rewrite digit_value, V1 in Ew0.
    change (2 ^ (64 * Z.of_nat (Z.to_nat 0))) with 1 in Ew0. rewrite Z.div_1_r in Ew0.
    rewrite <- Ew0, <- Ek. change (Z.ones 1) with 1. f_equal.
    apply (low_of_word _ 1). lia. }
  intros up ->.
  apply returns_bind with (P := fun c => to_Z c = if rule then 1 else 0).
  { destruct rule; apply returns_ok; reflexivity. }
  intros c Ec. assert (Bc : 0 <= to_Z c <= 1) by (rewrite Ec; destruct rule; lia).
  eapply returns_weaken; [apply (loop2_returns m k Hk Hfits out1 (slice_len m) c L1 (len_value m) Bc)|].
  - (* no carry out of the top word: the kept part is at most half of the range *)
    rewrite V1. pose proof (val_bounds (words m)) as B. fold M in B.
    set (R := 2 ^ (64 * Z.of_nat (length (words m)))) in *.
    assert (4 <= R) by (apply (Z.pow_le_mono_r 2 2); lia).
    assert (2 <= 2 ^ to_Z k) by (apply (Z.pow_le_mono_r 2 1); lia).
    assert (M / 2 ^ to_Z k <= M / 2) by (apply Z.div_le_compat_l; lia).
    pose proof (Z.div_mod M 2 ltac:(lia)). pose proof (Z.mod_pos_bound M 2 ltac:(lia)). lia.
  - cbn beta. intros out' [L' V']. split; [exact L'|]. rewrite V', V1, Ek. apply rounding_rule; [lia|]. exact Ec.
Qed.
