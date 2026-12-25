# Trial brief: can this tool machine-check our Rust? (same text for both tools)

You try ONE proof tool on four small pieces of Rust. Another agent tries the other tool. You do not see its work, and you do not ask about it. The result decides which tool a new crate uses, so an honest "not finished, here is where it stopped" is worth more than a good-looking claim.

## Background
- The repository is `<repository>`. **Read only. Do not write, commit, push, or run git commands that change it.** The specification is `docs/architecture/numerics/n0-spec.md` there (§3).
- The shared samples are in `<trials>/samples`. **Do not edit them.** Copy them into your own folder. Their documentation comments state exactly what must be proved. They pass numerical tests.
- Work only inside your own folder (named in your instructions).

## The samples
| | Code | To prove, for ALL allowed inputs |
|---|---|---|
| S1 | `round_shr` | the "Ensures" lines: within half of 2^k, a tie gives an even result, exact when divisible; and that it never panics |
| S2 | `rad_mul` | the "Ensures" lines, and no overflow |
| S3 | `exp_series` | the "Ensures" lines, against the REAL exponential function of the proof library, and no overflow |
| S4a | `mul_basecase_into` with what it calls (`mul_limb_add_in_place`, `mul_add2`), in `crates/rezanova-bigint/src/nat/mul.rs` and `src/limb.rs`, 64-bit digits, **unchanged** | val(out) = val(a)·val(b) when out.len() = a.len() + b.len(); it never panics |
| S4b | `karatsuba::mul_into` in `src/nat/karatsuba.rs`, unchanged | nothing. Only report whether the tool accepts and translates it, and what stops it |

Order: S2, S3, S1, S4a, S4b.

## Rules
1. **Prove facts about the code the tool translated**, not about a hand-written copy. If the tool cannot translate a sample as it stands, first record exactly why. Then you may make the smallest change to your copy that keeps the same meaning. List every such change.
2. **No holes.** No `sorry`, `admit`, `Admitted`, or axiom of your own. At the end print the tool's own list of assumptions for each main theorem (`#print axioms`, `Print Assumptions`) and save it. If the tool's own library needs an assumption about a Rust primitive, name it.
3. **The statement matters most.** Write each final theorem so that a reader can compare it with the "Ensures" lines. State the preconditions no stronger than the samples do.
4. **A wrong program must fail.** For every sample you prove, change the Rust (S1: `half == 1 && low != 0`; S2: round down instead of up; S3: seven terms become three; S4a: do not store the last carry), translate again, and show that the proof no longer checks. Then restore the code. Save the error.
5. Install nothing outside your folder, apart from Rust toolchains through rustup and packages through nix or cargo. **If a site is blocked by the network proxy, do not work around it. Stop that part and report the site's name.** Do not change network settings.
6. Do not copy proofs from published libraries into our files. Using a library through its normal import is fine.
7. Keep single commands under about 10 minutes, and use at most 3 cores, because other work runs on this 4-core machine with 15 GB of memory.
8. If a sample resists after several real attempts, move to the next one, and report what is missing. Do not weaken a statement in silence.

## Leave behind, in your folder
- `check.sh`: from a clean state, translates the samples again and checks every proof. It must fail if anything fails.
- `REPORT.md`, with numbers you measured and not guesses:
  - per sample: translated unchanged or not (with the changes); proved, partly proved or not; lines of Rust, of specification and of proof; the planted fault's result;
  - the exact final theorems, copied from the files;
  - the assumptions list for each;
  - time and peak memory of `check.sh`; size of what must be downloaded; versions of everything;
  - what must be trusted (the translator, its models of Rust's own functions, the proof checker);
  - licences of the tool and libraries;
  - what was hard, what the tool forced on the Rust code, and what you expect for (a) Karatsuba and (b) a function like exp at any precision.

Your final message: a short summary of the same, ending with what is NOT proved.
