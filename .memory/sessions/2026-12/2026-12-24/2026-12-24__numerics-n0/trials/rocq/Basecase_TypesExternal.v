(** The standard-library types behind [mul_basecase_into] that Aeneas leaves to us. *)
Require Import Primitives.
Import Primitives.
Require Import List.
Import ListNotations.
Module Basecase_TypesExternal.

(** [core::fmt::Formatter] and [core::fmt::Arguments]: used only to print a failed assertion. *)
Definition core_fmt_Formatter_t : Type := unit.
Definition core_fmt_Arguments_t : Type := unit.

(** [core::slice::iter::Iter]: the items still to come. *)
Definition core_slice_iter_Iter_t (T : Type) : Type := list T.

(** [core::iter::adapters::enumerate::Enumerate]: the inner iterator and the number of items already given. *)
Definition core_iter_adapters_enumerate_Enumerate_t (I : Type) : Type := (I * usize)%type.

End Basecase_TypesExternal.
