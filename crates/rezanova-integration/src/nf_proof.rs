//! L4 (PORT4 G2b): the proof records of the number-field routines, as plain data over any coefficient type, so that
//! a tower's levels (`algebraic`) can hold Trager's irreducibility evidence while the routines that produce and check
//! it (`nf_resultant`, `nf_norm`, `alg_factor`) sit above.

use alloc::boxed::Box;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::poly::{Bezout, Poly};

/// One step s_{i−1} = q_i·s_i + c_i·s_{i+1}; the last step of a common factor has no remainder.
#[derive(Clone, Debug, PartialEq)]
pub struct Step<E> {
    /// q_i.
    pub quotient: Poly<E>,
    /// c_i and s_{i+1} (monic), or `None` when the remainder vanishes.
    pub remainder: Option<(E, Poly<E>)>,
}

/// How a resultant is proven.
#[derive(Clone, Debug, PartialEq)]
pub enum ResultantProof<E> {
    /// An input of degree zero or less (TypeScript's boundary case).
    Boundary,
    /// The monic remainder sequence.
    Sequence(Vec<Step<E>>),
}

/// A resultant with its proof.
#[derive(Clone, Debug, PartialEq)]
pub struct Resultant<E> {
    /// The first input.
    pub input_a: Poly<E>,
    /// The second input.
    pub input_b: Poly<E>,
    /// res(a, b).
    pub resultant: E,
    /// The proof.
    pub proof: ResultantProof<E>,
}

/// One point's scalar resultant.
#[derive(Clone, Debug, PartialEq)]
pub struct PointProof<E> {
    /// The point.
    pub point: BigInt,
    /// res_t(a(point), b(point)) with its proof.
    pub proof: Resultant<E>,
}

/// How a polynomial resultant is proven.
#[derive(Clone, Debug, PartialEq)]
pub enum PolynomialResultantProof<E> {
    /// An input of degree zero or less in t.
    Boundary,
    /// D + 1 proven points.
    Points {
        /// D, the degree bound.
        bound: usize,
        /// The points, in order.
        points: Vec<PointProof<E>>,
    },
}

/// res_t(a, b) ∈ K₀[y] with its proof.
#[derive(Clone, Debug, PartialEq)]
pub struct PolynomialResultant<E> {
    /// a ∈ K₀[y][t].
    pub input_a: Poly<Poly<E>>,
    /// b ∈ K₀[y][t].
    pub input_b: Poly<Poly<E>>,
    /// The resultant.
    pub resultant: Poly<E>,
    /// The proof.
    pub proof: PolynomialResultantProof<E>,
}

/// The norm of f ∈ K[y] down to K₀[y], with its resultant.
#[derive(Clone, Debug, PartialEq)]
pub struct Norm<C> {
    /// f.
    pub input: Poly<C>,
    /// The norm, over the field below.
    pub value: Poly<C>,
    /// res_t(m, f̂) with its proof.
    pub resultant: PolynomialResultant<C>,
}

/// How a factorization over a tower's field was found (TypeScript's `route`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactorRoute {
    /// A polynomial of degree at most one.
    Linear,
    /// The base field's own factorization (Q or Q(x)).
    Base,
    /// Trager's norms.
    Algebraic,
}

/// The factorization of a nonzero polynomial over a tower's field: `input = unit · Π factor^multiplicity`, in
/// TypeScript's order, with Rust's own evidence.
#[derive(Clone, Debug, PartialEq)]
pub struct AlgebraicFactorization<C, V> {
    /// The route.
    pub route: FactorRoute,
    /// The input's leading coefficient.
    pub unit: C,
    /// The monic irreducible factors with their multiplicities.
    pub factors: Vec<(Poly<C>, u64)>,
    /// The base field's evidence (route `Base`).
    pub base: Option<V>,
    /// Trager's components (route `Algebraic`), one per square-free component.
    pub components: Vec<TragerComponent<C, V>>,
}

/// One square-free component c of multiplicity m: the first shift s ≥ 0 with N(c(x − sα)) square-free, the norm,
/// its Bézout identity with its derivative (GCD one), its factorization one height below, and for each factor F_j
/// the Bézout identity of c(x − sα) and F_j, whose monic GCD shifted back is a factor over K.
#[derive(Clone, Debug, PartialEq)]
pub struct TragerComponent<C, V> {
    /// c.
    pub polynomial: Poly<C>,
    /// m.
    pub multiplicity: u64,
    /// s.
    pub shift: u64,
    /// The norm of c(x − sα).
    pub norm: Norm<C>,
    /// N's Bézout identity with N′.
    pub separable: Bezout<C>,
    /// N's factorization one height below.
    pub parent: Box<AlgebraicFactorization<C, V>>,
    /// For each F_j, the monic GCD of c(x − sα) and the lifted F_j with its witness.
    pub gcds: Vec<(Poly<C>, GcdWitness<C>)>,
}

/// Why g is the monic GCD of a and b.
#[derive(Clone, Debug, PartialEq)]
pub enum GcdWitness<C> {
    /// s·a + t·b = g, with g dividing both (fields without prime images, such as extensions of Q(x)).
    Bezout(Bezout<C>),
    /// g·q_a = a, g·q_b = b and one prime's degree evidence (number fields, `nf_gcd`'s certificate).
    Modular {
        /// a / g.
        quotient_a: Poly<C>,
        /// b / g.
        quotient_b: Poly<C>,
        /// The prime.
        prime: u64,
        /// The primitive-element trial.
        trial: u64,
        /// ḡ, s̄, t̄ in R's power basis.
        images: [Vec<Vec<u64>>; 3],
    },
}
