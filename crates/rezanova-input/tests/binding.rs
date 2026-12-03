//! The binder (part 4b-1) on spec §12's groups 1, 2, 3 and 6 at reading level, the units spec's tokens, and the
//! binder's own rules. Each case pins the dump of the bound problem: its symbols with kinds, origins, targets, guards
//! and uses; the bound rows; the readings with their switches; and the diagnostics with their fixes. Every case is
//! also checked by [`common::check_bound`]: ranges lie inside their rows, and every fix and switch, applied, gives rows
//! that read and bind with fewer occurrences of its rule.

mod common;

use common::{check_bound, rows};
use rezanova_input::bind::dump::dump;
use rezanova_input::bind::{BoundRow, bind};

fn case(spec: &[&str], want: &str) {
    let input = rows(spec);
    let bound = bind(&input);
    assert_eq!(dump(&bound), want.trim_start(), "{spec:?}");
    check_bound(&input, &bound);
}

/// Group 1: the handoff's measured table. Sequences, derivatives and differentials wait for part 4b-2 and say so;
/// weak built-ins typed by hand are products with a switch, and from a template they are the function.
#[test]
fn group_1_the_measured_table() {
    case(
        &[r"x_1+x_2=3", r"x_{1,2}=0", r"\alpha_1+1=3"],
        r##"
symbols
  #0 x_{1} free undeclared uses=1
  #1 x_{2} free undeclared uses=1
  #2 x_{1,2} free undeclared uses=1
  #3 \alpha_{1} free undeclared uses=1
rows
  0 math ((x_{1} + x_{2}) = 3)
  1 math (x_{1,2} = 0)
  2 math ((\alpha_{1} + 1) = 3)
readings
diagnostics
"##,
    );
    case(
        &[r"v_{max}", r"T_{\text{room}}", r"v_{\mathrm{max}}"],
        r##"
symbols
  #0 v_{max} free undeclared uses=1
  #1 T_{\text{room}} free undeclared uses=1
  #2 v_{\mathrm{max}} free undeclared uses=1
rows
  0 math v_{max}
  1 math T_{\text{room}}
  2 math v_{\mathrm{max}}
readings
  r0:0..7 subscript-label "v_max · one name"
    switch "split into m·a·x" r0:3..6="m\\cdot a\\cdot x"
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
        &[r"a_{n+1}=2a_n", r"F_{n+1}=F_n+F_{n-1}", r"\sum_{k=0}^n a_k"],
        r##"
symbols
  #0 a_{n} free undeclared uses=1
  #1 F_{n} free undeclared uses=1
  #2 n free undeclared uses=1
  #3 k local local(2) uses=0
rows
  0 math (pending = (* 2 a_{n}))
  1 math (pending = (F_{n} + pending))
  2 math (sum k#3 :from 0 :to n pending)
readings
  r0:9..12 indexed-name "a_n · one name"
    switch "make a a sequence: adds `sequence a(n)`" +sequence "a(n)"
  r1:8..11 indexed-name "F_n · one name"
    switch "make F a sequence: adds `sequence F(n)`" +sequence "F(n)"
diagnostics
  error r0:3..6 read-in-4b-2 "An operation in a subscript (a sequence): read by part 4b-2."
  error r1:3..6 read-in-4b-2 "An operation in a subscript (a sequence): read by part 4b-2."
  error r1:15..18 read-in-4b-2 "An operation in a subscript (a sequence): read by part 4b-2."
  error r2:13..16 read-in-4b-2 "A local index in a subscript (a sequence term): read by part 4b-2."
"##,
    );
    case(
        &[r"Heat=2", r"\mathrm{Heat}=2", r"\Delta t=2"],
        r##"
symbols
  #0 H free undeclared uses=1
  #1 \mathrm{e} constant(euler-e) default(default-meaning) uses=1
  #2 a free undeclared uses=1
  #3 t free undeclared uses=2
  #4 \mathrm{Heat} free undeclared uses=1
  #5 \Delta free undeclared uses=1
rows
  0 math ((* H \mathrm{e} a t) = 2)
  1 math (\mathrm{Heat} = 2)
  2 math ((* \Delta t) = 2)
readings
  r0:0..4 adjacent-letters "H·e·a·t (product)"
    switch "make Heat one name: adds `var Heat`" +var "Heat"
  r0:1..2 default-meaning "e · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:1..2="\\htmlData{sym=elementary-charge}{e}"
    switch "a plain name (this occurrence)" r0:1..2="\\htmlData{sym=name}{e}"
  r1:0..13 upright-word "\\mathrm{Heat} · one name"
  r2:0..8 adjacent-letters "\\Delta·t (product)"
    switch "treat \\Delta t as one variable: adds `var \\Delta t`" +var "\\Delta t"
diagnostics
"##,
    );
    case(
        &[r"M(a^2+b^2)", r"f(x)=x^2"],
        r##"
symbols
  #0 M free undeclared uses=1
  #1 a free undeclared uses=1
  #2 b free undeclared uses=1
  #3 f free undeclared uses=1
  #4 x free undeclared uses=2
rows
  0 math (* M (paren ((^ a 2) + (^ b 2))))
  1 math ((* f (paren x)) = (^ x 2))
readings
  r0:0..10 letter-before-brackets "M·(…) (product)"
    switch "read M as a function: adds `function M(x)`" +function "M(x)"
  r1:0..4 letter-before-brackets "f·(…) (product)"
    switch "read f as a function: adds `function f(x)`" +function "f(x)"
diagnostics
"##,
    );
    case(
        &[r"W_0(x)=1", r"W_{-1}(x)=1", r"J_\nu(x)=0"],
        r##"
symbols
  #0 W_{0} free undeclared uses=1
  #1 x free undeclared uses=3
  #2 W_{-1} free undeclared uses=1
  #3 J_{\nu} free undeclared uses=1
rows
  0 math ((* W_{0} (paren x)) = 1)
  1 math ((* W_{-1} (paren x)) = 1)
  2 math ((* J_{\nu} (paren x)) = 0)
readings
  r0:0..6 weak-builtin "W_{0}·(…) (product; not Lambert W)"
    switch "read as Lambert W" r0:0..3="\\htmlData{sym=lambert-w}{W_0}"
    switch "read W_{0} as a function: adds `function W_{0}(x)`" +function "W_{0}(x)"
  r1:0..9 weak-builtin "W_{-1}·(…) (product; not Lambert W)"
    switch "read as Lambert W" r1:0..6="\\htmlData{sym=lambert-w}{W_{-1}}"
    switch "read W_{-1} as a function: adds `function W_{-1}(x)`" +function "W_{-1}(x)"
  r2:0..8 weak-builtin "J_{\\nu}·(…) (product; not Bessel J)"
    switch "read as Bessel J" r2:0..5="\\htmlData{sym=bessel-j}{J_\\nu}"
    switch "read J_{\\nu} as a function: adds `function J_{\\nu}(x)`" +function "J_{\\nu}(x)"
diagnostics
"##,
    );
    case(
        &[
            r"\htmlData{sym=lambert-w}{W_0}(x)=1",
            r"\htmlData{sym=bessel-j}{J_\nu}(x)=0",
        ],
        r##"
symbols
  #0 W builtin(lambert-w) meaning(0) uses=1
  #1 x free undeclared uses=2
  #2 J builtin(bessel-j) meaning(1) uses=1
  #3 \nu free undeclared uses=1
rows
  0 math ((W :branch 0 x) = 1)
  1 math ((J :order \nu x) = 0)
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
        &[
            r"\frac{dy}{dx}=y",
            r"\frac{\mathrm{d}}{\mathrm{d}x}(x^2)=2",
            r"\frac{\partial u}{\partial x}=0",
            r"M dx+N dy=0",
            r"y'=y",
            r"\int x dx",
        ],
        r##"
symbols
  #0 y free undeclared uses=2
  #1 x free undeclared uses=1
  #2 x local local(5) uses=1
rows
  0 math (pending = y)
  1 math ((* pending (paren (^ x 2))) = 2)
  2 math (pending = 0)
  3 math ((pending + pending) = 0)
  4 math (pending = y)
  5 math (int x#2 x#2)
readings
diagnostics
  error r0:0..13 read-in-4b-2 "A derivative (dy/dx, ∂u/∂x): read by part 4b-2."
  error r1:0..30 read-in-4b-2 "A derivative (dy/dx, ∂u/∂x): read by part 4b-2."
  error r2:0..29 read-in-4b-2 "A derivative (dy/dx, ∂u/∂x): read by part 4b-2."
  error r3:2..3 read-in-4b-2 "Differentials (dx, ∂): read by part 4b-2."
  error r3:7..8 read-in-4b-2 "Differentials (dx, ∂): read by part 4b-2."
  error r4:0..2 read-in-4b-2 "Primes (derivatives): read by part 4b-2."
"##,
    );
}

/// Group 2: shadowing. A declared W₀ is a plain product; an undeclared J₀(x) beside a declared J keeps its
/// switch; a declared multi-letter name is found inside a juxtaposition; a name that splits into declared names is
/// an error.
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
  r1:0..6 weak-builtin "J_{0}·(…) (product; not Bessel J)"
    switch "read as Bessel J" r1:0..3="\\htmlData{sym=bessel-j}{J_0}"
    switch "read J_{0} as a function: adds `function J_{0}(x)`" +function "J_{0}(x)"
diagnostics
  warning r0:0..1 unused "J is declared but not used."
    fix "remove this row" -row0
"##,
    );
    case(
        &[r"!param mass", r"mass x''(t)+k x(t)=0"],
        r##"
symbols
  #0 mass param declared(0) uses=1
  #1 k free undeclared uses=1
  #2 x free undeclared uses=1
  #3 t free undeclared uses=1
rows
  0 decl param #0
  1 math (((* mass pending) + (* k x (paren t))) = 0)
readings
  r1:12..15 adjacent-letters "k·x (product)"
    switch "make kx one name: adds `var kx`" +var "kx"
  r1:14..18 letter-before-brackets "x·(…) (product)"
    switch "read x as a function: adds `function x(t)`" +function "x(t)"
diagnostics
  error r1:5..11 read-in-4b-2 "Primes (derivatives): read by part 4b-2."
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
  error r0:0..4 name-collision "mass also reads as m·a·s·s from declared names; rename one of them."
    fix "go to the declaration of m" jump r0:6..7
    fix "go to the declaration of a" jump r0:9..10
    fix "go to the declaration of s" jump r0:12..13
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
  error r0:0..1 recursive-let "The value of f refers to f; a let is a known definition, not an equation."
    fix "declare `function f(x)` and write an equation row" +function "f(x)" +math "f(x) = f(x-1)+1" -row0
    fix "declare `sequence f(n)` and write an equation row" +sequence "f(n)" +math "f(x) = f(x-1)+1" -row0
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
  error r1:0..1 redeclared "k is declared in rows 1 and 2."
    fix "go to the first declaration" jump r0:0..1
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

/// Unit tokens bind as reserved, uninterpreted nodes; a declaration's unit annotation is kept by part 4a.
#[test]
fn units_stay_uninterpreted() {
    case(
        &[
            r"!param m [\htmlData{unit=kg}{\mathrm{kg}}] > 0",
            r"m=3\htmlData{unit=kg}{\mathrm{kg}}",
        ],
        r##"
symbols
  #0 m param declared(0) guards(>0) uses=1
rows
  0 decl param #0
  1 math (m = (* 3 (unit kg)))
readings
diagnostics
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
  r0:0..3 adjacent-letters "F·r (product)"
    switch "make Fr one name: adds `var Fr`" +var "Fr"
  r0:6..9 adjacent-letters "k·e (product)"
    switch "make ke one name: adds `var ke`" +var "ke"
  r0:8..9 default-meaning "e · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:8..9="\\htmlData{sym=elementary-charge}{e}"
    switch "a plain name (this occurrence)" r0:8..9="\\htmlData{sym=name}{e}"
  r1:0..4 default-meaning "log · natural logarithm · default"
    switch "log base 10" r1:0..4="\\log_{10}"
  r2:22..25 default-meaning "\\pi · pi · default"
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

/// Strong built-ins apply to brackets or to one following item; an unknown operator name, a function without
/// its argument, and a superscript on a function (part 4b-2's) are diagnosed.
#[test]
fn built_in_functions() {
    case(
        &[
            r"\sin x+\cos(y)+\Gamma(z)+{}_2F_1(a,b;c;w)",
            r"\operatorname{foo}(x)",
            r"\sin",
            r"\sin^2 x",
        ],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=2
  #1 x free undeclared uses=3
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
  1 math (* pending (paren x))
  2 math pending
  3 math (* pending x)
readings
diagnostics
  error r1:0..18 unknown-function "foo is not a known function."
  error r2:0..4 missing-argument "This function has no argument."
  error r3:0..6 read-in-4b-2 "A superscript or subscript on a function (sin², f^{(k)}): read by part 4b-2."
"##,
    );
}

/// A declared function is applied, with its arity checked.
#[test]
fn declared_functions() {
    case(
        &[r"!function g(x, y)", r"g(1,2)=0", r"g(1)=0", r"g=1", r"g'(x)"],
        r##"
symbols
  #0 g function/2 declared(0) target uses=3
  #1 x free undeclared uses=1
rows
  0 decl function #0
  1 math ((g 1 2) = 0)
  2 math ((g 1) = 0)
  3 math (pending = 1)
  4 math (* pending (paren x))
readings
diagnostics
  error r2:0..4 wrong-arity "This function takes 2 argument(s); 1 given."
  error r3:0..1 missing-argument "This function is written without its arguments."
  error r4:0..2 read-in-4b-2 "Primes on a function: read by part 4b-2."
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
  0 math (x \in pending)
  1 math (x \in (restrict \mathbb{R} > 0))
  2 math (x \in (interval (0, 1]))
  3 math (y \in \mathbb{N}_{0})
readings
diagnostics
  error r0:4..14 bare-naturals "A bare ℕ is ambiguous: ℕ₀ (from 0) or ℕ≥1 (from 1)."
    fix "write \\mathbb{N}_{0}" r0:4..14="\\mathbb{N}_{0}"
    fix "write \\mathbb{N}_{\\ge 1}" r0:4..14="\\mathbb{N}_{\\ge 1}"
"##,
    );
}

/// An unused name is removed from its list, or its row removed when it is the only name.
#[test]
fn unused_declarations() {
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
  warning r0:3..4 unused "q is declared but not used."
    fix "remove q" r0:1..4=""
  warning r1:0..1 unused "c is declared but not used."
    fix "remove this row" -row1
"##,
    );
}

/// Declaring e or π hides the constant, with a warning.
#[test]
fn shadowed_constants() {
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
  warning r0:0..1 shadowing "e hides Euler's number e in every row."
  warning r0:3..6 shadowing "\\pi hides π in every row."
"##,
    );
}

/// Adjacent letters that split into declared names in two ways: one fix per reading.
#[test]
fn ambiguous_split() {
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
  error r1:0..3 ambiguous-split "abc splits into declared names in two ways."
    fix "read as a·bc" r1:1..1="\\cdot "
    fix "read as ab·c" r1:2..2="\\cdot "
  warning r0:0..2 unused "ab is declared but not used."
    fix "remove ab" r0:0..4=""
"##,
    );
}

/// An italic multi-letter subscript whose letters are declared asks: a label or a product.
#[test]
fn ambiguous_subscript() {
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
  error r1:3..6 ambiguous-subscript "v_max could be a label or a product of declared names."
    fix "a label: v_{max}" r1:3..6="\\mathrm{max}"
    fix "split into m·a·x" r1:3..6="m\\cdot a\\cdot x"
"##,
    );
}

