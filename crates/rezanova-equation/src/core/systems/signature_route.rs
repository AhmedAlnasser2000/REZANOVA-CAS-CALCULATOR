//! W2e step 3 (spec §8.6; decisions 72, 73, 84, 85): the zero-dimensional route with no basis over ℚ.
//!
//! 1. A signature basis of the inputs modulo the first permissible prime (`signature.rs`) gives a normal set and the
//!    multiplication matrices. The route goes on only when that basis is zero-dimensional and not {1}. This is
//!    routing only: no answer rests on it.
//! 2. The representation is rebuilt from primes (`modular_rur.rs`). Each prime's matrices come from its own signature
//!    basis, and a prime is set aside when its leading monomials differ from the first prime's. The representation
//!    is proven by substitution (`rur_check.rs`), its eliminants included (`eliminant_substitutes`).
//! 3. The count dim ℚ[x]/I ≤ deg f comes from the homogenized bound (item 2a), or else from the cover certificate
//!    over ℚ (item 2b, `cover.rs`), whose recipe the claim carries for the verifier (decision 85).
//!
//! Then the deg f points are all the solutions, each simple. Anything that fails returns `None`, and the route over ℚ
//! decides as before.

use crate::core::algebra::modular::word_prime;
use crate::core::execution::{Ctx, Res, measured};
use crate::core::representation::evaluate::EvaluationDomain;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::transform::{CountCertificate, RurClaim};
use crate::core::systems::cover::{homogenized_bound, rebuild};
use crate::core::systems::groebner::Poly;
use crate::core::systems::modular_rur::{ColumnSource, Columns, rur_from_source};
use crate::core::systems::monomial::{Mono, Packing};
use crate::core::systems::rur_check::{eliminant_substitutes, prove_rur};
use crate::core::systems::signature::{
    ModPoly, ModRun, input_mod, multiplication_columns, normal_set, reduced_basis, signature_basis,
};
use crate::core::systems::zero_dim::{ZeroDimResult, points_of_claim};

/// Consecutive primes whose leading monomials differ from the first prime's before the route gives up.
const DISAGREEMENTS: usize = 8;

/// Whether every exponent of the inputs fits the packing.
fn fits(k: &Packing, inputs: &[Poly]) -> bool {
    inputs.iter().flatten().all(|t| k.pack(&t.e).is_some())
}

/// The inputs modulo p, or `None` when p is not permissible for one of them.
fn inputs_mod(ctx: &mut Ctx, k: &Packing, inputs: &[Poly], p: u64) -> Res<Option<Vec<ModPoly>>> {
    let mut out = Vec::with_capacity(inputs.len());
    for f in inputs {
        let Some(m) = input_mod(ctx, k, f, p)? else {
            return Ok(None);
        };
        out.push(m);
    }
    Ok(Some(out))
}

/// The sorted leading monomials of a reduced basis.
fn leading(reduced: &[ModPoly]) -> Vec<Mono> {
    let mut l: Vec<Mono> = reduced.iter().map(|g| g[0].0).collect();
    l.sort();
    l
}

/// The signature run and reduced basis modulo the first prime from `index` for which every input is permissible,
/// with the index after it; `None` when the primes run out or an exponent overflows.
fn first_run(
    ctx: &mut Ctx,
    k: &Packing,
    inputs: &[Poly],
    mut index: usize,
) -> Res<Option<(usize, u64, ModRun, Vec<ModPoly>)>> {
    loop {
        let Some(p) = word_prime(ctx, index)? else {
            return Ok(None);
        };
        index += 1;
        let Some(m) = inputs_mod(ctx, k, inputs, p)? else {
            continue;
        };
        let Some(run) = signature_basis(ctx, *k, &m, p)? else {
            return Ok(None);
        };
        let Some(reduced) = reduced_basis(ctx, k, &run)? else {
            return Ok(None);
        };
        return Ok(Some((index, p, run, reduced)));
    }
}

/// The matrices modulo successive primes, each from its own signature basis.
struct SignatureColumns<'a> {
    k: Packing,
    inputs: &'a [Poly],
    lms: Vec<Mono>,
    basis: Vec<Mono>,
    index: usize,
    first: Option<(u64, Vec<Columns>)>,
}

