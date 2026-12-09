# G2 results — exact rationals

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## What exists now

Graphing's own exact rationals on `rezanova-bigint`: the exact referee that G3 to G5 are checked against, and the base of the exact tier later.

| Capability | Example |
| --- | --- |
| Exact arithmetic, order, whole parts, whole powers | 1/6 + 1/3 = 1/2; round(5/2) = 2 and round(7/2) = 4 |
| Decimal text read exactly | `0.1` is 1/10; `1.5e-3` is 3/2000; `1,5`, `.5`, `5.`, `1e`, `inf` are refused with the byte index |
| Decimal text written exactly | 1/8 is `0.125`; 1/3 has no ending expansion and is not written |
| A double read exactly | the double next to 0.1 is 3602879701896397 / 2^55, that is 0.1000000000000000055511151231257827021181583404541015625 |
| One rounding in a stated direction | 1/3 goes down to 0x3FD5555555555555 and up to 0x3FD5555555555556 |

## Evidence

- Tests: 21 for the rationals, on 64-bit and 32-bit digits.
- Generated cases, fixed seeds: 1,500 per property in the ordinary run; 150,000 per property optimized. Time of the optimized sets: about 7 s per digit size.
- Independent of our code: agreement with the platform's correctly rounded `+`, `*`, `/` and with Rust's decimal reading.
- Planted faults: 44, each caught.

## Gains over TypeScript

Today's engine has no exact numbers: `0.1` enters as the double next to it, and nothing can check a rounded result. G2 does not change what the app shows (the kernel is not used before K6). Its gain is the referee: from G3 on, every bound the kernel returns is compared with the exact value.

## For the user to confirm

- **The decimal exponent limit, 10^±100,000.** A limit on the document. `1e100000` is read; `1e100001` is refused with a reason.
