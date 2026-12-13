// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The binder on spec §12's groups 1 to 6 and 8 at reading level, the units spec's tokens, the §15 defaults and
//! local variables (parts 4b-1, 4b-2a and 4b-2b). Each case pins the dump of the bound problem: its symbols with
//! kinds, origins, targets, guards and uses; the bound rows; the readings with their switches; and the diagnostics
//! with their fixes. Every case is also checked by [`common::check_bound`]: ranges lie inside their rows, and every
//! fix and switch, applied, gives rows that read and bind with fewer occurrences of its rule. The binder's own
//! rules are in `binding_rules.rs`, and the problem checker's in `checker.rs`.

mod common;

use common::{case, rows};
use rezanova_input::bind::dump::dump;
use rezanova_input::bind::{BoundRow, bind};

/// Group 1: the handoff's measured table, each input a problem of its own. Sequences and derivatives are read
/// (part 4b-2a); weak built-ins typed by hand are products with a switch, and from a template they are the function.
#[test]
fn group_1_the_measured_table() {
    case(
        &[r"x_1+x_2=3"],
        r##"
symbols
  #0 x_{1} free undeclared uses=1
  #1 x_{2} free undeclared uses=1
rows
  0 math ((x_{1} + x_{2}) = 3)
readings
diagnostics
"##,
    );
    case(
        &[r"x_{1,2}=0"],
        r##"
symbols
  #0 x_{1,2} free undeclared uses=1
rows
  0 math (x_{1,2} = 0)
readings
diagnostics
"##,
    );
    case(
        &[r"\alpha_1+1=3"],
        r##"
symbols
  #0 \alpha_{1} free undeclared uses=1
rows
  0 math ((\alpha_{1} + 1) = 3)
readings
diagnostics
"##,
    );
    case(
        &[r"v_{max}"],
        r##"
symbols
  #0 v_{max} free undeclared uses=1
rows
  0 math v_{max}
readings
  r0:0..7 subscript-label "\\(v_max\\) · one name"
    switch "split into \\(m·a·x\\)" r0:3..6="m\\cdot a\\cdot x"
diagnostics
"##,
    );
    case(
        &[r"T_{\text{room}}"],
        r##"
symbols
  #0 T_{\text{room}} free undeclared uses=1
rows
  0 math T_{\text{room}}
readings
diagnostics
"##,
    );
    case(
        &[r"v_{\mathrm{max}}"],
        r##"
symbols
  #0 v_{\mathrm{max}} free undeclared uses=1
rows
  0 math v_{\mathrm{max}}
readings
diagnostics
"##,
    );
    case(
        &[r"\theta^2=4"],
        r##"
symbols
  #0 \theta free undeclared uses=1
rows
  0 math ((^ \theta 2) = 4)
readings
diagnostics
"##,
    );
    case(
        &[r"a_{n+1}=2a_n"],
        r##"
symbols
  #0 n index inferred(sequence) uses=2
  #1 a sequence inferred(sequence) uses=2
rows
  0 math ((entry a (n + 1)) = (* 2 (entry a n)))
readings
  r0:0..7 sequence "\\(a\\) · a sequence in \\(n\\) · inferred"
    switch "declare sequence \\(a(n)\\): adds the row sequence \\(a(n)\\)" +sequence "a(n)"
diagnostics
  hint r0:0..7 no-initial-values "\\(a\\) has no initial values, so the answer will contain free constants."
"##,
    );
    case(
        &[r"F_{n+1}=F_n+F_{n-1}"],
        r##"
symbols
  #0 n index inferred(sequence) uses=3
  #1 F sequence inferred(sequence) uses=3
rows
  0 math ((entry F (n + 1)) = ((entry F n) + (entry F (n - 1))))
readings
  r0:0..7 sequence "\\(F\\) · a sequence in \\(n\\) · inferred"
    switch "declare sequence \\(F(n)\\): adds the row sequence \\(F(n)\\)" +sequence "F(n)"
diagnostics
  hint r0:0..7 no-initial-values "\\(F\\) has no initial values, so the answer will contain free constants."
"##,
    );
    case(
        &[r"\sum_{k=0}^n a_k"],
        r##"
symbols
  #0 a sequence inferred(sequence) uses=1
  #1 n free undeclared uses=1
  #2 k local local(0) uses=1
rows
  0 math (sum k#2 :from 0 :to n (entry a k#2))
readings
  r0:13..16 sequence "\\(a\\) · a sequence in \\(n\\) · inferred"
    switch "declare sequence \\(a(n)\\): adds the row sequence \\(a(n)\\)" +sequence "a(n)"
diagnostics
  hint r0:13..16 no-initial-values "\\(a\\) has no initial values, so the answer will contain free constants."
"##,
    );
    case(
        &[r"Heat=2"],
        r##"
symbols
  #0 H free undeclared uses=1
  #1 \mathrm{e} constant(euler-e) default(default-meaning) uses=1
  #2 a free undeclared uses=1
  #3 t free undeclared uses=1
rows
  0 math ((* H \mathrm{e} a t) = 2)
readings
  r0:0..4 adjacent-letters "\\(H·e·a·t\\) (product)"
    switch "make \\(Heat\\) one name: adds the row var \\(Heat\\)" +var "Heat"
  r0:1..2 default-meaning "\\(e\\) · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:1..2="\\htmlData{sym=elementary-charge}{e}"
    switch "the elementary charge (every \\(e\\) in the problem)" +constant "e" meaning "elementary-charge"
    switch "a plain name (this occurrence)" r0:1..2="\\htmlData{sym=name}{e}"
diagnostics
"##,
    );
    case(
        &[r"\mathrm{Heat}=2"],
        r##"
symbols
  #0 \mathrm{Heat} free undeclared uses=1
rows
  0 math (\mathrm{Heat} = 2)
readings
  r0:0..13 upright-word "\\(\\mathrm{Heat}\\) · one name"
diagnostics
"##,
    );
    case(
        &[r"\Delta t=2"],
        r##"
symbols
  #0 \Delta free undeclared uses=1
  #1 t free undeclared uses=1
rows
  0 math ((* \Delta t) = 2)
readings
  r0:0..8 adjacent-letters "\\(\\Delta·t\\) (product)"
    switch "treat \\(\\Delta t\\) as one variable: adds the row var \\(\\Delta t\\)" +var "\\Delta t"
diagnostics
"##,
    );
    case(
        &[r"M(a^2+b^2)"],
        r##"
symbols
  #0 M free undeclared uses=1
  #1 a free undeclared uses=1
  #2 b free undeclared uses=1
rows
  0 math (* M (paren ((^ a 2) + (^ b 2))))
readings
  r0:0..10 letter-before-brackets "\\(M·(…)\\) (product)"
    switch "read \\(M\\) as a function: adds the row function \\(M(x)\\)" +function "M(x)"
diagnostics
"##,
    );
    case(
        &[r"f(x)=x^2"],
        r##"
symbols
  #0 f free undeclared uses=1
  #1 x free undeclared uses=2
rows
  0 math ((* f (paren x)) = (^ x 2))
readings
  r0:0..4 letter-before-brackets "\\(f·(…)\\) (product)"
    switch "read \\(f\\) as a function: adds the row function \\(f(x)\\)" +function "f(x)"
diagnostics
"##,
    );
    case(
        &[r"W_0(x)=1"],
        r##"
symbols
  #0 W_{0} free undeclared uses=1
  #1 x free undeclared uses=1
rows
  0 math ((* W_{0} (paren x)) = 1)
readings
  r0:0..6 weak-builtin "\\(W_{0}·(…)\\) (product; not Lambert W)"
    switch "read as Lambert W" r0:0..3="\\htmlData{sym=lambert-w}{W_0}"
    switch "read \\(W_{0}\\) as a function: adds the row function \\(W_{0}(x)\\)" +function "W_{0}(x)"
diagnostics
"##,
    );
    case(
        &[r"W_{-1}(x)=1"],
        r##"
symbols
  #0 W_{-1} free undeclared uses=1
  #1 x free undeclared uses=1
rows
  0 math ((* W_{-1} (paren x)) = 1)
readings
  r0:0..9 weak-builtin "\\(W_{-1}·(…)\\) (product; not Lambert W)"
    switch "read as Lambert W" r0:0..6="\\htmlData{sym=lambert-w}{W_{-1}}"
    switch "read \\(W_{-1}\\) as a function: adds the row function \\(W_{-1}(x)\\)" +function "W_{-1}(x)"
diagnostics
"##,
    );
    case(
        &[r"J_\nu(x)=0"],
        r##"
symbols
  #0 J_{\nu} free undeclared uses=1
  #1 x free undeclared uses=1
rows
  0 math ((* J_{\nu} (paren x)) = 0)
readings
  r0:0..8 weak-builtin "\\(J_{\\nu}·(…)\\) (product; not Bessel J)"
    switch "read as Bessel J" r0:0..5="\\htmlData{sym=bessel-j}{J_\\nu}"
    switch "read \\(J_{\\nu}\\) as a function: adds the row function \\(J_{\\nu}(x)\\)" +function "J_{\\nu}(x)"
diagnostics
"##,
    );
    case(
        &[r"\htmlData{sym=lambert-w}{W_0}(x)=1"],
        r##"
symbols
  #0 W builtin(lambert-w) meaning(0) uses=1
  #1 x free undeclared uses=1
rows
  0 math ((W :branch 0 x) = 1)
readings
diagnostics
"##,
    );
    case(
        &[r"\htmlData{sym=bessel-j}{J_\nu}(x)=0"],
        r##"
symbols
  #0 J builtin(bessel-j) meaning(0) uses=1
  #1 \nu free undeclared uses=1
  #2 x free undeclared uses=1
rows
  0 math ((J :order \nu x) = 0)
readings
diagnostics
"##,
    );
    case(
        &[r"\log_2(x)=3"],
        r##"
symbols
  #0 \log builtin(log) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((\log :base 2 x) = 3)
readings
diagnostics
"##,
    );
    case(
        &[r"\frac{dy}{dx}=y"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=1
  #1 y function/1 inferred(derivative) uses=2
rows
  0 math ((diff [x^1] y) = y)
readings
  r0:0..13 leibniz "\\(dy/dx\\) · a derivative · default"
    switch "\\((d\\cdot y)/(d\\cdot x)\\), a product" r0:7..7="\\cdot " r0:11..11="\\cdot "
diagnostics
"##,
    );
    case(
        &[r"\frac{\mathrm{d}y}{\mathrm{d}x}=y"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=1
  #1 y function/1 inferred(derivative) uses=2
rows
  0 math ((diff [x^1] y) = y)
readings
diagnostics
"##,
    );
    case(
        &[r"\frac{d}{dx}(x^2)=2"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=2
rows
  0 math ((diff [x^1] (paren (^ x 2))) = 2)
readings
  r0:0..17 leibniz "\\(d/dx\\) · a derivative · default"
diagnostics
"##,
    );
    case(
        &[r"\frac{\partial u}{\partial x}=0"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=1
  #1 u function/1 inferred(derivative) uses=1
rows
  0 math ((diff [x^1] u) = 0)
readings
diagnostics
"##,
    );
    case(
        &[r"M dx+N dy=0"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=1
  #1 y independent inferred(derivative) uses=1
  #2 M free undeclared uses=1
  #3 N free undeclared uses=1
rows
  0 math (((* M (dx x)) + (* N (dx y))) = 0)
readings
  r0:2..4 differential-form "d⟨x⟩ · a differential form · default"
    switch "d is a coefficient: adds the row param \\(d\\)" +param "d"
diagnostics
"##,
    );
    case(
        &[r"y'=y"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=0
  #1 y function/1 inferred(derivative) uses=2
rows
  0 math ((d^1 y) = y)
readings
  r0:0..2 derivative "\\(y\\) · a function of \\(x\\) · default"
    switch "a function of \\(t\\): adds the row function \\(y(t)\\)" +function "y(t)"
    switch "\\(y^{\\prime}\\) is a name: adds the row var \\(y^{\\prime}\\)" +var "y^{\\prime}"
diagnostics
"##,
    );
    case(
        &[r"\int x dx"],
        r##"
symbols
  #0 x local local(0) uses=1
rows
  0 math (int x#0 x#0)
readings
diagnostics
"##,
    );
}

/// Group 2: shadowing. A declared W₀ is a plain product; an undeclared J₀(x) beside a declared J keeps its
/// switch; a declared multi-letter name is found inside a juxtaposition, and x″(t) makes x a function of t; a name
/// that splits into declared names is an error.
#[test]
fn group_2_shadowing() {
    case(
        &[r"!param W_0", r"W_0(x-1)=0"],
        r##"
symbols
  #0 W_{0} param declared(0) uses=1
  #1 x free undeclared uses=1
rows
  0 decl param #0
  1 math ((* W_{0} (paren (x - 1))) = 0)
readings
diagnostics
"##,
    );
    case(
        &[r"!param J", r"J_0(x)=1", r"\htmlData{sym=bessel-j}{J_0}(x)=1"],
        r##"
symbols
  #0 J param declared(0) uses=0
  #1 J_{0} free undeclared uses=1
  #2 x free undeclared uses=2
  #3 J builtin(bessel-j) meaning(2) uses=1
rows
  0 decl param #0
  1 math ((* J_{0} (paren x)) = 1)
  2 math ((J :order 0 x) = 1)
readings
  r1:0..6 weak-builtin "\\(J_{0}·(…)\\) (product; not Bessel J)"
    switch "read as Bessel J" r1:0..3="\\htmlData{sym=bessel-j}{J_0}"
    switch "read \\(J_{0}\\) as a function: adds the row function \\(J_{0}(x)\\)" +function "J_{0}(x)"
diagnostics
  warning r0:0..1 unused "\\(J\\) is declared but not used."
    fix "remove this row" -row0
"##,
    );
    case(
        &[r"!param mass", r"mass x''(t)+k x(t)=0"],
        r##"
symbols
  #0 mass param declared(0) uses=1
  #1 t independent inferred(derivative) uses=2
  #2 x function/1 inferred(derivative) uses=2
  #3 k free undeclared uses=1
rows
  0 decl param #0
  1 math (((* mass (d^2 x t)) + (* k (x t))) = 0)
readings
  r1:5..8 derivative "\\(x\\) · a function of \\(t\\) · inferred"
    switch "\\(x^{\\prime\\prime}\\) is a name: adds the row var \\(x^{\\prime\\prime}\\)" +var "x^{\\prime\\prime}"
diagnostics
"##,
    );
    case(
        &[r"!param mass, m, a, s", r"mass+m+a+s=1"],
        r##"
symbols
  #0 mass param declared(0) uses=1
  #1 m param declared(0) uses=1
  #2 a param declared(0) uses=1
  #3 s param declared(0) uses=1
rows
  0 decl param #0,#1,#2,#3
  1 math ((mass + m + a + s) = 1)
readings
diagnostics
  error r0:0..4 name-collision "\\(mass\\) also reads as \\(m·a·s·s\\) from declared names; rename one of them."
    fix "go to the declaration of \\(m\\)" jump r0:6..7
    fix "go to the declaration of \\(a\\)" jump r0:9..10
    fix "go to the declaration of \\(s\\)" jump r0:12..13
"##,
    );
}

/// Group 3: scope. Declarations bind rows above them; Σ's index is local; a recursive `let` is rejected with
/// its fixes; a name declared twice names both rows.
#[test]
fn group_3_scope() {
    case(
        &[r"mass a=F", r"", r"", r"", r"!param mass"],
        r##"
symbols
  #0 mass param declared(4) uses=1
  #1 a free undeclared uses=1
  #2 F free undeclared uses=1
rows
  0 math ((* mass a) = F)
  1 empty
  2 empty
  3 empty
  4 decl param #0
readings
diagnostics
"##,
    );
    case(
        &[r"!param k > 0", r"\sum_{k=0}^n k^2=k"],
        r##"
symbols
  #0 k param declared(0) guards(>0) uses=1
  #1 n free undeclared uses=1
  #2 k local local(1) uses=1
rows
  0 decl param #0
  1 math ((sum k#2 :from 0 :to n (^ k#2 2)) = k)
readings
diagnostics
  warning r1:6..7 bound-and-free "\\(k\\) is bound here and is also a name elsewhere in the problem."
    fix "rename the bound \\(k\\) to \\(j\\)" r1:6..7="j" r1:13..14="j"
"##,
    );
    case(
        &[r"!let f(x) = f(x-1)+1", r"f(3)=y"],
        r##"
symbols
  #0 f let/1 declared(0) uses=2
  #1 x local local(0) uses=1
  #2 y free undeclared uses=1
rows
  0 decl let #0 = ((f (x#1 - 1)) + 1)
  1 math ((f 3) = y)
readings
diagnostics
  error r0:0..1 recursive-let "The value of \\(f\\) refers to \\(f\\); a let is a known definition, not an equation."
    fix "declare function \\(f(x)\\) and write an equation row" +function "f(x)" +math "f(x) = f(x-1)+1" -row0
    fix "declare sequence \\(f(n)\\) and write an equation row" +sequence "f(n)" +math "f(x) = f(x-1)+1" -row0
"##,
    );
    case(
        &[r"!param k", r"!var k", r"k=1"],
        r##"
symbols
  #0 k param declared(0) uses=1
rows
  0 decl param #0
  1 decl var
  2 math (k = 1)
readings
diagnostics
  error r1:0..1 redeclared "\\(k\\) is declared in rows 1 and 2."
    fix "go to the first declaration" jump r0:0..1
"##,
    );
}

/// Group 4: superscripts and inference. Lₙ^{(α)} is a parameter; J_ν′(x) is a derivative; f²(x) asks;
/// x′ = x cos θ − y sin θ is a derivative in t with the switch to the name x′; a_n and b_n are names without
/// `sequence` declarations and terms with them.
#[test]
fn group_4_superscripts_and_inference() {
    case(
        &[r"\htmlData{sym=laguerre-l}{L_n^{(\alpha)}}(x)=0"],
        r##"
symbols
  #0 L builtin(laguerre-l) meaning(0) uses=1
  #1 n free undeclared uses=1
  #2 \alpha free undeclared uses=1
  #3 x free undeclared uses=1
rows
  0 math ((L :degree n :parameter \alpha x) = 0)
readings
  r0:31..39 parameter-slot "\\((\\alpha)\\) · a parameter, not a derivative"
diagnostics
"##,
    );
    case(
        &[r"L_n^{(\alpha)}(x)=0"],
        r##"
symbols
  #0 L_{n} free undeclared uses=1
  #1 \alpha free undeclared uses=1
  #2 x free undeclared uses=1
rows
  0 math ((* (^ L_{n} (paren \alpha)) (paren x)) = 0)
readings
  r0:0..17 weak-builtin "\\(L_{n}·(…)\\) (product; not Laguerre L)"
    switch "read as Laguerre L" r0:0..14="\\htmlData{sym=laguerre-l}{L_n^{(\\alpha)}}"
    switch "read \\(L_{n}\\) as a function: adds the row function \\(L_{n}(x)\\)" +function "L_{n}(x)"
diagnostics
"##,
    );
    case(
        &[r"\htmlData{sym=bessel-j}{J_\nu}'(x)=0"],
        r##"
symbols
  #0 J builtin(bessel-j) meaning(0) uses=1
  #1 \nu free undeclared uses=1
  #2 x free undeclared uses=1
rows
  0 math ((d^1 J :order \nu x) = 0)
readings
diagnostics
"##,
    );
    case(
        &[r"J_\nu'(x)=0"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=1
  #1 J_{\nu} function/1 inferred(derivative) uses=1
rows
  0 math ((d^1 J_{\nu} x) = 0)
readings
  r0:0..6 derivative "\\(J_{\\nu}\\) · a function of \\(x\\) · inferred"
    switch "a function of \\(t\\): adds the row function \\(J_{\\nu}(t)\\)" +function "J_{\\nu}(t)"
    switch "\\(J_{\\nu}^{\\prime}\\) is a name: adds the row var \\(J_{\\nu}^{\\prime}\\)" +var "J_{\\nu}^{\\prime}"
    switch "the derivative of Bessel J" r0:0..6="\\htmlData{sym=bessel-j}{J_{\\nu}}'"
diagnostics
"##,
    );
    case(
        &[r"!function f(x)", r"f^2(x)=1"],
        r##"
symbols
  #0 f function/1 declared(0) target uses=1
  #1 x independent declared(0) uses=1
rows
  0 decl function #0
  1 math ((^ (f x) 2) = 1)
readings
diagnostics
  error r1:0..3 function-power "A power on the function \\(f\\) reads two ways."
    fix "\\((f(x))^{2}\\), a power" r1:0..6="\\left(f(x)\\right)^{2}"
    fix "\\(f(f(x))\\), a composition" r1:0..6="f\\left(f(x)\\right)"
"##,
    );
    // A power after the brackets is on the value and reads one way: f(t)² is (f(t))² (seam 1, 4c-2).
    case(
        &[r"!function f(x)", r"f(t)^2=1"],
        r##"
symbols
  #0 f function/1 declared(0) target uses=1
  #1 x independent declared(0) uses=0
  #2 t free undeclared uses=1
rows
  0 decl function #0
  1 math ((^ (f t) 2) = 1)
readings
diagnostics
"##,
    );
    case(
        &[r"x'=x\cos\theta-y\sin\theta"],
        r##"
symbols
  #0 t independent inferred(derivative) uses=0
  #1 x function/1 inferred(derivative) uses=2
  #2 \cos builtin(cos) builtin uses=1
  #3 \theta free undeclared uses=2
  #4 y free undeclared uses=1
  #5 \sin builtin(sin) builtin uses=1
rows
  0 math ((d^1 x) = ((* x (\cos \theta)) - (* y (\sin \theta))))
readings
  r0:0..2 derivative "\\(x\\) · a function of \\(t\\) · default"
    switch "\\(x^{\\prime}\\) is a name: adds the row var \\(x^{\\prime}\\)" +var "x^{\\prime}"
diagnostics
"##,
    );
    case(
        &[r"a_n=2b_n", r"b_n=a_n+1"],
        r##"
symbols
  #0 a_{n} free undeclared uses=2
  #1 b_{n} free undeclared uses=2
rows
  0 math (a_{n} = (* 2 b_{n}))
  1 math (b_{n} = (a_{n} + 1))
readings
  r0:0..3 indexed-name "\\(a_n\\) · one name"
    switch "make \\(a\\) a sequence: adds the row sequence \\(a(n)\\)" +sequence "a(n)"
  r0:5..8 indexed-name "\\(b_n\\) · one name"
    switch "make \\(b\\) a sequence: adds the row sequence \\(b(n)\\)" +sequence "b(n)"
  r1:0..3 indexed-name "\\(b_n\\) · one name"
    switch "make \\(b\\) a sequence: adds the row sequence \\(b(n)\\)" +sequence "b(n)"
  r1:4..7 indexed-name "\\(a_n\\) · one name"
    switch "make \\(a\\) a sequence: adds the row sequence \\(a(n)\\)" +sequence "a(n)"
diagnostics
"##,
    );
    case(
        &[r"!sequence a(n)", r"!sequence b(n)", r"a_n=2b_n", r"b_n=a_n+1"],
        r##"
symbols
  #0 a sequence declared(0) target uses=2
  #1 b sequence declared(1) target uses=2
  #2 n index declared(0) uses=4
rows
  0 decl sequence #0
  1 decl sequence #1
  2 math ((entry a n) = (* 2 (entry b n)))
  3 math ((entry b n) = ((entry a n) + 1))
readings
diagnostics
  hint r2:0..3 no-initial-values "\\(a\\) has no initial values, so the answer will contain free constants."
  hint r2:5..8 no-initial-values "\\(b\\) has no initial values, so the answer will contain free constants."
"##,
    );
}

/// Group 5: Phase 3 forms. A declared matrix's entries, with the comma fix for A_{ij}; the delay equation and
/// its history; a bare D^α asks for its convention, and the written conventions bind.
#[test]
fn group_5_phase_3_forms() {
    case(
        &[r"!matrix A \in \mathbb{R}^{2\times 2}", r"A_{i,j}=1", r"A_{ij}=1"],
        r##"
symbols
  #0 A matrix declared(0) target uses=2
  #1 i free undeclared uses=2
  #2 j free undeclared uses=2
rows
  0 decl matrix #0
  1 math ((entry A i j) = 1)
  2 math ((entry A i j) = 1)
readings
diagnostics
  error r2:3..5 matrix-index-comma "A matrix's indices are separated by a comma."
    fix "write \\(i,j\\)" r2:3..5="i,j"
"##,
    );
    case(
        &[
            r"!function y(t)",
            r"!param \tau > 0",
            r"y'(t)=-2y(t-\tau)",
            r"\forall t\in[-\tau,0]: y(t)=1",
        ],
        r##"
symbols
  #0 y function/1 declared(0) target uses=3
  #1 \tau param declared(1) guards(>0) uses=2
  #2 t independent declared(0) uses=2
  #3 t local local(3) uses=2
rows
  0 decl function #0
  1 decl param #1
  2 math ((d^1 y t) = (- (* 2 (y (t - \tau)))))
  3 math (forall t#3 :if (t#3 \in (interval [(- \tau), 0])) ((y t#3) = 1))
readings
diagnostics
"##,
    );
    case(
        &[r"D^{\alpha} y(t)=1"],
        r##"
symbols
  #0 \alpha free undeclared uses=1
  #1 y free undeclared uses=1
  #2 t free undeclared uses=1
rows
  0 math ((fracderiv unknown :order \alpha (* y (paren t))) = 1)
readings
  r0:11..15 letter-before-brackets "\\(y·(…)\\) (product)"
    switch "read \\(y\\) as a function: adds the row function \\(y(t)\\)" +function "y(t)"
diagnostics
  error r0:0..10 fractional-convention "A fractional derivative needs its convention: Caputo or Riemann–Liouville."
    fix "Caputo, from 0" r0:0..10="{}_{0}^{C}D_{t}^{\\alpha}"
    fix "Riemann–Liouville, from 0" r0:0..10="{}_{0}^{\\mathrm{RL}}D_{t}^{\\alpha}"
"##,
    );
    case(
        &[r"{}_{0}^{C}D_{t}^{\alpha} y(t)=1"],
        r##"
symbols
  #0 \alpha free undeclared uses=1
  #1 y free undeclared uses=1
  #2 t free undeclared uses=2
rows
  0 math ((fracderiv caputo :order \alpha :from 0 :in t (* y (paren t))) = 1)
readings
  r0:25..29 letter-before-brackets "\\(y·(…)\\) (product)"
    switch "read \\(y\\) as a function: adds the row function \\(y(t)\\)" +function "y(t)"
diagnostics
"##,
    );
}

/// Group 6: `where`. Conditions bind like math rows, a chain of relations lowers to one condition per relation,
/// and a guard against a name is rejected with the fix that moves it into `where`.
#[test]
fn group_6_where() {
    case(
        &[r"!param a, b, c where a<c, b<c", r"a+b+c=1"],
        r##"
symbols
  #0 a param declared(0) uses=2
  #1 b param declared(0) uses=2
  #2 c param declared(0) uses=3
rows
  0 decl param #0,#1,#2 where (a < c), (b < c)
  1 math ((a + b + c) = 1)
readings
diagnostics
"##,
    );
    case(
        &[r"!param a, b where 0<a<b", r"a+b=1"],
        r##"
symbols
  #0 a param declared(0) uses=2
  #1 b param declared(0) uses=2
rows
  0 decl param #0,#1 where (0 < a), (a < b)
  1 math ((a + b) = 1)
readings
diagnostics
"##,
    );
    case(
        &[r"!param a, b < c", r"!param c", r"a+b+c=1"],
        r##"
symbols
  #0 a param declared(0) uses=1
  #1 b param declared(0) uses=1
  #2 c param declared(1) uses=2
rows
  0 decl param #0,#1
  1 decl param #2
  2 math ((a + b + c) = 1)
readings
diagnostics
  error r0:5..8 guard-not-constant "A guard compares with a constant; a relation between names goes in where."
    fix "move into where" r0:5..8="" r0w:0..0="a<c,b<c"
"##,
    );
}

/// Group 8: meanings and angles (spec §15) at reading level, each input a problem of its own. e is Euler's
/// number on a chip; one e set to the elementary charge gives the two-meanings hint; I₀(…) undeclared is a product;
/// a k set to Boltzmann's constant offers k_B; c is a plain name; ° multiplies by π/180 wherever it is written; a
/// bare number in sin is in radians on a chip; and the degree rules fire on x²°, 1/2°, (arcsin x)° and sin(x + 5°).
#[test]
fn group_8_meanings_and_angles() {
    case(
        &[r"F r^2=k e^2"],
        r##"
symbols
  #0 F free undeclared uses=1
  #1 r free undeclared uses=1
  #2 k free undeclared uses=1
  #3 \mathrm{e} constant(euler-e) default(default-meaning) uses=1
rows
  0 math ((* F (^ r 2)) = (* k (^ \mathrm{e} 2)))
readings
  r0:0..3 adjacent-letters "\\(F·r\\) (product)"
    switch "make \\(Fr\\) one name: adds the row var \\(Fr\\)" +var "Fr"
  r0:6..9 adjacent-letters "\\(k·e\\) (product)"
    switch "make \\(ke\\) one name: adds the row var \\(ke\\)" +var "ke"
  r0:8..9 default-meaning "\\(e\\) · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:8..9="\\htmlData{sym=elementary-charge}{e}"
    switch "the elementary charge (every \\(e\\) in the problem)" +constant "e" meaning "elementary-charge"
    switch "a plain name (this occurrence)" r0:8..9="\\htmlData{sym=name}{e}"
diagnostics
"##,
    );
    case(
        &[
            r"!param I_0, k, T > 0",
            r"I=I_0(e^{\htmlData{sym=elementary-charge}{e}V/(kT)}-1)",
        ],
        r##"
symbols
  #0 I_{0} param declared(0) guards(>0) uses=1
  #1 k param declared(0) guards(>0) uses=1
  #2 T param declared(0) guards(>0) uses=1
  #3 I free undeclared uses=1
  #4 \mathrm{e} constant(euler-e) default(default-meaning) uses=1
  #5 e constant(elementary-charge) meaning(1) uses=1
  #6 V free undeclared uses=1
rows
  0 decl param #0,#1,#2
  1 math (I = (* I_{0} (paren ((^ \mathrm{e} ((* e V) / (paren (* k T)))) - 1))))
readings
  r1:6..7 default-meaning "\\(e\\) · Euler's number · default"
    switch "the elementary charge (this occurrence)" r1:6..7="\\htmlData{sym=elementary-charge}{e}"
    switch "the elementary charge (every \\(e\\) in the problem)" +constant "e" meaning "elementary-charge"
    switch "a plain name (this occurrence)" r1:6..7="\\htmlData{sym=name}{e}"
diagnostics
  hint r1:9..44 two-meanings "\\(e\\) has two meanings in this problem (row 2)."
"##,
    );
    case(
        &[r"I=I_0(e^{\htmlData{sym=elementary-charge}{e}V/(kT)}-1)"],
        r##"
symbols
  #0 I free undeclared uses=1
  #1 I_{0} free undeclared uses=1
  #2 \mathrm{e} constant(euler-e) default(default-meaning) uses=1
  #3 e constant(elementary-charge) meaning(0) uses=1
  #4 V free undeclared uses=1
  #5 k free undeclared uses=1
  #6 T free undeclared uses=1
rows
  0 math (I = (* I_{0} (paren ((^ \mathrm{e} ((* e V) / (paren (* k T)))) - 1))))
readings
  r0:2..54 weak-builtin "\\(I_{0}·(…)\\) (product; not modified Bessel I)"
    switch "read as modified Bessel I" r0:2..5="\\htmlData{sym=bessel-i}{I_0}"
    switch "read \\(I_{0}\\) as a function: adds the row function \\(I_{0}(x)\\)" +function "I_{0}(x)"
  r0:6..7 default-meaning "\\(e\\) · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:6..7="\\htmlData{sym=elementary-charge}{e}"
    switch "the elementary charge (every \\(e\\) in the problem)" +constant "e" meaning "elementary-charge"
    switch "a plain name (this occurrence)" r0:6..7="\\htmlData{sym=name}{e}"
  r0:47..49 adjacent-letters "\\(k·T\\) (product)"
    switch "make \\(kT\\) one name: adds the row var \\(kT\\)" +var "kT"
diagnostics
  hint r0:9..44 two-meanings "\\(e\\) has two meanings in this problem (row 1)."
"##,
    );
    case(
        &[r"\frac{1}{2}kx^2=\frac{1}{2}\htmlData{sym=boltzmann}{k}T"],
        r##"
symbols
  #0 k free undeclared uses=1
  #1 x free undeclared uses=1
  #2 k_{\mathrm{B}} constant(boltzmann) meaning(0) uses=1
  #3 T free undeclared uses=1
rows
  0 math ((* (frac 1 2) k (^ x 2)) = (* (frac 1 2) k_{\mathrm{B}} T))
readings
  r0:11..13 adjacent-letters "\\(k·x\\) (product)"
    switch "make \\(kx\\) one name: adds the row var \\(kx\\)" +var "kx"
diagnostics
  hint r0:27..54 two-meanings "\\(k\\) has two meanings in this problem (row 1)."
    fix "write it as \\(k_{\\mathrm{B}}\\)" r0:27..54="\\htmlData{sym=boltzmann}{k_{\\mathrm{B}}}"
"##,
    );
    case(
        &[r"E=mc^2"],
        r##"
symbols
  #0 E free undeclared uses=1
  #1 m free undeclared uses=1
  #2 c free undeclared uses=1
rows
  0 math (E = (* m (^ c 2)))
readings
  r0:2..4 adjacent-letters "\\(m·c\\) (product)"
    switch "make \\(mc\\) one name: adds the row var \\(mc\\)" +var "mc"
diagnostics
"##,
    );
    case(
        &[r"\log x=2"],
        r##"
symbols
  #0 \log builtin(log) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((\log x) = 2)
readings
  r0:0..4 default-meaning "\\(\\log\\) · natural logarithm · default"
    switch "\\(\\log_{10}\\), log base 10" r0:0..4="\\log_{10}"
diagnostics
"##,
    );
    case(
        &[r"\log_{10} x=2"],
        r##"
symbols
  #0 \log builtin(log) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((\log :base 10 x) = 2)
readings
diagnostics
"##,
    );
    case(
        &[r"\lg x=2"],
        r##"
symbols
  #0 \lg builtin(lg) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((\lg x) = 2)
readings
diagnostics
"##,
    );
    case(
        &[r"\operatorname{lb} x=3"],
        r##"
symbols
  #0 \operatorname{lb} builtin(lb) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((\operatorname{lb} x) = 3)
readings
diagnostics
"##,
    );
    case(
        &[r"\sin 30^{\circ}+\cos(\pi/3)=1"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 \cos builtin(cos) builtin uses=1
  #2 \pi constant(pi) default(default-meaning) uses=1
rows
  0 math (((\sin (dms 30 _ _)) + (\cos (\pi / 3))) = 1)
readings
  r0:21..24 default-meaning "\\(\\pi\\) · pi · default"
    switch "a plain name (this occurrence)" r0:21..24="\\htmlData{sym=name}{\\pi}"
diagnostics
"##,
    );
    case(
        &[r"\sin((x+5)^{\circ})=\frac{1}{2}"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((\sin (deg (paren (x + 5)))) = (frac 1 2))
readings
diagnostics
"##,
    );
    case(
        &[r"(2x+10)^{\circ}+(3x-20)^{\circ}=180^{\circ}"],
        r##"
symbols
  #0 x free undeclared uses=2
rows
  0 math (((deg (paren ((* 2 x) + 10))) + (deg (paren ((* 3 x) - 20)))) = (dms 180 _ _))
readings
diagnostics
"##,
    );
    case(
        &[r"\sin(x+5^{\circ})=\frac{1}{2}"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((\sin (x + (dms 5 _ _))) = (frac 1 2))
readings
diagnostics
  hint r0:5..16 partial-degrees "° applies only to \\(5\\) here, so \\(x\\) is in radians."
    fix "\\((x+5)°\\)" r0:5..5="(" r0:7..16="5" r0:16..16=")^{\\circ}"
"##,
    );
    case(
        &[r"\sin\theta=\frac{1}{2}", r"0^{\circ}\le\theta<360^{\circ}"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 \theta free undeclared uses=2
rows
  0 math ((\sin \theta) = (frac 1 2))
  1 math ((dms 0 _ _) \le \theta < (dms 360 _ _))
readings
diagnostics
"##,
    );
    case(
        &[r"\sin\theta=\frac{1}{3}", r"0^{\circ}\le\theta\le 90^{\circ}"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 \theta free undeclared uses=2
rows
  0 math ((\sin \theta) = (frac 1 3))
  1 math ((dms 0 _ _) \le \theta \le (dms 90 _ _))
readings
diagnostics
"##,
    );
    case(
        &[r"x^2^{\circ}=1"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((deg (^ x 2)) = 1)
readings
diagnostics
  error r0:0..11 degree-on-power "° on a power reads two ways."
    fix "\\((x^2)°\\): the power in degrees" r0:0..0="(" r0:3..3=")"
    fix "\\(x^{2°}\\): the exponent in degrees" r0:0..11="x^{2^{\\circ}}"
"##,
    );
    case(
        &[r"1/2^{\circ}=y"],
        r##"
symbols
  #0 y free undeclared uses=1
rows
  0 math ((1 / (dms 2 _ _)) = y)
readings
diagnostics
  hint r0:0..11 slash-degree "° applies only to \\(2\\) here."
    fix "\\((1/2)°\\)" r0:0..0="(" r0:2..11="2)^{\\circ}"
    fix "keep \\(1/(2°)\\)" r0:2..2="(" r0:11..11=")"
"##,
    );
    case(
        &[r"(\arcsin x)^{\circ}=1"],
        r##"
symbols
  #0 \arcsin builtin(arcsin) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((deg (paren (\arcsin x))) = 1)
readings
diagnostics
  hint r0:0..19 degree-on-inverse "arcsin already gives radians; ° multiplies by π/180 again."
    fix "remove the °" r0:11..19=""
"##,
    );
    case(
        &[r"30^{\circ}15'=a", r"-30^{\circ}15'=b"],
        r##"
symbols
  #0 a free undeclared uses=1
  #1 b free undeclared uses=1
rows
  0 math ((dms 30 15 _) = a)
  1 math ((- (dms 30 15 _)) = b)
readings
diagnostics
"##,
    );
}

/// Unit tokens bind as reserved, uninterpreted nodes, and a declaration's unit annotation is kept (part 4a); until the
/// units wave reads them, each is an error whose fix removes it, as is an uncertainty token with its operand (W0B-1
/// WIRING1: a unit is never dropped silently). Plain brackets are not units.
#[test]
fn units_wait_for_the_units_wave() {
    case(
        &[
            r"!param m [\htmlData{unit=kg}{\mathrm{kg}}] > 0",
            r"m=3\htmlData{unit=kg}{\mathrm{kg}}",
            r"y=150\htmlData{unc=std}{\pm}1",
            r"x\in\left\lbrack 0,m\right\rbrack",
        ],
        r##"
symbols
  #0 m param declared(0) guards(>0) uses=2
  #1 y free undeclared uses=1
  #2 x free undeclared uses=1
rows
  0 decl param #0
  1 math (m = (* 3 (unit kg)))
  2 math (y = (150 \htmlData{unc=std}{\pm} 1))
  3 math (x \in (interval [0, m]))
readings
diagnostics
  error r0:2..35 units-not-yet "Units are read from the units wave (U1) on; remove the unit to solve now."
    fix "remove the unit annotation" r0:2..35=""
  error r1:3..34 units-not-yet "Units are read from the units wave (U1) on; remove the unit to solve now."
    fix "remove the unit" r1:3..34=""
  error r2:5..29 units-not-yet "Uncertainties are read from the units wave (U1) on; remove it to solve now."
    fix "remove the uncertainty" r2:5..29=""
"##,
    );
}

/// Spec §15's defaults at reading level: e, i, π and a plain log, each on a dashed chip with its switches; an
/// upright e or i is an explicit meaning.
#[test]
fn default_meanings() {
    case(
        &[r"F r^2=k e^2", r"\log x=2", r"\mathrm{e}^{\mathrm{i}\pi}=-1"],
        r##"
symbols
  #0 F free undeclared uses=1
  #1 r free undeclared uses=1
  #2 k free undeclared uses=1
  #3 \mathrm{e} constant(euler-e) default(default-meaning) uses=2
  #4 \log builtin(log) builtin uses=1
  #5 x free undeclared uses=1
  #6 \mathrm{i} constant(imaginary-i) meaning(2) uses=1
  #7 \pi constant(pi) default(default-meaning) uses=1
rows
  0 math ((* F (^ r 2)) = (* k (^ \mathrm{e} 2)))
  1 math ((\log x) = 2)
  2 math ((^ \mathrm{e} (* \mathrm{i} \pi)) = (- 1))
readings
  r0:0..3 adjacent-letters "\\(F·r\\) (product)"
    switch "make \\(Fr\\) one name: adds the row var \\(Fr\\)" +var "Fr"
  r0:6..9 adjacent-letters "\\(k·e\\) (product)"
    switch "make \\(ke\\) one name: adds the row var \\(ke\\)" +var "ke"
  r0:8..9 default-meaning "\\(e\\) · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:8..9="\\htmlData{sym=elementary-charge}{e}"
    switch "the elementary charge (every \\(e\\) in the problem)" +constant "e" meaning "elementary-charge"
    switch "a plain name (this occurrence)" r0:8..9="\\htmlData{sym=name}{e}"
  r1:0..4 default-meaning "\\(\\log\\) · natural logarithm · default"
    switch "\\(\\log_{10}\\), log base 10" r1:0..4="\\log_{10}"
  r2:22..25 default-meaning "\\(\\pi\\) · pi · default"
    switch "a plain name (this occurrence)" r2:22..25="\\htmlData{sym=name}{\\pi}"
diagnostics
"##,
    );
}

/// ∫ … d⟨x⟩, lim, ∀ and ∏ bind their variables locally.
#[test]
fn local_variables() {
    case(
        &[
            r"\int_0^1 t^2 dt+\lim_{h\to 0} h",
            r"\forall t\in[0,1]: t\ge 0",
            r"\prod_{j=1}^{3} j",
        ],
        r##"
symbols
  #0 t local local(0) uses=1
  #1 h local local(0) uses=1
  #2 t local local(1) uses=2
  #3 j local local(2) uses=1
rows
  0 math ((int t#0 :from 0 :to 1 (^ t#0 2)) + (lim h#1 :to 0 h#1))
  1 math (forall t#2 :if (t#2 \in (interval [0, 1])) (t#2 \ge 0))
  2 math (prod j#3 :from 1 :to 3 j#3)
readings
diagnostics
"##,
    );
}

/// `where` conditions lower to exactly what math rows give.
#[test]
fn where_lowers_like_math_rows() {
    let with_where = bind(&rows(&["!param a, b, c where a<c, 0<b<c"]));
    let as_rows = bind(&rows(&["!param a, b, c", "a<c", "0<b", "b<c"]));
    let BoundRow::Decl { conditions, .. } = &with_where.rows[0] else {
        panic!("a declaration row")
    };
    let math: Vec<_> = as_rows.rows[1..]
        .iter()
        .map(|r| match r {
            BoundRow::Math(e) => e.clone(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(conditions, &math);
}

/// Targets are the declared `var`, `function`, `sequence`, `matrix` and `field` names; undeclared names are free,
/// for Equation's own pick, and a declared function's variables are neither; errors block, warnings do not.
#[test]
fn targets_free_names_and_blocking() {
    let b = bind(&rows(&[
        "!var x",
        "!param p",
        "!function y(t)",
        "!sequence F(n)",
        "!index k",
        "!let c = 2",
        "x+p+y(t)+F_k+c+z=0",
    ]));
    let names = |ids: Vec<_>| {
        ids.into_iter()
            .map(|id| b.symbol(id).display.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(b.targets()), ["x", "y", "F"]);
    // t is `function y(t)`'s variable and n `sequence F(n)`'s index: neither is a free name (part 4b-2a).
    assert_eq!(names(b.free_names()), ["z"]);
    assert!(!b.blocked(), "{}", dump(&b));
    assert!(bind(&rows(&["\\operatorname{foo}(x)"])).blocked());
    assert!(
        !bind(&rows(&["!param q", "x=1"])).blocked(),
        "an unused declaration only warns"
    );
}
