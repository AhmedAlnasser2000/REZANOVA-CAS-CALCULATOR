//! The binder's rules, each firing once and staying quiet once (the page features plan's checker groups 2 to 4, and
//! the binder's own): built-ins and declared functions, number sets, names, derivatives, notation that reads two
//! ways, sequences, signature matching and brace-less arguments. Pinned and checked as in `binding.rs`.

mod common;

use common::case;

/// Strong built-ins apply to brackets or to what follows (sin 2x is sin(2x)); sin² x is (sin x)²; sin⁻¹ is
/// arcsin on a chip; an unknown operator name, a function without its argument, and a subscript a function has no
/// slot for are diagnosed; sin x y reads two ways.
#[test]
fn built_in_functions() {
    case(
        &[
            r"\sin x+\cos(y)+\Gamma(z)+{}_2F_1(a,b;c;w)",
            r"\operatorname{foo}(x)",
            r"\sin",
        ],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=2
  #1 x free undeclared uses=2
  #2 \cos builtin(cos) builtin uses=1
  #3 y free undeclared uses=1
  #4 \Gamma builtin(gamma) builtin uses=1
  #5 z free undeclared uses=1
  #6 F builtin(hypergeometric) builtin uses=1
  #7 a free undeclared uses=1
  #8 b free undeclared uses=1
  #9 c free undeclared uses=1
  #10 w free undeclared uses=1
rows
  0 math ((\sin x) + (\cos y) + (\Gamma z) + (F :count 2 :count 1 ((a , b) ; c ; w)))
  1 math (* invalid (paren x))
  2 math invalid
readings
diagnostics
  error r1:0..18 unknown-function "foo is not a known function."
  error r2:0..4 missing-argument "This function has no argument."
"##,
    );
    case(
        &[r"\sin^2 x+\sin 2x=1"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=2
  #1 x free undeclared uses=2
rows
  0 math (((^ (\sin x) 2) + (\sin (* 2 x))) = 1)
readings
diagnostics
"##,
    );
    // A power on the argument's brackets is on the function's value: sin(x)² is (sin x)², as sin² x is (seam 1, 4c-2).
    case(
        &[r"\sin(x)^2-5\sin(x)+\ln(b)^{2}=\sin^{-1}(y)^3"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=3
  #1 x free undeclared uses=2
  #2 \ln builtin(ln) builtin uses=1
  #3 b free undeclared uses=1
  #4 y free undeclared uses=1
  #5 \arcsin builtin(arcsin) builtin uses=1
rows
  0 math (((^ (\sin x) 2) - (* 5 (\sin x)) + (^ (\ln b) 2)) = (^ (\arcsin y) 3))
readings
  r0:30..39 inverse-function "\\(\\sin^{-1}\\) · inverse sine · default"
    switch "\\(1/\\sin\\), a reciprocal" r0:30..42="\\frac{1}{\\sin(y)}"
diagnostics
"##,
    );
    case(
        &[r"\sin^{-1}(x)=\arcsin(y)"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 x free undeclared uses=1
  #2 \arcsin builtin(arcsin) builtin uses=2
  #3 y free undeclared uses=1
rows
  0 math ((\arcsin x) = (\arcsin y))
readings
  r0:0..9 inverse-function "\\(\\sin^{-1}\\) · inverse sine · default"
    switch "\\(1/\\sin\\), a reciprocal" r0:0..12="\\frac{1}{\\sin(x)}"
diagnostics
"##,
    );
    case(
        &[r"\sin x y=1"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 x free undeclared uses=1
  #2 y free undeclared uses=1
rows
  0 math ((* (\sin x) y) = 1)
readings
diagnostics
  error r0:0..8 two-readings "A function without brackets before several letters reads two ways."
    fix "\\(\\sin(x)\\)·…" r0:5..5="(" r0:6..6=")"
    fix "\\(\\sin(x y)\\)" r0:5..5="(" r0:8..8=")"
"##,
    );
    case(
        &[r"\sin_2(x)=1"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((\sin x) = 1)
readings
diagnostics
  error r0:5..6 no-such-slot "\\(\\sin\\) has no subscript here."
"##,
    );
    case(
        &[r"\max(x,0)+\gcd(a,b,c)=\min(1,2)"],
        r##"
symbols
  #0 \max builtin(max) builtin uses=1
  #1 x free undeclared uses=1
  #2 \gcd builtin(gcd) builtin uses=1
  #3 a free undeclared uses=1
  #4 b free undeclared uses=1
  #5 c free undeclared uses=1
  #6 \min builtin(min) builtin uses=1
rows
  0 math (((\max x 0) + (\gcd a b c)) = (\min 1 2))
readings
diagnostics
"##,
    );
    case(
        &[r"F_{+}=s_{\pm}"],
        r##"
symbols
  #0 F_{+} free undeclared uses=1
  #1 s_{\pm} free undeclared uses=1
rows
  0 math (F_{+} = s_{\pm})
readings
diagnostics
"##,
    );
}

/// A declared function is applied with its arity checked; written alone it is an error, unless its derivative
/// appears (y in y″ + y = 0 is the function); f′ and f^{(3)} are derivatives.
#[test]
fn declared_functions() {
    case(
        &[r"!function g(x, y)", r"g(1,2)=0", r"g(1)=0"],
        r##"
symbols
  #0 g function/2 declared(0) target uses=2
  #1 x independent declared(0) uses=0
  #2 y independent declared(0) uses=0
rows
  0 decl function #0
  1 math ((g 1 2) = 0)
  2 math ((g 1) = 0)
readings
diagnostics
  error r2:0..4 wrong-arity "This function takes 2 argument(s); 1 given."
    fix "go to the declaration" jump r0:0..1
"##,
    );
    case(
        &[r"!function g(x)", r"g=1"],
        r##"
symbols
  #0 g function/1 declared(0) target uses=1
  #1 x independent declared(0) uses=0
rows
  0 decl function #0
  1 math (invalid = 1)
readings
diagnostics
  error r1:0..1 missing-argument "This function is written without its arguments."
    fix "add the argument: \\(g(x)\\)" r1:1..1="(x)"
"##,
    );
    case(
        &[r"!function f(x)", r"f'(x)+f^{(3)}(x)=f"],
        r##"
symbols
  #0 f function/1 declared(0) target uses=3
  #1 x independent declared(0) uses=2
rows
  0 decl function #0
  1 math (((d^1 f x) + (d^3 f x)) = f)
readings
diagnostics
"##,
    );
    case(
        &[r"y''+y=0"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=0
  #1 y function/1 inferred(derivative) uses=2
rows
  0 math (((d^2 y) + y) = 0)
readings
  r0:0..3 derivative "\\(y\\) · a function of \\(x\\) · default"
    switch "a function of \\(t\\): adds the row function \\(y(t)\\)" +function "y(t)"
    switch "\\(y^{\\prime\\prime}\\) is a name: adds the row var \\(y^{\\prime\\prime}\\)" +var "y^{\\prime\\prime}"
diagnostics
"##,
    );
}

/// Number sets: a bare ℕ is never stored (two fixes), ℝ restricted by a bound, and intervals after ∈.
#[test]
fn number_sets() {
    case(
        &[
            r"x\in\mathbb{N}",
            r"x\in\mathbb{R}_{>0}",
            r"x\in(0,1]",
            r"y\in\mathbb{N}_0",
        ],
        r##"
symbols
  #0 x free undeclared uses=3
  #1 \mathbb{R} constant(reals) builtin uses=1
  #2 y free undeclared uses=1
  #3 \mathbb{N}_{0} constant(naturals-0) builtin uses=1
rows
  0 math (x \in invalid)
  1 math (x \in (restrict \mathbb{R} > 0))
  2 math (x \in (interval (0, 1]))
  3 math (y \in \mathbb{N}_{0})
readings
diagnostics
  error r0:4..14 bare-naturals "A bare ℕ is ambiguous: ℕ₀ (from 0) or ℕ≥1 (from 1)."
    fix "write \\(\\mathbb{N}_{0}\\)" r0:4..14="\\mathbb{N}_{0}"
    fix "write \\(\\mathbb{N}_{\\ge 1}\\)" r0:4..14="\\mathbb{N}_{\\ge 1}"
"##,
    );
}

/// Unused declarations, shadowed constants, ambiguous splits and subscripts, and explicit names.
#[test]
fn name_rules() {
    case(
        &[r"!param p, q", r"!let c = 2", r"p=1"],
        r##"
symbols
  #0 p param declared(0) uses=1
  #1 q param declared(0) uses=0
  #2 c let/0 declared(1) uses=0
rows
  0 decl param #0,#1
  1 decl let #2 = 2
  2 math (p = 1)
readings
diagnostics
  warning r0:3..4 unused "\\(q\\) is declared but not used."
    fix "remove \\(q\\)" r0:1..4=""
  warning r1:0..1 unused "\\(c\\) is declared but not used."
    fix "remove this row" -row1
"##,
    );
    case(
        &[r"!var e, \pi", r"e+\pi=0"],
        r##"
symbols
  #0 e var declared(0) target uses=1
  #1 \pi var declared(0) target uses=1
rows
  0 decl var #0,#1
  1 math ((e + \pi) = 0)
readings
diagnostics
  warning r0:0..1 shadowing "\\(e\\) hides Euler's number \\(e\\) in every row."
  warning r0:3..6 shadowing "\\(\\pi\\) hides \\(\\pi\\) in every row."
"##,
    );
    case(
        &[r"!param ab, bc", r"abc=1"],
        r##"
symbols
  #0 ab param declared(0) uses=0
  #1 bc param declared(0) uses=1
  #2 a free undeclared uses=1
rows
  0 decl param #0,#1
  1 math ((* a bc) = 1)
readings
diagnostics
  error r1:0..3 ambiguous-split "\\(abc\\) splits into declared names in two ways."
    fix "read as \\(a·bc\\)" r1:1..1="\\cdot "
    fix "read as \\(ab·c\\)" r1:2..2="\\cdot "
  warning r0:0..2 unused "\\(ab\\) is declared but not used."
    fix "remove \\(ab\\)" r0:0..4=""
"##,
    );
    case(
        &[r"!param m, a, x", r"v_{max}=m a x"],
        r##"
symbols
  #0 m param declared(0) uses=1
  #1 a param declared(0) uses=1
  #2 x param declared(0) uses=1
  #3 v_{max} free undeclared uses=1
rows
  0 decl param #0,#1,#2
  1 math (v_{max} = (* m a x))
readings
diagnostics
  error r1:3..6 ambiguous-subscript "\\(v_max\\) could be a label or a product of declared names."
    fix "a label: \\(v_{max}\\)" r1:3..6="\\mathrm{max}"
    fix "split into \\(m·a·x\\)" r1:3..6="m\\cdot a\\cdot x"
"##,
    );
    case(
        &[r"!param mass", r"@mass\,g=\htmlData{sym=boltzmann}{k}T"],
        r##"
symbols
  #0 mass param declared(0) uses=1
  #1 g free undeclared uses=1
  #2 k_{\mathrm{B}} constant(boltzmann) meaning(1) uses=1
  #3 T free undeclared uses=1
rows
  0 decl param #0
  1 math ((* mass g) = (* k_{\mathrm{B}} T))
readings
diagnostics
  hint r1:5..7 formatting-only "Formatting only, ignored when reading: a thin space."
    fix "remove them" r1:5..7=" "
"##,
    );
}

/// Derivatives: dy/dx with d used elsewhere asks; orders must add up; a differential form's every term has a
/// differential; primes on a declared variable are an error; dots are derivatives in t; ∂_x, ∂Ω, ∇², and primes on
/// brackets.
#[test]
fn derivative_rules() {
    case(
        &[r"\frac{dy}{dx}=d+1"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=1
  #1 y function/1 inferred(derivative) uses=1
  #2 d free undeclared uses=3
rows
  0 math ((frac (* d y) (* d x)) = (d + 1))
readings
diagnostics
  error r0:0..13 leibniz-ambiguous "d is used elsewhere in this problem, so this could be a derivative or a product."
    fix "a derivative: write an upright d" r0:6..7="\\mathrm{d}" r0:10..11="\\mathrm{d}"
    fix "a product: \\(d\\cdot y\\) over \\(d\\cdot x\\)" r0:7..7="\\cdot " r0:11..11="\\cdot "
"##,
    );
    case(
        &[r"\frac{dy}{dx}=1"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=1
  #1 y function/1 inferred(derivative) uses=1
rows
  0 math ((diff [x^1] y) = 1)
readings
  r0:0..13 leibniz "\\(dy/dx\\) · a derivative · default"
    switch "\\((d\\cdot y)/(d\\cdot x)\\), a product" r0:7..7="\\cdot " r0:11..11="\\cdot "
diagnostics
"##,
    );
    case(
        &[r"\frac{\partial^2u}{\partial x}=0"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=1
  #1 u function/1 inferred(derivative) uses=1
rows
  0 math ((diff [x^1] u) = 0)
readings
diagnostics
  error r0:6..16 derivative-order "The derivative's order above is 2, but the variables below add up to 1."
    fix "make the order 1" r0:6..16="\\partial "
"##,
    );
    case(
        &[r"\frac{\partial^2u}{\partial x\partial y}=0"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=1
  #1 y independent inferred(derivative) uses=1
  #2 u function/2 inferred(derivative) uses=1
rows
  0 math ((diff [x^1 y^1] u) = 0)
readings
diagnostics
"##,
    );
    case(
        &[r"y dx-x dy+1=0"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=2
  #1 y independent inferred(derivative) uses=2
rows
  0 math (((* y (dx x)) - (* x (dx y)) + 1) = 0)
readings
  r0:2..4 differential-form "d⟨x⟩ · a differential form · default"
    switch "d is a coefficient: adds the row param \\(d\\)" +param "d"
diagnostics
  error r0:10..11 differential-form-shape "In a differential form every term ends with a differential d⟨x⟩."
    fix "d is a coefficient: adds the row param \\(d\\)" +param "d"
"##,
    );
    case(
        &[r"y dx-x dy=0"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=2
  #1 y independent inferred(derivative) uses=2
rows
  0 math (((* y (dx x)) - (* x (dx y))) = 0)
readings
  r0:2..4 differential-form "d⟨x⟩ · a differential form · default"
    switch "d is a coefficient: adds the row param \\(d\\)" +param "d"
diagnostics
"##,
    );
    case(
        &[r"a x^4+b x^3+c x^2+d x+e=0"],
        r##"
symbols
  #0 a free undeclared uses=1
  #1 x free undeclared uses=4
  #2 b free undeclared uses=1
  #3 c free undeclared uses=1
  #4 d free undeclared uses=1
  #5 \mathrm{e} constant(euler-e) default(default-meaning) uses=1
rows
  0 math (((* a (^ x 4)) + (* b (^ x 3)) + (* c (^ x 2)) + (* d x) + \mathrm{e}) = 0)
readings
  r0:0..3 adjacent-letters "\\(a·x\\) (product)"
    switch "make \\(ax\\) one name: adds the row var \\(ax\\)" +var "ax"
  r0:6..9 adjacent-letters "\\(b·x\\) (product)"
    switch "make \\(bx\\) one name: adds the row var \\(bx\\)" +var "bx"
  r0:12..15 adjacent-letters "\\(c·x\\) (product)"
    switch "make \\(cx\\) one name: adds the row var \\(cx\\)" +var "cx"
  r0:18..21 adjacent-letters "\\(d·x\\) (product)"
    switch "make \\(dx\\) one name: adds the row var \\(dx\\)" +var "dx"
  r0:22..23 default-meaning "\\(e\\) · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:22..23="\\htmlData{sym=elementary-charge}{e}"
    switch "the elementary charge (every \\(e\\) in the problem)" +constant "e" meaning "elementary-charge"
    switch "a plain name (this occurrence)" r0:22..23="\\htmlData{sym=name}{e}"
diagnostics
"##,
    );
    case(
        &[r"!var d", r"\frac{dy}{dx}=1", r"M dx+N dy=0"],
        r##"
symbols
  #0 d var declared(0) target uses=4
  #1 x independent inferred(derivative) uses=2
  #2 y function/1 inferred(derivative) uses=2
  #3 M free undeclared uses=1
  #4 N free undeclared uses=1
rows
  0 decl var #0
  1 math ((frac (* d y) (* d x)) = 1)
  2 math (((* M d x) + (* N d y)) = 0)
readings
diagnostics
"##,
    );
    case(
        &[r"!var x", r"x'=1"],
        r##"
symbols
  #0 x var declared(0) target uses=1
rows
  0 decl var #0
  1 math (invalid = 1)
readings
diagnostics
  error r1:0..2 prime-on-variable "\\(x\\) is declared as a variable; primes and dots mean derivatives of functions."
    fix "\\(x^{\\prime}\\) is a name: adds the row var \\(x^{\\prime}\\)" +var "x^{\\prime}"
    fix "make \\(x\\) a function of \\(t\\): adds the row function \\(x(t)\\)" +function "x(t)" -row0
"##,
    );
    case(
        &[r"!function x(t)", r"x'=1"],
        r##"
symbols
  #0 x function/1 declared(0) target uses=1
  #1 t independent declared(0) uses=0
rows
  0 decl function #0
  1 math ((d^1 x) = 1)
readings
diagnostics
"##,
    );
    case(
        &[r"\ddot{x}=-x"],
        r##"
symbols
  #0 t independent inferred(derivative) uses=0
  #1 x function/1 inferred(derivative) uses=2
rows
  0 math ((d^2 x) = (- x))
readings
  r0:0..8 derivative "\\(x\\) · a function of \\(t\\) · default"
diagnostics
"##,
    );
    case(
        &[
            r"\partial_x u+\partial_{y}^{2} u=0",
            r"\partial\Omega=0",
            r"\nabla^2 u=0",
        ],
        r##"
symbols
  #0 x independent inferred(derivative) uses=1
  #1 y independent inferred(derivative) uses=1
  #2 u function/2 inferred(derivative) uses=3
  #3 \partial \Omega free undeclared uses=1
rows
  0 math (((diff [x^1] u) + (diff [y^2] u)) = 0)
  1 math (\partial \Omega = 0)
  2 math ((nabla^2 u) = 0)
readings
  r1:0..14 boundary "\\(\\partial \\Omega\\) · a boundary (one name)"
diagnostics
"##,
    );
    case(
        &[r"(x^2+1)'=2x"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=2
rows
  0 math ((diff [x^1] (paren ((^ x 2) + 1))) = (* 2 x))
readings
  r0:0..8 derivative "(…)′ · a derivative in \\(x\\) · default"
diagnostics
"##,
    );
    case(
        &[r"(x+1)_n=1"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((paren (x + 1)) = 1)
readings
diagnostics
  error r0:6..7 no-such-slot "Brackets take no subscript."
"##,
    );
}

/// Notation that reads two ways (checker group 2): 1/2x and 2^3^2 in pasted LaTeX, each with both fixes; the
/// bracketed forms are quiet.
#[test]
fn two_reading_rules() {
    case(
        &[r"1/2x=1"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((1 / (* 2 x)) = 1)
readings
diagnostics
  error r0:0..4 slash-juxtaposition "A slash fraction followed by more items reads two ways."
    fix "\\((1/2)\\)·…" r0:0..0="(" r0:3..3=")"
    fix "\\(1/(2x)\\)" r0:2..2="(" r0:4..4=")"
"##,
    );
    case(
        &[r"1/(2x)=1"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((1 / (paren (* 2 x))) = 1)
readings
diagnostics
"##,
    );
    case(
        &[r"2^3^2=x"],
        r##"
symbols
rows
  0 unreadable
readings
diagnostics
  error r0:3..4 double-script "A power tower reads two ways."
    fix "\\(2^{(3^{2})}\\)" r0:1..5="^{3^{2}}"
    fix "\\((2^{3})^{2}\\)" r0:0..0="\\left(" r0:3..3="\\right)"
"##,
    );
    case(
        &[r"2^{3^2}=x"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((^ 2 (^ 3 2)) = x)
readings
diagnostics
"##,
    );
}

/// Sequences (checker group 4): a constant index below the index set, a bare use beside the indexed one, an
/// operation over a declared real index, and the no-initial-values hint (quiet once an initial value is written).
#[test]
fn sequence_rules() {
    case(
        &[r"!sequence F(n \in \mathbb{N}_0)", r"F_{-1}=1", r"F_{n+1}=F_n"],
        r##"
symbols
  #0 F sequence declared(0) target uses=3
  #1 n index(N0) declared(0) uses=2
rows
  0 decl sequence #0
  1 math ((entry F (- 1)) = 1)
  2 math ((entry F (n + 1)) = (entry F n))
readings
diagnostics
  error r1:0..6 initial-value-domain "\\(F\\) starts at 0, so it has no term at -1."
    fix "change the index set to ℤ" r0:0..21="F(n\\in \\mathbb{Z})"
    fix "remove this row" -row1
"##,
    );
    case(
        &[r"!sequence F(n \in \mathbb{Z})", r"F_{-1}=1", r"F_{n+1}=F_n"],
        r##"
symbols
  #0 F sequence declared(0) target uses=3
  #1 n index(Z) declared(0) uses=2
rows
  0 decl sequence #0
  1 math ((entry F (- 1)) = 1)
  2 math ((entry F (n + 1)) = (entry F n))
readings
diagnostics
"##,
    );
    case(
        &[r"a_{n+1}=2a_n", r"a=1"],
        r##"
symbols
  #0 n index inferred(sequence) uses=2
  #1 a sequence inferred(sequence) uses=3
rows
  0 math ((entry a (n + 1)) = (* 2 (entry a n)))
  1 math (a = 1)
readings
  r0:0..7 sequence "\\(a\\) · a sequence in \\(n\\) · inferred"
    switch "declare sequence \\(a(n)\\): adds the row sequence \\(a(n)\\)" +sequence "a(n)"
diagnostics
  error r1:0..1 sequence-conflict "\\(a\\) is a sequence, and is used here without an index."
    fix "go to \\(a\\) with its index" jump r0:0..7
  hint r0:0..7 no-initial-values "\\(a\\) has no initial values, so the answer will contain free constants."
"##,
    );
    case(
        &[r"!var n \in \mathbb{R}", r"a_{n+1}=2"],
        r##"
symbols
  #0 n var declared(0) target guards(in R) uses=1
rows
  0 decl var #0
  1 math (invalid = 2)
readings
diagnostics
  error r1:0..7 subscript-operation "\\(a\\) would be a sequence, but \\(n\\) is declared as something else."
    fix "declare sequence \\(a(n)\\): adds the row sequence \\(a(n)\\)" +sequence "a(n)"
"##,
    );
    case(
        &[r"F_{n+1}=2F_n", r"F_0=1"],
        r##"
symbols
  #0 n index inferred(sequence) uses=2
  #1 F sequence inferred(sequence) uses=3
rows
  0 math ((entry F (n + 1)) = (* 2 (entry F n)))
  1 math ((entry F 0) = 1)
readings
  r0:0..7 sequence "\\(F\\) · a sequence in \\(n\\) · inferred"
    switch "declare sequence \\(F(n)\\): adds the row sequence \\(F(n)\\)" +sequence "F(n)"
diagnostics
"##,
    );
}

/// Weak built-ins are offered only where their signature matches what is written: Hₙ(x) Hermite, Hₙ the
/// harmonic number, K(k) the elliptic integral, K_ν(x) Bessel's.
#[test]
fn signature_matching() {
    case(
        &[r"H_n(x)=1"],
        r##"
symbols
  #0 H_{n} free undeclared uses=1
  #1 x free undeclared uses=1
rows
  0 math ((* H_{n} (paren x)) = 1)
readings
  r0:0..6 weak-builtin "\\(H_{n}·(…)\\) (product; not Hermite H)"
    switch "read as Hermite H" r0:0..3="\\htmlData{sym=hermite-h}{H_n}"
    switch "read \\(H_{n}\\) as a function: adds the row function \\(H_{n}(x)\\)" +function "H_{n}(x)"
diagnostics
"##,
    );
    case(
        &[r"H_n=1"],
        r##"
symbols
  #0 H_{n} free undeclared uses=1
rows
  0 math (H_{n} = 1)
readings
  r0:0..3 indexed-name "\\(H_n\\) · one name"
    switch "make \\(H\\) a sequence: adds the row sequence \\(H(n)\\)" +sequence "H(n)"
    switch "read as the harmonic number" r0:0..3="\\htmlData{sym=harmonic}{H_n}"
diagnostics
"##,
    );
    case(
        &[r"K(k)=1"],
        r##"
symbols
  #0 K free undeclared uses=1
  #1 k free undeclared uses=1
rows
  0 math ((* K (paren k)) = 1)
readings
  r0:0..4 weak-builtin "\\(K·(…)\\) (product; not complete elliptic integral K)"
    switch "read as complete elliptic integral K" r0:0..1="\\htmlData{sym=elliptic-k}{K}"
    switch "read \\(K\\) as a function: adds the row function \\(K(k)\\)" +function "K(k)"
diagnostics
  warning r0:2..3 case-only "\\(K\\) and \\(k\\) differ only in case."
    fix "go to \\(K\\)" jump r0:0..1
"##,
    );
    case(
        &[r"K_\nu(x)=1"],
        r##"
symbols
  #0 K_{\nu} free undeclared uses=1
  #1 x free undeclared uses=1
rows
  0 math ((* K_{\nu} (paren x)) = 1)
readings
  r0:0..8 weak-builtin "\\(K_{\\nu}·(…)\\) (product; not modified Bessel K)"
    switch "read as modified Bessel K" r0:0..5="\\htmlData{sym=bessel-k}{K_\\nu}"
    switch "read \\(K_{\\nu}\\) as a function: adds the row function \\(K_{\\nu}(x)\\)" +function "K_{\\nu}(x)"
diagnostics
"##,
    );
}

/// A switch on a token that is a brace-less argument (`\sqrt\pi`, `x^e`, `\frac1\pi`) writes its replacement in
/// braces, so the row still reads; elsewhere it replaces the token alone.
#[test]
fn brace_less_arguments() {
    case(
        &[r"\sqrt\pi+x^e=\sqrt{\pi}+\frac1\pi"],
        r##"
symbols
  #0 \pi constant(pi) default(default-meaning) uses=3
  #1 x free undeclared uses=1
  #2 \mathrm{e} constant(euler-e) default(default-meaning) uses=1
rows
  0 math (((sqrt \pi) + (^ x \mathrm{e})) = ((sqrt \pi) + (frac 1 \pi)))
readings
  r0:5..8 default-meaning "\\(\\pi\\) · pi · default"
    switch "a plain name (this occurrence)" r0:5..8="{\\htmlData{sym=name}{\\pi}}"
  r0:11..12 default-meaning "\\(e\\) · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:11..12="{\\htmlData{sym=elementary-charge}{e}}"
    switch "the elementary charge (every \\(e\\) in the problem)" +constant "e" meaning "elementary-charge"
    switch "a plain name (this occurrence)" r0:11..12="{\\htmlData{sym=name}{e}}"
  r0:19..22 default-meaning "\\(\\pi\\) · pi · default"
    switch "a plain name (this occurrence)" r0:19..22="\\htmlData{sym=name}{\\pi}"
  r0:30..33 default-meaning "\\(\\pi\\) · pi · default"
    switch "a plain name (this occurrence)" r0:30..33="{\\htmlData{sym=name}{\\pi}}"
diagnostics
"##,
    );
}
