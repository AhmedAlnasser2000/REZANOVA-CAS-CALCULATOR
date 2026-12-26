<p align="center">
  <img src="docs/assets/branding/logo.png" alt="REZANOVA logo" width="562" />
</p>

# REZANOVA CAS

<p align="center">
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/github/license/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR" /></a>
  <a href="https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR?include_prereleases&sort=semver" /></a>
  <a href="https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR" /></a>
  <a href="https://doi.org/10.5281/zenodo.24771132"><img alt="DOI" src="https://zenodo.org/badge/DOI/10.5281/zenodo.24771132.svg" /></a>
  <a href="https://rezanova-cas.com"><img alt="Try in Browser" src="https://img.shields.io/badge/Try_in-Browser-orange?logo=googlechrome&logoColor=white" /></a>
  <a href="https://www.patreon.com/REZANOVACAS"><img alt="Support on Patreon" src="https://img.shields.io/badge/Patreon-Support-F96854?logo=patreon&logoColor=white" /></a>
</p>

**[Open REZANOVA CAS](https://rezanova-cas.com/) · [Try an equation](#equation) · [Explore integration](#integration) · [See the benchmarks](docs/validation/rust-migration-benchmarks.md) · [Build from source](#getting-started)**

NOTE: i will stop for a long time until AI comes stable or worthy because the latest limitations in quality and increasing costs of AI are becoming too much obtrusive, but i will still watch the repo from time to time

REZANOVA CAS is an open-source computer algebra system for solving equations, exploring graphs, finding symbolic integrals and writing mathematics. It runs in your browser and as a Linux desktop app. The interface is in English.

**When does a parabola stay entirely above the horizontal axis?** You can move a slider in Graphing to watch it approach the axis, ask Equation for the exact range of values, then explain the result in Notebook.

## What you can do today

Open the [browser app](https://rezanova-cas.com/) to start in Equation. Use **+** or <kbd>Ctrl</kbd>+<kbd>K</kbd> (<kbd>Cmd</kbd>+<kbd>K</kbd> on macOS) to open another workspace. Keep several problems open in separate tabs.

| Workspace | Try it |
| --- | --- |
| [Equation](#equation) | Solve for an unknown, vary a parameter or describe a region using inequalities. |
| [Graphing](#graphing) | Trace a curve, orbit a surface or explore a complex function through colour. |
| [Integration](#integration) | Find an antiderivative, examine the checks or reopen a saved derivation. |
| [Notebook](#notebook) | Combine prose, formulas and figures in a document you can share. |
| [Guide](#guide-and-app-controls) | Look up syntax, follow a worked example or dig into the mathematics. |
| Settings and History | Adjust the display or inspect existing records. Current workspaces do not add new History entries. |

The browser app works offline after the first successful load. Use **Install as app** where supported. Browser data stays in that browser. **The [v0.3.0 Linux packages](#preview-release) predate the current engines.** Build from source to try them on desktop.

[Calculate, Table, Matrix, Vector, Trigonometry, Geometry and Statistics](src/lib/workspaces/availability.ts) are unavailable while being rebuilt.

## Equation

Choose **Real**. Use the **Logic** keys to enter `∀x: x^2+ax+1>0`, then select **Solve**. This asks which values of $a$ make the quadratic strictly positive for every real $x$.

$$
\forall x\in\mathbb{R},\quad x^2+ax+1>0
\qquad\Longleftrightarrow\qquad -2<a<2
$$

Why are the endpoints excluded? Completing the square gives $(x+a/2)^2+1-a^2/4$. At either endpoint the minimum is zero. Expand **Verified exactly** to see what the solver checked.

- Enter one relation per row. <kbd>Enter</kbd> solves and <kbd>Shift</kbd>+<kbd>Enter</kbd> adds a row. Rows hold together. Use ∧, ∨ and ¬ for logical combinations.
- Choose the unknowns and inspect parameter cases and assumptions. Compare **Exact**, **Decimal** and **Both**. Keep the conditions with the answer.
- Solve polynomial and rational equations over the reals or complex numbers. Supported problems include polynomial systems, radicals, absolute values, logarithms, exponentials, Lambert W and periodic trigonometric families.
- Use ordered inequalities over the reals. Quantifier elimination (∀ and ∃) covers real polynomial rows. Decomposing regions can become expensive even with a few variables.

Exact roots may be specified by a polynomial and an isolating interval or region. Selected numerical problems also support certified root enclosures. Some parameter combinations, transcendental problems and large systems remain unresolved.

<table>
  <tr>
    <td width="50%">
      <img src="docs/assets/screenshots/equation-forall-quantifier.png" alt="Equation workspace deciding for all x, x squared plus a x plus 1 greater than 0, with the answer a in the open interval from minus 2 to 2, verified exactly" />
      <br />
      <sub><b>Quantifiers.</b> <code>∀x: x² + ax + 1 &gt; 0</code> gives <code>a ∈ (−2, 2)</code>, verified exactly.</sub>
    </td>
    <td width="50%">
      <img src="docs/assets/screenshots/equation-parameter-cases.png" alt="Equation workspace solving a x squared plus x plus 1 equals 0 as three exact cases over the parameter a" />
      <br />
      <sub><b>Parameters.</b> <code>ax² + x + 1 = 0</code> as exact cases over <code>a</code>, each checked at parameter values covering every case.</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2">
      <img src="docs/assets/screenshots/equation-region.png" alt="Equation workspace describing the region x squared plus y squared less than 1 and y greater than x as a cylindrical decomposition" />
      <br />
      <sub><b>Regions.</b> <code>x² + y² &lt; 1</code> and <code>y &gt; x</code> as a cylindrical decomposition.</sub>
    </td>
  </tr>
</table>

## Integration

In **Integration**, enter one indefinite integral with its differential, or use **Insert Integral** to wrap an expression. Start with the first integral and remove the factor $2x$. Then compare the two results with the third example.

| Input | What the result means |
| --- | --- |
| $\int 2x e^{x^2}\,dx$ | **Verified antiderivative**. Differentiating $e^{x^2}+C$ recovers the integrand. |
| $\int e^{x^2}\,dx$ | **Verified non-elementary**. The engine checked a proof that no elementary antiderivative exists. |
| $\int \sin x\,dx$ | **Unsupported structure**. This input lies outside the current method, even though $-\cos x+C$ is an elementary answer. |

The workspace accepts rational expressions in the integration variable, optionally with one compatible exponential family. Definite integrals, nested exponentials and general logarithmic, trigonometric or algebraic inputs remain outside this interface.

Open **Conditions** and **Verification details** to inspect restrictions and checks. A cancelled factor can still exclude a point. **Export derivation** saves evidence you can reopen and check against the problem.

<table>
  <tr>
    <td width="50%">
      <img src="docs/assets/screenshots/integration-rational-quartic.png" alt="Integration workspace integrating 1 over x to the fourth plus 1 as a verified sum over the roots of an exact polynomial" />
      <br />
      <sub><b>Rational integrals.</b> <code>∫ 1/(x⁴ + 1) dx</code> as a verified sum of logarithms over the roots of an exact polynomial.</sub>
    </td>
    <td width="50%">
      <img src="docs/assets/screenshots/integration-non-elementary.png" alt="Integration workspace proving that e to the x squared has no elementary antiderivative" />
      <br />
      <sub><b>Non-elementary proofs.</b> A certificate proves that <code>∫ e^{x²} dx</code> has no elementary antiderivative.</sub>
    </td>
  </tr>
</table>

## Graphing

Press **+** beside the tabs and choose **Graphing**. Enter `a=2` in one row and `y=x^2+ax+1` in another. The parabola touches the axis at $x=-1$. Drag the slider towards zero and watch a gap open. Move past $a=-2$ and the curve crosses the axis twice. [Equation](#equation) explains the boundary.

- **2D** supports explicit and implicit curves, inequalities, parametric and polar curves, piecewise functions, point sets and sliders.
- **3D** lets you turn, move and zoom real surfaces of the form `z = f(x, y)`, read a point from the formula and choose your own controls.
- **Complex** shows domain colouring, real and imaginary parts, magnitude, argument and loci. Use **Both** to compare views.

Read the evidence attached to a trace or analysis. A numerical sample, a certified enclosure and an exact value carry different information. Complex zero and pole counts apply within the analysed boundary and method limits. Fine detail can depend on scale and sampling. Riemann sheets, graph export and durable graph projects remain unfinished.

<table>
  <tr>
    <td width="50%">
      <img src="docs/assets/screenshots/graphing-implicit-relation-trace.png" alt="2D plot of the implicit relation sin(x-y)=6x with a traced coordinate readout" />
      <br />
      <sub><b>Implicit relations.</b> <code>sin(x−y)=6x</code> with click-to-trace.</sub>
    </td>
    <td width="50%">
      <img src="docs/assets/screenshots/graphing-points-of-interest-proved.png" alt="tan(sin x) with grey dots at its roots and extrema and a trace readout tagged PROVED" />
      <br />
      <sub><b>Proved readouts.</b> <code>tan(sin x)</code> with roots and extrema. The trace carries a <code>PROVED</code> badge.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/assets/screenshots/graphing-complex-domain-color-polynomial.png" alt="Domain colouring of z + z^4 rendered on the GPU with a traced point readout" />
      <br />
      <sub><b>GPU domain colouring.</b> <code>z + z⁴</code> in a WebGL2 shader, with <code>z</code>, <code>w</code>, <code>|w|</code> and <code>arg</code> at the traced point.</sub>
    </td>
    <td width="50%">
      <img src="docs/assets/screenshots/graphing-3d-interactive.png" alt="3D interactive graph rendered through the Three.js/WebGL2 adapter" />
      <br />
      <sub><b>3D.</b> Surfaces you turn, move, zoom and walk through, with controls you can change.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/assets/screenshots/graphing-piecewise-brace-editor.png" alt="Piecewise brace editor with three coloured branches, an otherwise row and a coverage strip" />
      <br />
      <sub><b>Piecewise brace editor.</b> Coloured branches, drag to reorder, and a strip showing where each branch is drawn.</sub>
    </td>
    <td width="50%">
      <img src="docs/assets/screenshots/graphing-tan-asymptotes.png" alt="tan x with dashed vertical asymptotes labelled as multiples of pi" />
      <br />
      <sub><b>Asymptotes named exactly.</b> <code>tan x</code> with <code>x = π/2</code>, <code>x = 3π/2</code>, …</sub>
    </td>
  </tr>
</table>

## Notebook

Write an explanation alongside math blocks, pictures and captions. Organize it with headings and an outline, set up pages, and return to drafts through the local library, autosave, revisions and Trash.

Export to PDF, editable Word or offline Web. Some formatting is approximated in Word. The desktop app can also save and import portable `.cwiznb` packages. You can resize and rotate pictures. The current controls do not start a crop.

<table>
  <tr>
    <td width="50%">
      <img src="docs/assets/screenshots/notebook-insert-tab.png" alt="Notebook Insert tab showing Structure, in-text math, separate equation, and media insertion tools" />
      <br />
      <sub><b>Insert tab.</b> Structure, math blocks and media.</sub>
    </td>
    <td width="50%">
      <img src="docs/assets/screenshots/notebook-home-toolbar.png" alt="Notebook Home tab showing the rich-text formatting toolbar" />
      <br />
      <sub><b>Home tab.</b> The rich-text formatting toolbar.</sub>
    </td>
  </tr>
</table>

## Guide and app controls

Open **Guide** from the menu or a workspace help link. Search for a task or symbol, follow the steps, then expand the mathematical explanation. Worked examples connect the reference to Equation, Graphing and Integration. Guide also covers mathematical input, Notebook, Settings, History and troubleshooting.
Open **Guide** from the Menu. Search for a task or symbol, follow the steps, then expand the mathematical explanation. Worked examples connect the reference to Equation, Graphing and New Integration. Guide also covers mathematical input, Notebook, Settings, History and troubleshooting.

**Settings** includes contrast, notation and Notebook preferences. For UI scale, use desktop controls or browser zoom. **History** lets you search, filter and inspect existing records. A restored input draft is separate from History. Save important results and derivations explicitly.

## How to read an answer

Equation and Integration can display a preview while verification runs. **Not checked yet** means the check is in progress. **Not checked** can follow an interruption or a limit. **Verification failed** keeps the answer visible with the reason the verifier rejected it. Do not rely on a rejected result. If you edit a problem, check whether the displayed result belongs to the previous input.

Inspect the verification message, assumptions and restrictions before using a result. A work limit or unsupported input leaves the question open. Check important results independently, especially while REZANOVA is in preview.

## Why REZANOVA was rebuilt

The first engines grew one family at a time. Equation began with simple solving, then higher degrees behind caps, then complex numbers, then inequalities, then Cardano's and Ferrari's formulas for cubics and quartics. Each step was another special route, and the other workspaces grew the same way. It worked, but it could never become general. There are always more families than routes.

That limitation saddened me, so instead of adding the next family I started over. The new Equation and Integration engines were built on general algorithms and decision procedures from day one. They handle whole classes of problems instead of lists of cases.

## Inside the engines

Equation and Integration have separate Rust solvers. The React and TypeScript interface uses MathLive for input and runs the solvers as WebAssembly in workers, including in the Tauri desktop frontend. The execution coordinator manages launch, cancellation and stale results.

| Component | Where to look |
| --- | --- |
| Equation | [Rust solver](crates/rezanova-equation/) · [WebAssembly boundary](crates/rezanova-equation-wasm/) · [Phase 2 roadmap](docs/architecture/equation/equation-phase2-roadmap.md) |
| Integration | [Rust solver](crates/rezanova-integration/) · [WebAssembly input and records](crates/rezanova-integration-wasm/src/page/) · [Roadmap](docs/architecture/calculus/integration-reconstruction-roadmap.md) |
| Shared infrastructure | [Exact integers](crates/rezanova-bigint/) · [Input](crates/rezanova-input/) · [Worker loader](src/lib/wasm-engine/) · [Execution](src/lib/ooe/) |
| Application | [Workspace views](src/app/) · [Graphing](src/lib/graphing/) · [Notebook](src/lib/notebook/) · [Guide](src/lib/guide/) · [Desktop](src-tauri/) |
| Website | [English and Arabic Astro project](website/README.md) with [examples generated by the engines](tools/website-examples.ts) |

**Equation** uses exact polynomial arithmetic, algebraic number fields, Gröbner bases and cylindrical algebraic decomposition. [Work after the port](docs/architecture/equation/w2-spec.md) improved factorization and system decomposition. For example, the solver can now describe the two real curves of Cyclic-4.

**Integration** uses Risch-style decision procedures. The backend can also handle selected towers of logarithms and exponentials and algebraic functions on curves. These capabilities are tested directly in Rust and WebAssembly. The [workspace](#integration) exposes a narrower input language.

## Performance of the Rust migration

In the migration measurements, 333 typed Integration cases took **5.8 seconds** through the WebAssembly page service, down from **387 seconds** in the previous TypeScript service. Parsing accounted for 2.8 seconds of that 5.8.

| Recorded workload | Former TypeScript | Rust WebAssembly | Native Rust backend |
| --- | ---: | ---: | ---: |
| Equation · 1,195 ordinary runs | 46.3 s | 26.6 s | 17.1 s |
| Integration · 169 rational answers | 71.1 s | 1.42 s | 0.98 s |
| Integration · 105 exponential decisions | 71.69 s | 0.635 s | 0.429 s |
| Integration · 183 transcendental tower decisions | 309.7 s | — | 0.52 s |
| Integration · 32 algebraic integrals | 307.9 s | — | 3.71 s |

These are historical totals for specific workloads. The tower comparison was about **600×** faster in aggregate and **29×** at the median per case. Some Equation cases ran slower in WebAssembly. A dash means no comparable timing is reported.

[Read the benchmark report](docs/validation/rust-migration-benchmarks.md) for timing boundaries, individual cases, verification costs and limitations.

## Getting started

Install **Node.js 26**, npm and rustup. Browser development and production builds compile the input, Integration and Equation WebAssembly modules. Install the [pinned Rust toolchain and WebAssembly target](crates/rust-toolchain.toml) from the repository root.

```sh
(cd crates && rustup toolchain install)
npm ci
npm run dev
```

For desktop development, also install the [Tauri prerequisites](https://tauri.app/start/prerequisites/) and run `npm run tauri:dev`. On Linux this checks WebKitGTK and file watcher limits. Use `npm run tauri:dev:watch` for Rust hot reload.

Build the web app with `npm run build` or desktop packages with `npm run tauri:build`.

## Preview release

The latest packaged preview, [v0.3.0](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/releases/tag/v0.3.0), uses earlier engines. The workspace descriptions above refer to the current source tree. See the [release process](docs/release/release-process.md) and [changelog](CHANGELOG.md).

## Validation and testing

Start with the checks affected by your change. The local selectors compare against the merge base with `origin/main`.

```sh
npm run test:affected -- --list
npm run test:affected
npm run test:rust-core -- --print-scope
npm run test:rust-core
```

The Rust selector includes dependent crates. CI runs the complete Rust core checks with `--all`. The broad `npm run test:gate` includes desktop checks and is reserved for closeout or cross-cutting changes. The Rust core has its own gate.

## Contributing

Mathematical counterexamples, performance measurements, accessibility improvements and documentation are welcome. For a problem report, include the input, workspace, domain, assumptions, expected result and actual status. Omit private information.

Read [AGENTS.md](AGENTS.md) before contributing. Keep solver logic within its workspace. Document changes to mathematical capabilities in Guide, check examples against the engine and inspect rendered results in the app.

## Support REZANOVA

REZANOVA is free and open source, and I build it in my own time, alongside my studies. If it helps you, you can support its development on [Patreon](https://www.patreon.com/REZANOVACAS). In the app, choose **Support REZANOVA** in the ☰ menu.

Supporters are named below. They also get development updates, early previews and a vote in polls on what comes next, whenever one is open.

### Supporters

No supporters yet. The first name will appear here.

## Authorship

**Ahmed Faisal Alnasser** created REZANOVA CAS. Claude (Anthropic) and Codex (OpenAI) are AI coding co-authors. Gemini supported research and review.

The code is AI-written. The engineering is mine. I chose the algorithms, the verification rules, the architecture and the way the workspaces fit together. Those decisions include the Order of Execution system, the Supercarrier architecture and the reconstruction of Equation and Integration.

The source is archived on [Zenodo](https://doi.org/10.5281/zenodo.24771132) and [Software Heritage](https://archive.softwareheritage.org/swh:1:snp:963e7daee53f917adc42f898bb667d30a50d6e62/). See [CITATION.cff](CITATION.cff) for citation metadata.

## License and trademarks

REZANOVA is released under the [Apache License 2.0](LICENSE). Forks and derivative projects are welcome under that license, provided they keep the copyright and license notices and the [NOTICE](NOTICE) file, and mark the files they change.

Versions up to and including v0.3.0 were released under the MIT License, and those releases stay under it.

**REZANOVA CAS** is the official name. It, together with **REZANOVA**, **REZANOVA CALCWIZ**, **REZANOVA WORKBENCH**, the logos and `rezanova-cas.com`, is a trademark of Ahmed Faisal Alnasser. Forks must use a distinct name and must not suggest official endorsement. See the [trademark policy](TRADEMARK.md), including the [former name and Casio disclaimer](TRADEMARK.md#former-name), and [CITATION.cff](CITATION.cff) to cite REZANOVA.
