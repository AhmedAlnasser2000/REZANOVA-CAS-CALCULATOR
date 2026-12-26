# rezanova-bigint

Arbitrary-precision signed integers in safe Rust. The crate has no dependencies, works without the standard
library, and gives the same result for the same input on every platform, WebAssembly included.

It is the integer arithmetic of [REZANOVA CAS](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR), a
computer algebra system, published on its own.

## What it does

- **Arithmetic:** `+`, `-`, `*`, `/` and `%` on `BigInt`, with truncating, floor and Euclidean division, exact
  division, the truncated quotient with how the exact quotient compares with it (`checked_div_trunc_cmp`), powers and
  shifts. Values that fit an `i64` are stored inline, without allocating.
- **In place:** `+=`, `-=`, and `add_shl` and `sub_shl` for `x += y · 2^k`, use the memory a number already has, and
  so do `+` and `-` on operands given by value. `Sum`, and `Product` in a balanced tree.
- **Bits:** `&`, `|`, `^` and `!` as on endless two's complement, like JavaScript's BigInt; single bits, the lowest
  `k` bits, and the 64 highest bits.
- **Conversions:** from and to every integer type, and bytes in both orders, plain or in two's complement.
- **Random numbers** from the caller's own source of 64-bit words. The same words give the same number in every
  version of the crate, and the `Hash` of a number never changes either.
- **Number theory:** GCD, LCM, extended GCD, modular inverse and an extended GCD that stops at a bound (for rational
  reconstruction).
- **Roots:** integer square and `k`-th roots, and perfect-power detection.
- **Modular arithmetic:** a reusable `MontgomeryCtx` for a fixed odd modulus, with `mod_mul` and `mod_pow`. For long chains, a
  `Residue` stays in Montgomery form: products, squares, sums, halving and small products without new memory once
  their buffers exist, and powers and inverses. A residue used with another modulus is refused by a 128-bit mark of the
  modulus, a guard against mistakes.
- **Text:** parsing and printing in every base from 2 to 36, by divide and conquer for long numbers, and
  `{:x}`, `{:X}`, `{:o}` and `{:b}`.
- **Floating point:** conversion to `f64`, rounded to nearest or in a chosen direction, using integer operations
  only; integral `f64` values convert back exactly.
- **Small numbers without allocation:** `fixed::Fixed` holds 1 to 25 64-bit words in place and adds up shifted
  products exactly, for floating-point and ball arithmetic. It is new, and its interface may still change.
- **Cost model:** the `cost` module estimates each operation's work from its operands' sizes alone, so a program
  can keep to a fixed work budget and stop at the same point on every machine. A `Meter` takes each charge before the
  step it pays for.

Multiplication moves from schoolbook to Karatsuba, Toom-Cook and number-theoretic transforms as numbers grow, and
division, GCD and the conversion from and to text switch to their fast methods in the same way.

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
