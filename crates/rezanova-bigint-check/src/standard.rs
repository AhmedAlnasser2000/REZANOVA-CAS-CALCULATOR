// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The standard functions of BIGINT9 part B, operations 43 to 54.

use std::hash::{Hash, Hasher};

use rezanova_bigint::BigInt;

use crate::{Arg, Status};

fn flag(b: bool) -> Arg {
    Arg::U64(u64::from(b))
}

/// SplitMix64, as in `tools/bigint-wasm-check.mjs`; counts the words it gave.
struct Words {
    state: u64,
    given: u64,
}

impl Words {
    fn next(&mut self) -> u64 {
        self.given += 1;
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// Writes down what a value tells a hasher.
#[derive(Default)]
struct Told(Vec<Arg>);

impl Hasher for Told {
    fn finish(&self) -> u64 {
        0
    }
    fn write(&mut self, _: &[u8]) {
        self.0.push(Arg::Text("bytes".into()));
    }
    fn write_u8(&mut self, v: u8) {
        self.0.push(Arg::U64(u64::from(v)));
    }
    fn write_u64(&mut self, v: u64) {
        self.0.push(Arg::U64(v));
    }
}

/// Bytes as the number they give when read without a sign, and how many they are.
fn bytes(le: &[u8]) -> [Arg; 2] {
    [Arg::Int(BigInt::from_le_bytes(false, le)), Arg::U64(le.len() as u64)]
}

/// Runs one of the operations.
pub fn run(op: u32, args: &[Arg]) -> Result<Vec<Arg>, Status> {
    use Arg::{Int, Text, U64};
    let base = |r: u64| {
        u32::try_from(r)
            .ok()
            .filter(|r| (2..=36).contains(r))
            .ok_or(Status::BadInput)
    };
    Ok(match (op, args) {
        (43, [Int(a), Int(b), U64(k)]) => {
            let changed = |f: &dyn Fn(&mut BigInt)| {
                let mut x = a.clone();
                f(&mut x);
                Int(x)
            };
            vec![
                Int(a.lcm(b)),
                flag(a.is_multiple_of(b)),
                Int(a.abs_diff(b)),
                Int(a & b),
                Int(a | b),
                Int(a ^ b),
                changed(&|x| x.add_shl(b, *k)),
                changed(&|x| x.sub_shl(b, *k)),
                changed(&|x| *x += b),
                changed(&|x| *x -= b),
                changed(&|x| *x *= b),
                Int(a.clone() + b.clone()),
                Int(a.clone() - b.clone()),
                Int(a - b.clone()),
            ]
        }
        (44, [Int(a), Int(b)]) => {
            if b.is_zero() {
                return Err(Status::NoResult);
            }
            let (mut q, mut r) = (a.clone(), a.clone());
            q /= b;
            r %= b;
            vec![Int(a.div_ceil(b)), Int(q), Int(r)]
        }
        (45, [Int(a), U64(k)]) => {
            let (mut on, mut off) = (a.clone(), a.clone());
            on.set_bit(*k, true);
            off.set_bit(*k, false);
            let (top, below) = a.top_bits();
            vec![
                Int(!a),
                flag(a.bit(*k)),
                Int(a.low_bits(*k)),
                Int(on),
                Int(off),
                Int(a << *k),
                Int(a >> *k),
                a.count_ones().map_or(Int(BigInt::from(-1)), U64),
                flag(a.is_power_of_two()),
                U64(top),
                flag(below),
            ]
        }
        (46, [Int(a), U64(r)]) => vec![Text(a.to_string_radix(base(*r)?))],
        (47, [Text(s), U64(r)]) => vec![Int(BigInt::from_str_radix(s, base(*r)?).map_err(|_| Status::NoResult)?)],
        (48, [Int(a)]) => vec![
            Text(format!("{a:x} {a:X} {a:o} {a:b} {a:#x}")),
            Text(format!("{a:+x} {a:#012X} {a:>9b}")),
        ],
        (49, [Int(a)]) => {
            let le = a.to_signed_le_bytes();
            let mut be = a.to_signed_be_bytes();
            let (back, back_be) = (BigInt::from_signed_le_bytes(&le), BigInt::from_signed_be_bytes(&be));
            be.reverse();
            let (neg, plain) = a.to_be_bytes();
            let mut out = bytes(&le).to_vec();
            out.extend(bytes(&be));
            out.extend([Int(back), Int(back_be), Int(BigInt::from_be_bytes(neg, &plain))]);
            out
        }
        // Which types the number fits, and that it comes back.
        (50, [Int(a)]) => {
            macro_rules! fits {
                ($($t:ty)*) => { vec![$( match <$t>::try_from(a) {
                    Ok(v) if BigInt::from(v) == *a => U64(1),
                    Ok(_) => U64(2),
                    Err(_) => U64(0),
                } ),*] };
            }
            fits!(u8 i8 u16 i16 u32 i32 u64 i64 u128 i128 usize isize)
        }
        (51, all) => {
            let numbers: Option<Vec<BigInt>> = all
                .iter()
                .map(|x| if let Int(v) = x { Some(v.clone()) } else { None })
                .collect();
            let numbers = numbers.ok_or(Status::BadInput)?;
            vec![Int(numbers.iter().sum()), Int(numbers.iter().product())]
        }
        (52, [U64(bits), Int(bound), U64(seed)]) => {
            let mut words = Words { state: *seed, given: 0 };
            let number = BigInt::random_bits(*bits, || words.next());
            let after = words.given;
            let below = BigInt::random_below(bound, || words.next()).ok_or(Status::NoResult)?;
            vec![Int(number), U64(after), Int(below), U64(words.given)]
        }
        (53, [Int(a)]) => {
            let mut told = Told::default();
            a.hash(&mut told);
            told.0
        }
        // One function alone, for shifts so long that some of them must stop the module.
        (54, [U64(which), Int(a), Int(b), U64(k)]) => {
            let mut x = a.clone();
            match which {
                0 => x.add_shl(b, *k),
                1 => x.sub_shl(b, *k),
                2 => x.set_bit(*k, true),
                3 => x.set_bit(*k, false),
                4 => x = a.low_bits(*k),
                5 => x = BigInt::from(a.bit(*k)),
                6 => x <<= *k,
                7 => x >>= *k,
                _ => return Err(Status::BadInput),
            }
            vec![Int(x)]
        }
        _ => return Err(Status::BadInput),
    })
}
