# rezanova-bigint

Arbitrary-precision signed integers in safe Rust. The crate has no dependencies, works without the standard
library, and gives the same result for the same input on every platform, WebAssembly included.

It is the integer arithmetic of [REZANOVA CAS](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR), a
computer algebra system, published on its own.

## What it does

- **Arithmetic:** `+`, `-`, `*`, `/` and `%` on `BigInt`, with truncating, floor and Euclidean division, exact
  division, powers and shifts. Values that fit an `i64` are stored inline, without allocating.
- **Number theory:** GCD, extended GCD, modular inverse and an extended GCD that stops at a bound (for rational
  reconstruction).
- **Roots:** integer square and `k`-th roots, and perfect-power detection.
- **Modular exponentiation:** by Montgomery multiplication, with a reusable `MontgomeryCtx` for a fixed modulus.
- **Text:** decimal parsing and printing, by divide and conquer for long numbers.
- **Floating point:** conversion to `f64`, rounded to nearest or in a chosen direction, using integer operations
  only; integral `f64` values convert back exactly.
- **Small numbers without allocation:** `fixed::Fixed` holds 1 to 17 64-bit words in place and adds up shifted
  products exactly, for floating-point and ball arithmetic. It is new, and its interface may still change.
- **Cost model:** the `cost` module estimates each operation's work from its operands' sizes alone, so a program
  can keep to a fixed work budget and stop at the same point on every machine. A `Meter` takes each charge before the
  step it pays for.

Multiplication moves from schoolbook to Karatsuba, Toom-Cook and number-theoretic transforms as numbers grow, and
division, GCD and decimal conversion switch to their fast methods in the same way.

## Example

```rust
use rezanova_bigint::BigInt;

let a: BigInt = "123456789012345678901234567890".parse().unwrap();
let b: BigInt = "987654321098765432109876543210".parse().unwrap();

let product = &a * &b;
assert_eq!(
    product.to_string(),
    "121932631137021795226185032733622923332237463801111263526900"
);

let g = a.gcd(&b);
assert_eq!(g.to_string(), "9000000000900000000090");
println!("gcd = {g}");

// 2^127 − 1 is prime, so 3^(2^127 − 2) ≡ 1 (mod 2^127 − 1).
let m = BigInt::from(1u32).shl(127) - BigInt::from(1u32);
let e = &m - BigInt::from(1u32);
assert_eq!(BigInt::from(3u32).mod_pow(&e, &m), Some(BigInt::from(1u32)));
```

## Guarantees

- **No dependencies** and **no `unsafe` code** (`#![forbid(unsafe_code)]`).
- **`no_std`:** it needs only `core` and `alloc`, so it runs wherever an allocator is available.
- **The same results everywhere:** no platform floating point decides any result. Native builds use 64-bit digits
  and WebAssembly uses 32-bit digits; that changes only speed. The `limb32` feature forces 32-bit digits on a
  64-bit machine, to test that size natively.

## Minimum supported Rust version

Rust 1.88.

## License

Licensed under the [Apache License, Version 2.0](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/main/crates/rezanova-bigint/LICENSE). Redistributions must carry the [`NOTICE`](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/blob/main/crates/rezanova-bigint/NOTICE) file.

Copyright 2026 Ahmed Faisal Alnasser.