/// `@name` and meanings stored in tokens are explicit.
#[test]
fn inline_names_and_meanings() {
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
"##,
    );
}

/// Differentials: one d⟨x⟩ is a product (a coefficient d), two different ones are a differential form, and
/// a fraction over d⟨x⟩ is a derivative; forms and derivatives are part 4b-2's. A declared d is a name.
#[test]
fn differentials() {
    case(
        &[r"a x^4+b x^3+c x^2+d x+e=0", r"M dx+N dy=0", r"\frac{d}{dx}(5x)=5"],
        r##"
symbols
  #0 a free undeclared uses=1
  #1 x free undeclared uses=5
  #2 b free undeclared uses=1
  #3 c free undeclared uses=1
  #4 d free undeclared uses=1
  #5 \mathrm{e} constant(euler-e) default(default-meaning) uses=1
rows
  0 math (((* a (^ x 4)) + (* b (^ x 3)) + (* c (^ x 2)) + (* d x) + \mathrm{e}) = 0)
  1 math ((pending + pending) = 0)
  2 math ((* pending (paren (* 5 x))) = 5)
readings
  r0:0..3 adjacent-letters "a·x (product)"
    switch "make ax one name: adds `var ax`" +var "ax"
  r0:6..9 adjacent-letters "b·x (product)"
    switch "make bx one name: adds `var bx`" +var "bx"
  r0:12..15 adjacent-letters "c·x (product)"
    switch "make cx one name: adds `var cx`" +var "cx"
  r0:18..21 adjacent-letters "d·x (product)"
    switch "make dx one name: adds `var dx`" +var "dx"
  r0:22..23 default-meaning "e · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:22..23="\\htmlData{sym=elementary-charge}{e}"
    switch "a plain name (this occurrence)" r0:22..23="\\htmlData{sym=name}{e}"
diagnostics
  error r1:2..3 read-in-4b-2 "Differentials (dx, ∂): read by part 4b-2."
  error r1:7..8 read-in-4b-2 "Differentials (dx, ∂): read by part 4b-2."
  error r2:0..12 read-in-4b-2 "A derivative (dy/dx, ∂u/∂x): read by part 4b-2."
"##,
    );
    case(
        &[r"!var d", r"\frac{dy}{dx}=1", r"M dx+N dy=0"],
        r##"
symbols
  #0 d var declared(0) target uses=4
  #1 y free undeclared uses=2
  #2 x free undeclared uses=2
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
  r0:5..8 default-meaning "\\pi · pi · default"
    switch "a plain name (this occurrence)" r0:5..8="{\\htmlData{sym=name}{\\pi}}"
  r0:11..12 default-meaning "e · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:11..12="{\\htmlData{sym=elementary-charge}{e}}"
    switch "a plain name (this occurrence)" r0:11..12="{\\htmlData{sym=name}{e}}"
  r0:19..22 default-meaning "\\pi · pi · default"
    switch "a plain name (this occurrence)" r0:19..22="\\htmlData{sym=name}{\\pi}"
  r0:30..33 default-meaning "\\pi · pi · default"
    switch "a plain name (this occurrence)" r0:30..33="{\\htmlData{sym=name}{\\pi}}"
diagnostics
"##,
    );
}

/// max, min, gcd and lcm take any number of arguments; a sign subscript is a label (F₊, s_±).
#[test]
fn variadic_and_sign_subscripts() {
    case(
        &[r"\max(x,0)+\gcd(a,b,c)=\min(1,2)", r"F_{+}=s_{\pm}"],
        r##"
symbols
  #0 \max builtin(max) builtin uses=1
  #1 x free undeclared uses=1
  #2 \gcd builtin(gcd) builtin uses=1
  #3 a free undeclared uses=1
  #4 b free undeclared uses=1
  #5 c free undeclared uses=1
  #6 \min builtin(min) builtin uses=1
  #7 F_{+} free undeclared uses=1
  #8 s_{\pm} free undeclared uses=1
rows
  0 math (((\max x 0) + (\gcd a b c)) = (\min 1 2))
  1 math (F_{+} = s_{\pm})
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
/// for Equation's own pick; errors block, warnings do not.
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
    assert_eq!(names(b.free_names()), ["t", "z"]);
    assert!(!b.blocked(), "{}", dump(&b));
    assert!(bind(&rows(&["\\operatorname{foo}(x)"])).blocked());
    assert!(
        !bind(&rows(&["!param q", "x=1"])).blocked(),
        "an unused declaration only warns"
    );
}