impl ColumnSource for SignatureColumns<'_> {
    fn next(&mut self, ctx: &mut Ctx) -> Res<Option<(u64, Vec<Columns>)>> {
        if let Some(x) = self.first.take() {
            return Ok(Some(x));
        }
        // W2e step 3 section (feature `profile` only).
        measured!("sig_primes", ctx, {
            (|| -> Res<Option<(u64, Vec<Columns>)>> {
                for _ in 0..DISAGREEMENTS {
                    let Some((index, p, _, reduced)) = first_run(ctx, &self.k, self.inputs, self.index)? else {
                        return Ok(None);
                    };
                    self.index = index;
                    if leading(&reduced) != self.lms {
                        continue;
                    }
                    if let Some(cols) = multiplication_columns(ctx, &self.k, p, &reduced, &self.basis)? {
                        return Ok(Some((p, cols)));
                    }
                }
                Ok(None)
            })()
        })
    }
}

/// The solutions of a zero-dimensional system by the route with no basis over ℚ, or `None` for the route over ℚ.
/// `plain` are the equations in the n targets; `inputs` the system whose solutions are wanted (the equations with
/// the exclusions' extra unknowns when width > n). Coordinates past the first n are auxiliary.
pub fn signature_points(
    store: &mut ExpressionStore,
    plain: &[Poly],
    inputs: &[Poly],
    n: usize,
    width: usize,
    domain: EvaluationDomain,
) -> Res<Option<ZeroDimResult>> {
    let (Some(kn), Some(k)) = (Packing::new(n), Packing::new(width)) else {
        return Ok(None);
    };
    if inputs.is_empty() || !fits(&kn, plain) || !fits(&k, inputs) {
        return Ok(None);
    }
    let ctx = &mut store.ctx;
    // W2e step 3 sections (feature `profile` only).
    let first = measured!("sig_basis", ctx, {
        (|| -> Res<Option<_>> {
            if width != n {
                // As the route over ℚ asks, the equations alone must be zero-dimensional.
                let Some((_, _, _, reduced)) = first_run(ctx, &kn, plain, 0)? else {
                    return Ok(None);
                };
                if !normal_set(ctx, &kn, &leading(&reduced))?.is_some_and(|b| !b.is_empty()) {
                    return Ok(None);
                }
            }
            first_run(ctx, &k, inputs, 0)
        })()
    })?;
    let Some((index, p, run, reduced)) = first else {
        return Ok(None);
    };
    let lms = leading(&reduced);
    let Some(basis) = normal_set(ctx, &k, &lms)? else {
        return Ok(None);
    };
    if basis.is_empty() {
        return Ok(None);
    }
    let Some(cols) = measured!("sig_columns", ctx, multiplication_columns(ctx, &k, p, &reduced, &basis))? else {
        return Ok(None);
    };
    let d = basis.len();
    let exps: Vec<Vec<u64>> = basis.iter().map(|&b| k.unpack(b)).collect();
    let one = basis.iter().position(|&b| b == Mono::ONE).unwrap_or(0);
    let mut source = SignatureColumns {
        k,
        inputs,
        lms,
        basis,
        index,
        first: Some((p, cols)),
    };
    let mut prove = |ctx: &mut Ctx, claim: &RurClaim| -> Res<bool> {
        if prove_rur(ctx, claim, d, inputs)?.is_some() {
            return Ok(false);
        }
        for (v, chi) in claim.eliminants.iter().enumerate() {
            if !eliminant_substitutes(ctx, claim, v, chi)? {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let Some(mut claim) = rur_from_source(ctx, &exps, one, width, &mut source, n, &mut prove)? else {
        return Ok(None);
    };
    let bound = measured!("sig_homogenized", ctx, homogenized_bound(ctx, inputs, width))?;
    let count = if bound == Some(d) {
        CountCertificate::Homogenized
    } else {
        match measured!("sig_rebuild", ctx, rebuild(ctx, k, inputs, &run.steps))? {
            Ok(c) if c.count == Some(d) => CountCertificate::Recipe(run.steps),
            _ => return Ok(None),
        }
    };
    claim.count = Some(count);
    Ok(Some(points_of_claim(store, claim, domain, n)?))
}
