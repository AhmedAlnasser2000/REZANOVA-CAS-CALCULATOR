// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The problem checker's binder rules (part 4b-2b; the page features plan §1, groups 1, 3, 5 and 7) and the angle
//! rules of spec §15, each firing once and staying quiet once, and the forms part 4b-1 left pending. Pinned and
//! checked as in `binding.rs`.

mod common;

use common::case;

/// Angles (spec §15): the radians chip only on a bare number in a trigonometric argument; ° on a power, on part of a
/// sum in sin, after a slash and on an inverse trigonometric result, each firing once and staying quiet once.
#[test]
fn angle_rules() {
    case(
        &[r"\sin 30+\cos(45)+\tan(-60)=0"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 \cos builtin(cos) builtin uses=1
  #2 \tan builtin(tan) builtin uses=1
rows
  0 math (((\sin 30) + (\cos 45) + (\tan (- 60))) = 0)
readings
  r0:5..7 radians "\\(30\\) · radians · default"
    switch "make it \\(30°\\)" r0:5..7="30^{\\circ}"
  r0:13..15 radians "\\(45\\) · radians · default"
    switch "make it \\(45°\\)" r0:13..15="45^{\\circ}"
  r0:23..25 radians "\\(60\\) · radians · default"
    switch "make it \\(60°\\)" r0:23..25="60^{\\circ}"
diagnostics
"##,
    );
    case(
        &[r"\sin(2x)+\sin(\pi/6)+\sin 30^{\circ}=0"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=3
  #1 x free undeclared uses=1
  #2 \pi constant(pi) default(default-meaning) uses=1
rows
  0 math (((\sin (* 2 x)) + (\sin (\pi / 6)) + (\sin (dms 30 _ _))) = 0)
readings
  r0:14..17 default-meaning "\\(\\pi\\) · pi · default"
    switch "a plain name (this occurrence)" r0:14..17="\\htmlData{sym=name}{\\pi}"
diagnostics
"##,
    );
    case(
        &[r"(x+1)^2^{\circ}=1"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((deg (^ (paren (x + 1)) 2)) = 1)
readings
diagnostics
  error r0:0..15 degree-on-power "° on a power reads two ways."
    fix "\\(((x+1)^2)°\\): the power in degrees" r0:0..0="(" r0:7..7=")"
    fix "\\((x+1)^{2°}\\): the exponent in degrees" r0:0..15="(x+1)^{2^{\\circ}}"
"##,
    );
    case(
        &[r"(x^2)^{\circ}+x^{2^{\circ}}=1"],
        r##"
symbols
  #0 x free undeclared uses=2
rows
  0 math (((deg (paren (^ x 2))) + (^ x (dms 2 _ _))) = 1)
readings
diagnostics
"##,
    );
    case(
        &[r"\cos(\pi/6+2x^{\circ}-3)=0"],
        r##"
symbols
  #0 \cos builtin(cos) builtin uses=1
  #1 \pi constant(pi) default(default-meaning) uses=1
  #2 x free undeclared uses=1
rows
  0 math ((\cos ((\pi / 6) + (* 2 (deg x)) - 3)) = 0)
readings
  r0:5..8 default-meaning "\\(\\pi\\) · pi · default"
    switch "a plain name (this occurrence)" r0:5..8="\\htmlData{sym=name}{\\pi}"
diagnostics
  hint r0:5..23 partial-degrees "° applies only to \\(2x\\) here, so \\(\\pi/6\\) and \\(3\\) are in radians."
    fix "\\((\\pi/6+2x-3)°\\)" r0:5..5="(" r0:13..21="" r0:23..23=")^{\\circ}"
"##,
    );
    case(
        &[r"\sin(x^{\circ}+5^{\circ})=0"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((\sin ((deg x) + (dms 5 _ _))) = 0)
readings
diagnostics
"##,
    );
    case(
        &[r"a/x^{\circ}=1"],
        r##"
symbols
  #0 a free undeclared uses=1
  #1 x free undeclared uses=1
rows
  0 math ((a / (deg x)) = 1)
readings
diagnostics
  hint r0:0..11 slash-degree "° applies only to \\(x\\) here."
    fix "\\((a/x)°\\)" r0:0..0="(" r0:3..3=")"
    fix "keep \\(a/(x°)\\)" r0:2..2="(" r0:11..11=")"
"##,
    );
    case(
        &[r"\frac{1}{2}^{\circ}+1/(2^{\circ})=0"],
        r##"
symbols
rows
  0 math (((deg (frac 1 2)) + (1 / (paren (dms 2 _ _)))) = 0)
readings
diagnostics
"##,
    );
    case(
        &[r"(\sin^{-1} x)^{\circ}=1"],
        r##"
symbols
  #0 \sin builtin(sin) builtin uses=1
  #1 x free undeclared uses=1
  #2 \arcsin builtin(arcsin) builtin uses=1
rows
  0 math ((deg (paren (\arcsin x))) = 1)
readings
  r0:1..10 inverse-function "\\(\\sin^{-1}\\) · inverse sine · default"
    switch "\\(1/\\sin\\), a reciprocal" r0:1..12="\\frac{1}{\\sin x}"
diagnostics
  hint r0:0..21 degree-on-inverse "arcsin already gives radians; ° multiplies by π/180 again."
    fix "remove the °" r0:13..21=""
"##,
    );
    case(
        &[r"\arcsin(x^{\circ})=1"],
        r##"
symbols
  #0 \arcsin builtin(arcsin) builtin uses=1
  #1 x free undeclared uses=1
rows
  0 math ((\arcsin (deg x)) = 1)
readings
diagnostics
"##,
    );
}

/// The row's shape (checker group 1): a bracket never closed, an invisible closing fence, bars that pair two
/// ways, an empty slot, a missing term, a relation chain pointing both ways, and a comma between digits outside a list.
#[test]
fn structure_rules() {
    case(
        &[r"(x+1=3"],
        r##"
symbols
rows
  0 unreadable
readings
diagnostics
  error r0:0..1 unclosed "The bracket opened here is never closed."
    fix "close it at the end with \\()\\)" r0:6..6=")"
"##,
    );
    case(
        &[r"\left[x+1=3"],
        r##"
symbols
rows
  0 unreadable
readings
diagnostics
  error r0:0..5 unclosed "The bracket opened here is never closed."
    fix "close it at the end with \\(]\\)" r0:11..11="\\right]"
"##,
    );
    case(
        &[r"\left(x+1\right.=2"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((paren-null (x + 1)) = 2)
readings
diagnostics
  warning r0:9..16 invisible-fence "This bracket is closed by an invisible fence; probably not intended."
    fix "write \\()\\)" r0:9..16="\\right)"
"##,
    );
    case(
        &[r"\left\{x=1, y=2\right."],
        r##"
symbols
  #0 x free undeclared uses=1
  #1 y free undeclared uses=1
rows
  0 math (brace-null ((x = 1) , (y = 2)))
readings
diagnostics
"##,
    );
    case(
        &[r"|a|b|c|=1"],
        r##"
symbols
  #0 a free undeclared uses=1
  #1 b free undeclared uses=1
  #2 c free undeclared uses=1
rows
  0 math ((* (abs a) b (abs c)) = 1)
readings
diagnostics
  error r0:0..7 ambiguous-bars "Bars written as | read two ways here."
    fix "\\(|a|·b·|c|\\)" r0:0..1="\\lvert " r0:2..3="\\rvert " r0:4..5="\\lvert " r0:6..7="\\rvert "
    fix "\\(|a·|b|·c|\\)" r0:0..1="\\lvert " r0:2..3="\\lvert " r0:4..5="\\rvert " r0:6..7="\\rvert "
"##,
    );
    case(
        &[r"|a|+|b|=\lvert a\rvert b\lvert c\rvert", r"|a||b|=1"],
        r##"
symbols
  #0 a free undeclared uses=3
  #1 b free undeclared uses=3
  #2 c free undeclared uses=1
rows
  0 math (((abs a) + (abs b)) = (* (abs a) b (abs c)))
  1 math ((* (abs a) (abs b)) = 1)
readings
diagnostics
"##,
    );
    case(
        &[r"\placeholder{}+1=2"],
        r##"
symbols
rows
  0 math ((invalid + 1) = 2)
readings
diagnostics
  error r0:0..14 empty-slot "This slot is empty."
    fix "go to the slot" jump r0:0..14
"##,
    );
    case(
        &[r"\frac{}{2}=1"],
        r##"
symbols
rows
  0 unreadable
readings
diagnostics
  error r0:6..6 empty-slot "The numerator is empty."
    fix "go to the slot" jump r0:6..6
"##,
    );
    case(
        &[r"x+=3"],
        r##"
symbols
rows
  0 unreadable
readings
diagnostics
  error r0:2..3 dangling-operator "A term is missing: found \\(=\\)."
    fix "go to the gap" jump r0:2..2
"##,
    );
    case(
        &[r"1<x>2"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math (1 < x > 2)
readings
diagnostics
  warning r0:0..5 relation-both-ways "This chain of relations points both ways."
    fix "split into \\(1<x\\) and \\(x>2\\)" r0:0..5="1<x" +math "x>2"
"##,
    );
    case(
        &[r"1<x>2, y=1"],
        r##"
symbols
  #0 x free undeclared uses=1
  #1 y free undeclared uses=1
rows
  0 math ((1 < x > 2) , (y = 1))
readings
diagnostics
  warning r0:0..5 relation-both-ways "This chain of relations points both ways."
"##,
    );
    case(
        &[r"0<a<b"],
        r##"
symbols
  #0 a free undeclared uses=1
  #1 b free undeclared uses=1
rows
  0 math (0 < a < b)
readings
diagnostics
"##,
    );
    case(
        &[r"x<-2\cup x>2"],
        r##"
symbols
  #0 x free undeclared uses=2
rows
  0 math (x < ((- 2) \cup x) > 2)
readings
diagnostics
  warning r0:0..12 relation-both-ways "This chain of relations points both ways: ∪ joins sets and binds tighter than a relation."
    fix "write ∨ (or) for ∪" r0:4..9=" \\lor "
"##,
    );
    case(
        &[r"x=1,5"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((x = 1) , 5)
readings
diagnostics
  error r0:2..5 decimal-comma "\\(1,5\\) reads two ways: one number or two items."
    fix "\\(1.5\\), one number" r0:3..4="."
    fix "\\(1\\) and \\(5\\): two items" r0:3..4=", "
"##,
    );
    case(
        &[r"f(1,5)=2", r"y=1, 5", r"k=0,1,2"],
        r##"
symbols
  #0 f free undeclared uses=1
  #1 y free undeclared uses=1
  #2 k free undeclared uses=1
rows
  0 math ((* f (paren (1 , 5))) = 2)
  1 math ((y = 1) , 5)
  2 math ((k = 0) , 1 , 2)
readings
  r0:0..6 letter-before-brackets "\\(f·(…)\\) (product)"
    switch "read \\(f\\) as a function: adds the row function \\(f(x_{1},x_{2})\\)" +function "f(x_{1},x_{2})"
diagnostics
"##,
    );
}

/// Pasted LaTeX (checker group 7): an unknown command or environment, text outside a subscript (with ∨ for
/// "or"), and formatting-only commands, which a row of nothing else leaves blank.
#[test]
fn pasted_latex_rules() {
    case(
        &[r"\foo x=1"],
        r##"
symbols
rows
  0 unreadable
readings
diagnostics
  error r0:0..4 unknown-command "“foo” is not part of the input language."
    fix "remove “foo”" r0:0..4=" "
"##,
    );
    case(
        &[r"\begin{cases}x\end{cases}"],
        r##"
symbols
rows
  0 unreadable
readings
diagnostics
  error r0:0..13 unknown-command "The cases environment is not read in equations."
"##,
    );
    case(
        &[r"x=1\text{ or }x=2"],
        r##"
symbols
  #0 x free undeclared uses=2
rows
  0 math (x = (* 1 invalid x) = 2)
readings
diagnostics
  error r0:3..14 text-in-math "Text is not read in a math row: “or”."
    fix "remove it" r0:3..14=" "
    fix "write ∨" r0:3..14=" \\lor "
"##,
    );
    case(
        &[r"\text{if } x>0"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((* invalid x) > 0)
readings
diagnostics
  error r0:0..10 text-in-math "Text is not read in a math row: “if”."
    fix "remove it" r0:0..10=" "
"##,
    );
    case(
        &[r"T_{\text{room}}=20"],
        r##"
symbols
  #0 T_{\text{room}} free undeclared uses=1
rows
  0 math (T_{\text{room}} = 20)
readings
diagnostics
"##,
    );
    case(
        &[r"\displaystyle x\,y\quad z=1", r"\sin\,x=1"],
        r##"
symbols
  #0 x free undeclared uses=2
  #1 y free undeclared uses=1
  #2 z free undeclared uses=1
  #3 \sin builtin(sin) builtin uses=1
rows
  0 math ((* x y z) = 1)
  1 math ((\sin x) = 1)
readings
  r0:14..25 adjacent-letters "\\(x·y·z\\) (product)"
    switch "make \\(xyz\\) one name: adds the row var \\(xyz\\)" +var "xyz"
diagnostics
  hint r0:0..13 formatting-only "Display formatting, ignored when reading: display style."
    fix "remove them" r0:0..13=" "
"##,
    );
    // Spacing commands are never reported, because the page's editor writes `\quad` for a typed space; display
    // commands, which arrive by paste, are named in words (user decision 2026-12-06, W0B-1 1c).
    case(
        &[r"x~=\;1\!+\qquad y\enspace", r"\big(x\Big)+\textstyle y=1"],
        r##"
symbols
  #0 x free undeclared uses=2
  #1 y free undeclared uses=2
rows
  0 math (x = (1 + y))
  1 math (((paren x) + y) = 1)
readings
diagnostics
  hint r1:0..4 formatting-only "Display formatting, ignored when reading: a bracket size, text style."
    fix "remove them" r1:0..4=" " r1:6..10=" " r1:12..22=" "
"##,
    );
    case(
        &[r"\quad", r"x=1"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 empty
  1 math (x = 1)
readings
diagnostics
"##,
    );
}

/// Names across the problem (checker group 3): case only, look-alike glyphs, i as a Σ index beside the imaginary
/// unit, one letter with two meanings, and the typo fix on an unused declaration (user decision, 2026-12-03).
#[test]
fn name_checks() {
    case(
        &[r"x+X=1"],
        r##"
symbols
  #0 x free undeclared uses=1
  #1 X free undeclared uses=1
rows
  0 math ((x + X) = 1)
readings
diagnostics
  warning r0:2..3 case-only "\\(x\\) and \\(X\\) differ only in case."
    fix "go to \\(x\\)" jump r0:0..1
"##,
    );
    case(
        &[r"!param T", r"t+T=1"],
        r##"
symbols
  #0 T param declared(0) uses=1
  #1 t free undeclared uses=1
rows
  0 decl param #0
  1 math ((t + T) = 1)
readings
diagnostics
  warning r1:0..1 case-only "\\(T\\) and \\(t\\) differ only in case."
    fix "go to \\(T\\)" jump r0:0..1
"##,
    );
    case(
        &[r"x+y=1", r"\phi=\Phi"],
        r##"
symbols
  #0 x free undeclared uses=1
  #1 y free undeclared uses=1
  #2 \phi free undeclared uses=1
  #3 \Phi free undeclared uses=1
rows
  0 math ((x + y) = 1)
  1 math (\phi = \Phi)
readings
diagnostics
"##,
    );
    case(
        &[r"\phi+\varphi=1"],
        r##"
symbols
  #0 \phi free undeclared uses=1
  #1 \varphi free undeclared uses=1
rows
  0 math ((\phi + \varphi) = 1)
readings
diagnostics
  warning r0:5..12 look-alike "\\(\\phi\\) and \\(\\varphi\\) look alike but are different names."
    fix "merge into \\(\\phi\\)" r0:5..12="\\phi"
    fix "merge into \\(\\varphi\\)" r0:0..4="\\varphi"
"##,
    );
    case(
        &[r"!param \varphi", r"\phi=1", r"\varphi=2"],
        r##"
symbols
  #0 \varphi param declared(0) uses=1
  #1 \phi free undeclared uses=1
rows
  0 decl param #0
  1 math (\phi = 1)
  2 math (\varphi = 2)
readings
diagnostics
  warning r1:0..4 look-alike "\\(\\varphi\\) and \\(\\phi\\) look alike but are different names."
    fix "merge into \\(\\varphi\\)" r1:0..4="\\varphi"
    fix "merge into \\(\\phi\\)" r2:0..7="\\phi" r0:0..7="\\phi"
"##,
    );
    case(
        &[r"v+\nu=1"],
        r##"
symbols
  #0 v free undeclared uses=1
  #1 \nu free undeclared uses=1
rows
  0 math ((v + \nu) = 1)
readings
diagnostics
  warning r0:2..5 look-alike "\\(v\\) and \\(\\nu\\) look alike but are different names."
    fix "merge into \\(v\\)" r0:2..5="v"
    fix "merge into \\(\\nu\\)" r0:0..1="\\nu"
"##,
    );
    case(
        &[r"\phi+\psi=1"],
        r##"
symbols
  #0 \phi free undeclared uses=1
  #1 \psi free undeclared uses=1
rows
  0 math ((\phi + \psi) = 1)
readings
diagnostics
"##,
    );
    case(
        &[r"\sum_{i=1}^n a_i+3i"],
        r##"
symbols
  #0 a sequence inferred(sequence) uses=1
  #1 n free undeclared uses=1
  #2 i local local(0) uses=1
  #3 \mathrm{i} constant(imaginary-i) default(default-meaning) uses=1
rows
  0 math ((sum i#2 :from 1 :to n (entry a i#2)) + (* 3 \mathrm{i}))
readings
  r0:13..16 sequence "\\(a\\) · a sequence in \\(n\\) · inferred"
    switch "declare sequence \\(a(n)\\): adds the row sequence \\(a(n)\\)" +sequence "a(n)"
  r0:18..19 default-meaning "\\(i\\) · the imaginary unit · default"
    switch "a plain name (this occurrence)" r0:18..19="\\htmlData{sym=name}{i}"
diagnostics
  hint r0:13..16 no-initial-values "\\(a\\) has no initial values, so the answer will contain free constants."
  hint r0:6..7 index-i "Inside this sum, \\(i\\) is the index, not the imaginary unit."
    fix "rename the bound \\(i\\) to \\(j\\)" r0:6..7="j" r0:15..16="j"
"##,
    );
    case(
        &[r"\sum_{i=1}^n i^2"],
        r##"
symbols
  #0 n free undeclared uses=1
  #1 i local local(0) uses=1
rows
  0 math (sum i#1 :from 1 :to n (^ i#1 2))
readings
diagnostics
"##,
    );
    case(
        &[r"e^x=\mathrm{e}", r"\htmlData{sym=elementary-charge}{q}V=1"],
        r##"
symbols
  #0 \mathrm{e} constant(euler-e) default(default-meaning) uses=2
  #1 x free undeclared uses=1
  #2 e constant(elementary-charge) meaning(1) uses=1
  #3 V free undeclared uses=1
rows
  0 math ((^ \mathrm{e} x) = \mathrm{e})
  1 math ((* e V) = 1)
readings
  r0:0..1 default-meaning "\\(e\\) · Euler's number · default"
    switch "the elementary charge (this occurrence)" r0:0..1="\\htmlData{sym=elementary-charge}{e}"
    switch "the elementary charge (every \\(e\\) in the problem)" +constant "e" meaning "elementary-charge"
    switch "a plain name (this occurrence)" r0:0..1="\\htmlData{sym=name}{e}"
diagnostics
"##,
    );
    case(
        &[r"!param mass", r"p=mas\cdot v"],
        r##"
symbols
  #0 mass param declared(0) uses=0
  #1 p free undeclared uses=1
  #2 m free undeclared uses=1
  #3 a free undeclared uses=1
  #4 s free undeclared uses=1
  #5 v free undeclared uses=1
rows
  0 decl param #0
  1 math (p = ((* m a s) \cdot v))
readings
  r1:2..5 adjacent-letters "\\(m·a·s\\) (product)"
    switch "make \\(mas\\) one name: adds the row var \\(mas\\)" +var "mas"
diagnostics
  warning r0:0..4 unused "\\(mass\\) is declared but not used. Row 2 has \\(mas\\), one letter away."
    fix "make it \\(mass\\) (row 2)" r1:2..5="mass "
    fix "remove this row" -row0
"##,
    );
    case(
        &[r"!param mass", r"p=mass\cdot v"],
        r##"
symbols
  #0 mass param declared(0) uses=1
  #1 p free undeclared uses=1
  #2 v free undeclared uses=1
rows
  0 decl param #0
  1 math (p = (mass \cdot v))
readings
diagnostics
"##,
    );
    case(
        &[r"!param mass", r"p=xy\cdot v"],
        r##"
symbols
  #0 mass param declared(0) uses=0
  #1 p free undeclared uses=1
  #2 x free undeclared uses=1
  #3 y free undeclared uses=1
  #4 v free undeclared uses=1
rows
  0 decl param #0
  1 math (p = ((* x y) \cdot v))
readings
  r1:2..4 adjacent-letters "\\(x·y\\) (product)"
    switch "make \\(xy\\) one name: adds the row var \\(xy\\)" +var "xy"
diagnostics
  warning r0:0..4 unused "\\(mass\\) is declared but not used."
    fix "remove this row" -row0
"##,
    );
}

/// The problem as a whole (checker group 5): duplicate rows, a row repeating a guard or `where` relation, and a
/// bound variable that is also a name elsewhere (a function's argument and a sequence's index are their own).
#[test]
fn problem_checks() {
    case(
        &[r"x+1=2", r"x+1=2"],
        r##"
symbols
  #0 x free undeclared uses=2
rows
  0 math ((x + 1) = 2)
  1 math ((x + 1) = 2)
readings
diagnostics
  warning r1:0..5 duplicate-row "This row repeats row 1."
    fix "remove this row" -row1
"##,
    );
    case(
        &[r"x+1=2", r"x+1=3"],
        r##"
symbols
  #0 x free undeclared uses=2
rows
  0 math ((x + 1) = 2)
  1 math ((x + 1) = 3)
readings
diagnostics
"##,
    );
    case(
        &[r"!param a > 0", r"a>0", r"a+x=1"],
        r##"
symbols
  #0 a param declared(0) guards(>0) uses=2
  #1 x free undeclared uses=1
rows
  0 decl param #0
  1 math (a > 0)
  2 math ((a + x) = 1)
readings
diagnostics
  hint r1:0..3 repeated-guard "This row repeats a condition of row 1."
    fix "remove this row" -row1
"##,
    );
    case(
        &[r"!param a, b where a < b", r"a<b"],
        r##"
symbols
  #0 a param declared(0) uses=2
  #1 b param declared(0) uses=2
rows
  0 decl param #0,#1 where (a < b)
  1 math (a < b)
readings
diagnostics
  hint r1:0..3 repeated-guard "This row repeats a condition of row 1."
    fix "remove this row" -row1
"##,
    );
    case(
        &[r"!param a > 0", r"a\ge 0", r"a+x=1"],
        r##"
symbols
  #0 a param declared(0) guards(>0) uses=2
  #1 x free undeclared uses=1
rows
  0 decl param #0
  1 math (a \ge 0)
  2 math ((a + x) = 1)
readings
diagnostics
"##,
    );
    case(
        &[r"\int_0^1 x dx=x"],
        r##"
symbols
  #0 x local local(0) uses=1
  #1 x free undeclared uses=1
rows
  0 math ((int x#0 :from 0 :to 1 x#0) = x)
readings
diagnostics
  warning r0:12..13 bound-and-free "\\(x\\) is bound here and is also a name elsewhere in the problem."
    fix "rename the bound \\(x\\) to \\(t\\)" r0:12..13="t" r0:9..10="t"
"##,
    );
    case(
        &[r"a_{n+1}+a_{y+1}=0"],
        r##"
symbols
  #0 n index inferred(sequence) uses=1
  #1 a sequence inferred(sequence) uses=2
  #2 y free undeclared uses=1
rows
  0 math (((entry a (n + 1)) + (entry a (y + 1))) = 0)
readings
  r0:0..7 sequence "\\(a\\) · a sequence in \\(n\\) · inferred"
    switch "declare sequence \\(a(n)\\): adds the row sequence \\(a(n)\\)" +sequence "a(n)"
diagnostics
  hint r0:0..7 no-initial-values "\\(a\\) has no initial values, so the answer will contain free constants."
"##,
    );
    case(
        &[r"y''=a_{t+1}+a_{y+1}"],
        r##"
symbols
  #0 x independent inferred(derivative) uses=0
  #1 y function/1 inferred(derivative) uses=2
  #2 t index inferred(sequence) uses=1
  #3 a sequence inferred(sequence) uses=2
rows
  0 math ((d^2 y) = ((entry a (t + 1)) + (entry a (y + 1))))
readings
  r0:0..3 derivative "\\(y\\) · a function of \\(x\\) · default"
    switch "a function of \\(t\\): adds the row function \\(y(t)\\)" +function "y(t)"
    switch "\\(y^{\\prime\\prime}\\) is a name: adds the row var \\(y^{\\prime\\prime}\\)" +var "y^{\\prime\\prime}"
  r0:4..11 sequence "\\(a\\) · a sequence in \\(t\\) · inferred"
    switch "declare sequence \\(a(t)\\): adds the row sequence \\(a(t)\\)" +sequence "a(t)"
diagnostics
  hint r0:4..11 no-initial-values "\\(a\\) has no initial values, so the answer will contain free constants."
"##,
    );
    case(
        &[r"!sequence a(k)", r"a_{k+1}=2a_k", r"\sum_{k=0}^n a_k=1"],
        r##"
symbols
  #0 a sequence declared(0) target uses=3
  #1 k index declared(0) uses=2
  #2 n free undeclared uses=1
  #3 k local local(2) uses=1
rows
  0 decl sequence #0
  1 math ((entry a (k + 1)) = (* 2 (entry a k)))
  2 math ((sum k#3 :from 0 :to n (entry a k#3)) = 1)
readings
diagnostics
  hint r1:0..7 no-initial-values "\\(a\\) has no initial values, so the answer will contain free constants."
"##,
    );
    case(
        &[r"!function f(x)", r"\int_0^1 f(x) dx=2"],
        r##"
symbols
  #0 f function/1 declared(0) target uses=1
  #1 x independent declared(0) uses=0
  #2 x local local(1) uses=1
rows
  0 decl function #0
  1 math ((int x#2 :from 0 :to 1 (f x#2)) = 2)
readings
diagnostics
"##,
    );
}

/// What part 4b-1 left pending is read or named: unknown sets, primes on symbols, malformed Σ, lim and ∀
/// variables, integrals without their differentials, ∬, ∭ and ∮ with their variables, and lone signs in scripts
/// (a⁺ is one-sided).
#[test]
fn last_forms() {
    case(
        &[r"x\in\mathbb{P}"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math (x \in invalid)
readings
diagnostics
  error r0:4..14 unknown-set "\\(\\mathbb{P}\\) is not a number set the input language knows."
"##,
    );
    case(
        &[r"\mathbb{R}'+\infty'+\partial' u=0"],
        r##"
symbols
  #0 u free undeclared uses=1
rows
  0 math ((invalid + invalid + (* invalid u)) = 0)
readings
diagnostics
  error r0:0..11 not-a-name "Primes cannot go on \\(\\mathbb{R}'\\)."
  error r0:12..19 not-a-name "Primes cannot go on \\(\\infty'\\)."
  error r0:20..29 not-a-name "Primes cannot go on \\(\\partial'\\)."
"##,
    );
    case(
        &[r"\mathrm{d}_1 x=0"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((* invalid x) = 0)
readings
diagnostics
  error r0:0..12 not-a-name "An upright \\(\\mathrm{d}\\) is a differential: write its variable after it, as in \\(\\mathrm{d}x\\)."
"##,
    );
    case(
        &[r"\operatorname{\alpha}(x)=1"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((* invalid (paren x)) = 1)
readings
diagnostics
  error r0:0..21 unknown-function "\\(\\operatorname{\\alpha}\\) is not a known function."
"##,
    );
    case(
        &[r"\sum_{1}^n x=1"],
        r##"
symbols
  #0 n free undeclared uses=1
  #1 x free undeclared uses=1
rows
  0 math ((sum :to n x) = 1)
readings
diagnostics
  error r0:6..7 bad-local "A sum or product names its index below it: k = 1, or k alone."
"##,
    );
    case(
        &[r"\lim_{n} x=1"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((lim x) = 1)
readings
diagnostics
  error r0:6..7 bad-local "A limit names its variable and approach below it: \\(x \\to 0\\)."
"##,
    );
    case(
        &[r"\forall 2: x>0"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math invalid
readings
diagnostics
  error r0:8..9 bad-local "A quantifier names its variable before the colon: ∀x : … or ∀x ∈ ℝ : …."
"##,
    );
    case(
        &[r"\int x=1"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((int x) = 1)
readings
diagnostics
  error r0:0..6 missing-differential "This integral needs its differential at the end, as in dx."
"##,
    );
    case(
        &[r"\iint f dx=1"],
        r##"
symbols
  #0 f free undeclared uses=1
  #1 d free undeclared uses=1
  #2 x free undeclared uses=1
rows
  0 math ((iint (* f d x)) = 1)
readings
  r0:6..10 adjacent-letters "\\(f·d·x\\) (product)"
    switch "make \\(fdx\\) one name: adds the row var \\(fdx\\)" +var "fdx"
diagnostics
  error r0:0..10 missing-differential "This integral needs two differentials at the end, as in dx dy."
"##,
    );
    case(
        &[r"\iint_D f dx dy+\iiint g dx dy dz+\oint h dz=0"],
        r##"
symbols
  #0 D free undeclared uses=1
  #1 x local local(0) uses=0
  #2 y local local(0) uses=0
  #3 f free undeclared uses=1
  #4 x local local(0) uses=0
  #5 y local local(0) uses=0
  #6 z local local(0) uses=0
  #7 g free undeclared uses=1
  #8 z local local(0) uses=0
  #9 h free undeclared uses=1
rows
  0 math (((iint x#1 y#2 :from D f) + (iiint x#4 y#5 z#6 g) + (oint z#8 h)) = 0)
readings
diagnostics
"##,
    );
    case(
        &[r"z^{*}=2"],
        r##"
symbols
  #0 z free undeclared uses=1
rows
  0 math (invalid = 2)
readings
diagnostics
  error r0:3..4 lone-script "\\(z^{*}\\) has no agreed meaning; write the conjugate as \\(\\overline{z}\\)."
    fix "\\(\\overline{z}\\), the conjugate" r0:0..5="\\overline{z}"
"##,
    );
    case(
        &[r"\lim_{x\to a^{+}} g(x)=1"],
        r##"
symbols
  #0 a free undeclared uses=1
  #1 x local local(0) uses=1
  #2 g free undeclared uses=1
rows
  0 math ((lim x#1 :to (side a +) (* g (paren x#1))) = 1)
readings
  r0:18..22 letter-before-brackets "\\(g·(…)\\) (product)"
    switch "read \\(g\\) as a function: adds the row function \\(g(x)\\)" +function "g(x)"
diagnostics
"##,
    );
    case(
        &[r"x^{\pm}=1"],
        r##"
symbols
  #0 x free undeclared uses=1
rows
  0 math ((^ x invalid) = 1)
readings
diagnostics
  error r0:3..6 lone-script "A lone sign or relation means nothing here."
"##,
    );
}
