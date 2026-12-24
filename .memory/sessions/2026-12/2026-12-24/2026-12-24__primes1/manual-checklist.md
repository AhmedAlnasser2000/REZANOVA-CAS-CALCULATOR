# Manual verification checklist — PRIMES1 (rezanova-primes P0 + P1)

## What is achieved now

- A shared number-theory crate, `rezanova-primes`, with machine-word primality (strengthened BPSW), proofs (Pratt certificates and an independent checker), factoring to 128 bits, a sieve with next and previous prime, a work meter and golden checks on four builds.
- No app screen uses it yet: the workspaces switch to it when their own sessions choose (`AGENTS.md`, Sharing).

## Manual app steps

None in the app. To check by hand, from `crates/`:

1. `cargo test -p rezanova-primes -p rezanova-primes-check` and the same with `--features rezanova-bigint/limb32`.
2. `cargo build --release --target wasm32-unknown-unknown -p rezanova-primes-check --lib`, then from the repository root `node tools/primes-wasm-check.mjs crates/target/wasm32-unknown-unknown/release/rezanova_primes_check.wasm`.
3. Optionally, `cargo run --release -p rezanova-primes-check --bin primes-bench` (native timings; slow machines and busy VMs read higher).

## Expected results

1. Every test passes on both digit sizes.
2. `primes check passed: all 286 golden cases match.`
3. Medians near spec §6.1: `is_prime_u64` tens of nanoseconds; `factor_u64` on a 64-bit semiprime about 40 µs on a quiet machine; `prove_u64` under 30 µs.
