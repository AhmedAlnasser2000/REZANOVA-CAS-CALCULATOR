(** The standard-library functions behind [mul_basecase_into] that Aeneas leaves to us. *)
Require Import Primitives.
Import Primitives.
Require Import Coq.ZArith.ZArith.
Require Import List.
Import ListNotations.
Require Import Basecase_Types.
Include Basecase_Types.
Local Open Scope Primitives_scope.
Module Basecase_FunsExternal.

(** * [for i in a..b] over [usize] *)

(** [<usize as PartialOrd>::partial_cmp] *)
Definition Usize_Insts_CoreCmpPartialOrdUsize_partial_cmp (x y : usize) : result (option core_cmp_Ordering_t) :=
  Ok (Some (match to_Z x ?= to_Z y with
            | Lt => Core_cmp_Ordering_Less
            | Eq => Core_cmp_Ordering_Equal
            | Gt => Core_cmp_Ordering_Greater
            end)).

(** [<usize as PartialEq>::eq] *)
Definition Usize_Insts_CoreCmpPartialEqUsize_eq (x y : usize) : result bool := Ok (x s= y).

Definition core_cmp_PartialOrdUsize : core_cmp_PartialOrd_t usize usize := {|
  core_cmp_PartialOrd_tcore_cmp_PartialOrd_t_PartialEqInst :=
    {| core_cmp_PartialEq_t_eq := Usize_Insts_CoreCmpPartialEqUsize_eq |};
  core_cmp_PartialOrd_t_partial_cmp := Usize_Insts_CoreCmpPartialOrdUsize_partial_cmp;
|}.

(** [<usize as Step>::forward_checked]: [x + n], or [None] past the largest [usize]; and its mirror image. *)
Definition Usize_Insts_CoreIterRangeStep_forward_checked (x n : usize) : result (option usize) :=
  match usize_add x n with Ok y => Ok (Some y) | Fail_ _ => Ok None end.
Definition Usize_Insts_CoreIterRangeStep_backward_checked (x n : usize) : result (option usize) :=
  match usize_sub x n with Ok y => Ok (Some y) | Fail_ _ => Ok None end.

(** The other methods of [Step]: no code here calls them, so they always fail. *)
Definition Usize_Insts_CoreIterRangeStep_forward_overflowing (_ _ : usize) : result (usize * bool) := Fail_ Failure.
Definition Usize_Insts_CoreIterRangeStep_backward_overflowing (_ _ : usize) : result (usize * bool) := Fail_ Failure.
Definition Usize_Insts_CoreIterRangeStep_steps_between (_ _ : usize) : result (usize * option usize) := Fail_ Failure.

(** [<Range<A> as Iterator>::next]: while [start < end], gives [start] and moves it one step on. *)
Definition core_ops_range_Range_Insts_CoreIterTraitsIteratorIterator_next {A : Type}
  (stepInst : core_iter_range_Step_t A) (r : core_ops_range_Range A) :
  result (option A * core_ops_range_Range A) :=
  o <- core_cmp_PartialOrd_t_partial_cmp
         (core_iter_range_Step_tcore_iter_range_Step_t_cmpPartialOrdInst stepInst)
         (core_ops_range_Range_start r) (core_ops_range_Range_end_ r);
  match o with
  | Some Core_cmp_Ordering_Less =>
    n <- core_iter_range_Step_t_forward_checked stepInst (core_ops_range_Range_start r) 1%usize;
    match n with
    | Some n => Ok (Some (core_ops_range_Range_start r),
                    {| core_ops_range_Range_start := n; core_ops_range_Range_end_ := core_ops_range_Range_end_ r |})
    | None => Fail_ Failure
    end
  | _ => Ok (None, r)
  end.

(** * [slice.iter().enumerate()] *)

(** [<[T]>::iter] *)
Definition core_slice_Slice_iter {T : Type} (s : slice T) : result (core_slice_iter_Iter_t T) := Ok (slice_to_list s).

(** [<slice::Iter as Iterator>::next] *)
Definition core_slice_iter_Iter_Insts_CoreIterTraitsIteratorIteratorSharedAT_next {T : Type}
  (it : core_slice_iter_Iter_t T) : result (option T * core_slice_iter_Iter_t T) :=
  match it with
  | [] => Ok (None, [])
  | x :: rest => Ok (Some x, rest)
  end.

(** [Iterator::enumerate]: the same iterator, counting from 0. *)
Definition core_iter_traits_iterator_Iterator_enumerate_default {Self Clause0_Item : Type}
  (_ : core_iter_traits_iterator_Iterator_t Self Clause0_Item) (it : Self) :
  result (core_iter_adapters_enumerate_Enumerate_t Self) := Ok (it, 0%usize).

(** [<Enumerate<I> as Iterator>::next]: the next item with its number. The count is an ordinary addition, so it
    panics past the largest [usize]. *)
Definition core_iter_adapters_enumerate_Enumerate_Insts_CoreIterTraitsIteratorIteratorPairUsizeClause0_Item_next
  {I Clause0_Item : Type} (inst : core_iter_traits_iterator_Iterator_t I Clause0_Item)
  (e : core_iter_adapters_enumerate_Enumerate_t I) :
  result (option (usize * Clause0_Item) * core_iter_adapters_enumerate_Enumerate_t I) :=
  let (it, count) := e in
  p <- core_iter_traits_iterator_Iterator_t_next inst it;
  let (o, it1) := p in
  match o with
  | None => Ok (None, (it1, count))
  | Some x => count1 <- usize_add count 1%usize; Ok (Some (count, x), (it1, count1))
  end.

(** See translate.sh: the iterator instance without its method [enumerate], which no code here calls. *)
Definition slice_iter_without_enumerate (T : Type) :
  core_iter_traits_iterator_Iterator_t (core_slice_iter_Iter_t T) T := {|
  core_iter_traits_iterator_Iterator_t_next := core_slice_iter_Iter_Insts_CoreIterTraitsIteratorIteratorSharedAT_next;
  core_iter_traits_iterator_Iterator_t_enumerate := fun _ => Fail_ Failure;
|}.

(** * The rest *)

(** [<[T]>::fill]: every item becomes a clone of [v]. *)
Definition core_slice_Slice_fill {T : Type} (cloneInst : core_clone_Clone T) (s : slice T) (v : T) : result (slice T) :=
  v1 <- core_clone_Clone_clone _ cloneInst v;
  Ok (slice_of_list (repeat v1 (length (slice_to_list s))) s).

(** Printing a [usize] and the panic of a failed [assert_eq!]: the assertion itself is translated as [massert]. *)
Definition Usize_Insts_CoreFmtDebug_fmt (_ : usize) (_ : core_fmt_Formatter_t) :
  result (core_result_Result_t unit core_fmt_Error_t * core_fmt_Formatter_t *
    (core_fmt_Formatter_t -> core_fmt_Formatter_t)) := Fail_ Failure.
Definition core_panicking_assert_failed {T U : Type} (_ : core_fmt_Debug_t T) (_ : core_fmt_Debug_t U)
  (_ : core_panicking_AssertKind_t) (_ : T) (_ : U) (_ : option core_fmt_Arguments_t) : result Never := Fail_ Failure.

End Basecase_FunsExternal.
