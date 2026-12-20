# REZANOVA CAS · Rust migration benchmarks

[Back to the project](../../README.md) · [Equation](#equation) · [Integration](#integration) · [Backend measurements](#integration-backend) · [Proof replay](#checking-a-saved-proof)

In December 2026, REZANOVA moved Equation and Integration from TypeScript to Rust. This report collects the measurements recorded during that migration. The most directly relevant result for someone using Integration is the **333 typed inputs** comparison. Total page-service time fell from **387 s to 5.8 s**, with a median speedup of **57×** per input.

## Reading the numbers

- **WebAssembly** runs the Rust engines in the application. The migration team timed the modules and services outside the interface. Screen rendering, network downloads and a user's time entering a problem are outside these comparisons.
- **Native Rust** measures optimized backend code directly. Both the browser and Tauri frontend use WebAssembly for these solvers. Native timings also cover mathematics the current input fields cannot express.
- **Aggregate speedup** divides total TypeScript time by total Rust time for the indicated workload. A few expensive cases can dominate it. **Median speedup** takes the middle of the individual ratios. Ratios are rounded, sometimes from more precise times than the displayed totals.
- The workloads overlap. Each row has its own baseline, setup and stopping rules. Keep the rows separate. A comparison restricted to answered cases says how fast the two engines handled those cases. The separate outcome counts show where their coverage differed.

The linked reports describe the original harnesses. Some used temporary tools and the former TypeScript engines, which have since been retired. These historical figures do not predict a specific device's performance or compare REZANOVA with another product.

## Equation

The team measured complete responses with previews in Node 24, using the best of three runs after warm-up. The table uses plain WebAssembly. Each row comes from the indicated stage of the port.

| Workload | TypeScript | WebAssembly | Native Rust | Median speedup in WebAssembly |
| --- | ---: | ---: | ---: | ---: |
| [1,195 ordinary runs](../architecture/equation/w0c1-port-spec.md?plain=1#L405-L409) | 46.3 s | 26.6 s | 17.1 s | 2.75× |
| [686 earlier ordinary runs](../architecture/equation/w0c1-port-spec.md?plain=1#L347-L351) | 16.9 s | 7.9 s | 5.1 s | 2.88× |
| [13 difficult runs](../architecture/equation/w0c1-port-spec.md?plain=1#L347-L369) | 44.6 s | 65.0 s | 25.8 s | 1.73× |

WebAssembly completed the 1,195 ordinary runs in 26.6 seconds, a **1.74×** aggregate speedup. It was slower on 22 individual runs. On the difficult set, the median case improved while the total **increased by 20.4 seconds**. One complex problem exhausted the work limit in both engines and took 1.9 times as long in WebAssembly. The ordinary results exclude separately tracked slow runs.

**Did the answers change?** The [migration comparison](../architecture/equation/w0c2-parity1-spec.md?plain=1#L94-L116) recorded 5,695 responses. Of these, 5,693 matched byte for byte. Two readings of the same complex problem matched mathematically. The records include repeated problems, refusals and incomplete outcomes. Neither engine improved or lost an answer category on the compared runs.

**What improved afterwards?** [Nested absolute values](../architecture/equation/w1-spec.md?plain=1#L119-L126) that had exhausted the work budget became tractable. [Multivariate factorization](../architecture/equation/w2-spec.md?plain=1#L768-L785) gave 18 recorded problems closed forms or clearer case splits. In a [37-run systems study](../architecture/equation/w2-spec.md?plain=1#L1525-L1576), 26 runs solved, eight verified results exceeded the 10,000-node result limit and three stopped. A verified result can still be too large to deliver.

## Integration

### From typed input to result

The [page-service comparison](../architecture/calculus/integration-port4-spec.md?plain=1#L95-L100) used a cold TypeScript process and a fresh WebAssembly instance, reflecting the two execution models. The report records the best of three.

| Measurement | TypeScript | Rust WebAssembly |
| --- | ---: | ---: |
| Total for 333 timed cases | 387 s | 5.8 s |
| The case that took longest in TypeScript | 35.4 s | 0.10 s |

The overall ratio was approximately **67×**. Restricting the comparison to 298 answers gave **79×**. Parsing alone accounted for 2.8 s of the 5.8 s WebAssembly total.

The separate **334-input comparison** checked preliminary answers and result documents. There were 331 identical outcomes, including a parser failure reproduced by both versions. Rust answered three cases where TypeScript reached an integer-size limit during checking.

### Rational and exponential integration

These engine measurements include Rust's verification, preparation of readable answers and proof writing. The TypeScript baseline measures production and checking. The rational baseline excludes input lowering. The original reports give the repetition counts and build details.

| Workload | TypeScript | Plain WebAssembly | Native Rust | Median WebAssembly speedup |
| --- | ---: | ---: | ---: | ---: |
| [169 rational answers](../../.memory/sessions/2026-12/2026-12-03/2026-12-03__port1/g5-parity.md?plain=1#L60-L75) | 71.1 s | 1.42 s (50×) | 0.98 s (72×) | 44× |
| [105 exponential decisions](../../.memory/sessions/2026-12/2026-12-04/2026-12-04__port2/g5-parity.md?plain=1#L44-L62) | 71.694 s | 0.635 s (113×) | 0.429 s (167×) | 20× |

The exponential total includes 69 exponential antiderivatives, four answers where the exponentials cancel and 32 proofs of non-elementarity. The last group alone went from 12.438 s to 0.187 s in WebAssembly. Proving that no elementary answer exists is part of the measured work.

## Integration backend

The [Integration workspace](../../README.md#integration) accepts rational expressions with at most one supported exponential family. The backend also works with selected towers of functions and algebraic curves. A tower builds more complex expressions one level at a time, for example by taking a logarithm over a field that already contains an exponential.

| Workload | TypeScript | Native Rust | Reported gain |
| --- | ---: | ---: | ---: |
| [584 differential-field operations](../architecture/calculus/integration-port3-spec.md?plain=1#L371-L387) | 35.6 s | 0.23 s | 157× |
| [183 tower problems decided by both engines](../architecture/calculus/integration-port3-spec.md?plain=1#L572-L579) | 309.7 s | 0.52 s | ~600× |
| [1,310 independent evidence checks](../architecture/calculus/integration-port3-spec.md?plain=1#L559) | 35.9 s | 0.67 s | 54× |
| [886 operations on algebraic curves](../architecture/calculus/integration-port4-spec.md?plain=1#L708) | 1,437 s | 9.4 s | ~153× |
| [413 operations on algebraic differentials](../architecture/calculus/integration-port4-spec.md?plain=1#L745) | 3,879.8 s | 4.42 s | ~880× |
| [10 torsion decisions](../architecture/calculus/integration-port4-spec.md?plain=1#L776) | 188.7 s | 1.57 s | ~120× |
| [32 algebraic integration problems](../architecture/calculus/integration-port4-spec.md?plain=1#L803) | 307.9 s | 3.71 s | ~83× |

**Towers.** The 183-case timing includes forming, deciding and verifying each problem. The median speedup was **29×**. Across the wider 209-case collection, 203 records matched byte for byte and Rust answered six cases where TypeScript stopped. The 584-operation measurement times individual kernel calls with the TypeScript tower certificate already checked.

**Algebraic functions.** The 886- and 413-operation measurements include building inputs in Rust and use the best of three Rust runs. TypeScript timed the calls after building the inputs. The 413-operation Rust measurement also excludes some checks. For the cost of solving an algebraic integral, the **32-integral comparison** is more informative. Its Rust time includes constructing the curve, making the decision and checking it.

**Coverage.** The [final algebraic report](../architecture/calculus/integration-port4-spec.md?plain=1#L966-L991) records 20,600 identical comparisons, 47 improvements, 17 stops in both engines and ten separately skipped calls. These include intermediate operations. The distinct collection of 51 algebraic problems contains 37 elementary answers and 14 proofs of non-elementarity. Each proof was exported, replayed without the solver and encoded again to the same bytes. Six of those problems had previously hit the TypeScript engine’s 2,048-bit integer limit. Rust answered all six.

## Checking a saved proof

How long does it take to check someone else's work? The following measurements separate finding and verifying a result from replaying an existing certificate.

| Algebraic integral | Historical TypeScript CI test | Native Rust decision and verification | Native Rust replay only |
| --- | ---: | ---: | ---: |
| Schultz's order-29 integral | 1,121–1,263 s | 0.33 s | 7.2 ms |
| Schultz's rationally dependent residues | 970 s | 0.82 s | 10.9 ms |

The [old CI tests](../architecture/calculus/integration-port4-spec.md?plain=1#L810-L820) included encoding, decoding and replay. The [Rust replay measurement](../architecture/calculus/integration-port4-spec.md?plain=1#L848-L861) includes decoding, rebuilding the tower and checking the proof. Different hardware and timing boundaries prevent a direct speedup calculation across these columns.

The earlier proof-format studies also measured storage. [Rational proofs](../architecture/calculus/integration-port1-spec.md?plain=1#L100-L107) used about 1/230 of the previous space, with native verification 75× faster. [Exponential proofs](../architecture/calculus/integration-port2-spec.md?plain=1#L128-L134) used about 1/524 of the previous space, with verification 54× faster. These ratios apply to the study samples. Individual file sizes vary.
