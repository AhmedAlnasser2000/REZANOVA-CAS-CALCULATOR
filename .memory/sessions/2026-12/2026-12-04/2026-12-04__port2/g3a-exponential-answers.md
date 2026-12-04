# PORT2 G3a: verification and proof kind 2 for exponential answers (results)

Built on 2026-12-04 in `crates/rezanova-integration`. By the owner's decision, G3a is committed once complete and verified, without a separate report; G3b (non-elementarity proofs) follows directly and ends with the usual report with gains for both halves.

## What G3a contains

- **`exp_primitive` (L4):** the answer's parts shared by the decision and the verifier. G2b's conditions and answer types moved here from `exp_decision`, unchanged.
  - **`certify_log_term`:** a log term's derivative certificate: S⁻¹ mod q, h = w·D(S)·S⁻¹ mod q, and the trace of h in Q(x)(t)[z]/(q).
  - **`log_derivative`** is that certificate's trace.
- **`exp_verify` (L7):** `certify_exponential` computes the certificate of an elementary candidate, then checks it.
- **`exp_verify/check.rs`:** `check_exponential` checks by identities alone:
  - **The binding:** the proof's g, admission arguments and integrand equal those normalized from the supplied input.
  - **Per term:**
    - the modulus is monic and square-free over Q, and the weight is the residue;
    - the argument is reduced and canonical;
    - the norm is recomputed as res_z(q, S);
    - S·S⁻¹ ≡ 1, h·S ≡ w·D(S), and the trace is checked by Newton sums.
  - **The sum:** D(field part) + Σ traces is the certificate's derivative and the integrand.
  - **The conditions** are recomputed from the integrand and the answer, then compared.
- **The canonical forms**, since an antiderivative is fixed only up to a constant and a log argument only up to a constant factor:
  - the field part's t⁰ polynomial coefficient has an x-polynomial part with no constant term (PORT1's rule for the embedded rational part);
  - a log argument's coefficients are polynomials in t;
  - with positive degree in t, the argument's leading coefficient in t is 1 (Lazard–Rioboo–Trager's monic arguments);
  - with degree 0 in t, the argument is a polynomial in x over Q[z], monic in x (the embedded rational terms).
- **Proof kind 2 (`proof/exp.rs`):**
  - the binding (g, the admission's arguments, the integrand);
  - the answer (field part, terms, conditions with their category, path and value);
  - the certificate.
- **New wire forms:** elements of Q(x)(t), polynomials over them, and text.
- **Replay** normalizes the supplied input, decodes within bounds, and checks. No producer runs.

## Results

- **Round trips:** all 51 corpus answers certify, export, replay and re-encode to the same bytes.
- **Tampering is rejected:**
  - every tampered value: an added constant, the field part, modulus, weight, argument (added or scaled), norm, a dropped or changed condition, the binding's argument or integrand, a dropped term, inverse, log-derivative, trace and derivative;
  - every flipped byte, every truncation and a trailing byte.
- **Consistent but non-canonical answers** (an added constant; a log argument scaled by 2, with norms, conditions and the certificate recomputed) are rejected by the canonical-form rules themselves.
- **Binding and bounds:** a proof does not replay for another integrand, and decoding stays within its byte, value and depth bounds.
- **No producers on replay:** a source test keeps the replay files free of producer names.
- **Stop sweeps:** certify, check, encode, decode and replay.
- **Gains** (verification speed, proof size, export time) are measured and reported with G3b.
