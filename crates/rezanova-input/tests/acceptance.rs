// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Spec §12's acceptance inputs, and the units spec's unit and uncertainty inputs: the surface tree each one reads
//! as (part 4a), and its round trip. What the trees mean is checked by the gates that own it:
//! - bound symbols, origins, chips, notes and diagnostics: part 4b (the binder);
//! - editor behaviour (§12 group 7): W0A-5 (the MathLive prototype) and W0B-1;
//! - solved answers (much of group 8): W0C and later;
//! - unit and uncertainty meaning: the Phase 2 units and uncertainty waves.

mod common;

use common::{read, round_trip};

fn check(cases: &[(&str, &str)]) {
    for (src, want) in cases {
        assert_eq!(read(src), *want, "{src}");
        round_trip(src);
    }
}

/// Group 1: the handoff's measured table, as typed by hand and, where the spec says so, inserted from a template
/// (a meaning stored in the token).
#[test]
fn group_1_the_measured_table() {
    check(&[
        (r"x_1+x_2=3", r"((x_{1} + x_{2}) = 3)"),
        (r"v_{max}", r"v_{(juxt m a x)}"),
        (r"T_{\text{room}}", r#"T_{"room"}"#),
        (r"\theta^2=4", r"(\theta^{2} = 4)"),
        (r"\alpha_1+1=3", r"((\alpha_{1} + 1) = 3)"),
        (r"a_{n+1}=2a_n", r"(a_{(n + 1)} = (juxt 2 a_{n}))"),
        (r"F_{n+1}=F_n+F_{n-1}", r"(F_{(n + 1)} = (F_{n} + F_{(n - 1)}))"),
        (r"\sum_{k=0}^{n}a_k", r"(sum _{(k = 0)} ^{n} a_{k})"),
        (r"x_{1,2}=0", r"(x_{(1 , 2)} = 0)"),
        (r"Heat=2", r"((juxt H e a t) = 2)"),
        (r"\mathrm{Heat}=2", r"(rm:Heat = 2)"),
        (r"\Delta t=2", r"((juxt \Delta t) = 2)"),
        (r"M(a^2+b^2)", r"(juxt M (group () (a^{2} + b^{2})))"),
        (r"f(x)=x^2", r"((juxt f (group () x)) = x^{2})"),
        (r"W_0(x)=1", r"((juxt W_{0} (group () x)) = 1)"),
        (r"W_{-1}(x)=1", r"((juxt W_{(neg 1)} (group () x)) = 1)"),
        (r"J_\nu(x)=0", r"((juxt J_{\nu} (group () x)) = 0)"),
        (r"\log_2(x)=3", r"((juxt op:log_{2} (group () x)) = 3)"),
        (r"\frac{dy}{dx}=y", r"((frac (juxt d y) (juxt d x)) = y)"),
        (
            r"\frac{\mathrm{d}y}{\mathrm{d}x}=y",
            r"((frac (juxt rm:d y) (juxt rm:d x)) = y)",
        ),
        (
            r"\frac{d}{dx}(x^2)=2",
            r"((juxt (frac d (juxt d x)) (group () x^{2})) = 2)",
        ),
        (
            r"\frac{\partial u}{\partial x}=0",
            r"((frac (juxt \partial u) (juxt \partial x)) = 0)",
        ),
        (r"M\,dx+N\,dy=0", r"(((juxt M d x) + (juxt N d y)) = 0)"),
        (r"y'=y", r"(y' = y)"),
        (r"\int x\,dx", r"(int (juxt x d x))"),
        // Inserted from a template: the meaning lives in the token.
        (
            r"\htmlData{sym=lambert-w}{W_0}(x)=1",
            r"((juxt W_{0}#lambert-w (group () x)) = 1)",
        ),
        (
            r"\htmlData{sym=lambert-w}{W}_{-1}(x)=1",
            r"((juxt W_{(neg 1)}#lambert-w (group () x)) = 1)",
        ),
        (
            r"\htmlData{sym=bessel-j}{J_{\nu}}\left(x\right)=0",
            r"((juxt J_{\nu}#bessel-j (group L() x)) = 0)",
        ),
    ]);
}

/// Group 2: shadowing (the declarations are in `declarations.rs`).
#[test]
fn group_2_shadowing() {
    check(&[
        (r"W_0(x-1)=0", r"((juxt W_{0} (group () (x - 1))) = 0)"),
        (r"J_0(x)=1", r"((juxt J_{0} (group () x)) = 1)"),
        (
            r"\htmlData{sym=bessel-j}{J_0}(x)=1",
            r"((juxt J_{0}#bessel-j (group () x)) = 1)",
        ),
        (
            r"mass\cdot x''(t)+k\cdot x(t)=0",
            r"((((juxt m a s s) · (juxt x'' (group () t))) + (k · (juxt x (group () t)))) = 0)",
        ),
        (
            r"\mathit{mass}\cdot x''(t)+k\cdot x(t)=0",
            r"(((it:mass · (juxt x'' (group () t))) + (k · (juxt x (group () t)))) = 0)",
        ),
    ]);
}

/// Group 3: scope (the local index of Σ stays in its subtree; the rest is the binder's).
#[test]
fn group_3_scope() {
    check(&[
        (r"\sum_{k=0}^{n}a_k", r"(sum _{(k = 0)} ^{n} a_{k})"),
        (r"f(x-1)+1", r"((juxt f (group () (x - 1))) + 1)"),
    ]);
}

/// Group 4: superscripts and inference.
#[test]
fn group_4_superscripts_and_inference() {
    check(&[
        (r"L_n^{(\alpha)}(x)", r"(juxt L_{n}^{(group () \alpha)} (group () x))"),
        (r"J_\nu'(x)", r"(juxt J'_{\nu} (group () x))"),
        (r"J_{\nu}^{\prime}(x)", r"(juxt J'_{\nu} (group () x))"),
        (r"f^2(x)", r"(juxt f^{2} (group () x))"),
        (
            r"x'=x\cos\theta-y\sin\theta",
            r"(x' = ((juxt x op:cos \theta) - (juxt y op:sin \theta)))",
        ),
        (r"a_n=2b_n", r"(a_{n} = (juxt 2 b_{n}))"),
        (r"b_n=a_n+1", r"(b_{n} = (a_{n} + 1))"),
    ]);
}

/// Group 5: Phase 3 forward compatibility.
#[test]
fn group_5_phase_3_forms() {
    check(&[
        (r"A_{i,j}", r"A_{(i , j)}"),
        (r"A_{ij}", r"A_{(juxt i j)}"),
        (
            r"y'(t)=-2y(t-\tau)",
            r"((juxt y' (group () t)) = (neg (juxt 2 y (group () (t - \tau)))))",
        ),
        (
            r"\forall t\in\left[-\tau,0\right]:y(t)=1",
            r"(forall (t ∈ (group L[] ((neg \tau) , 0))) ((juxt y (group () t)) = 1))",
        ),
        (r"D^{\alpha}y(t)", r"(juxt D^{\alpha} y (group () t))"),
        (
            r"{}_{a}^{C}D_{t}^{\alpha}y(t)",
            r"(juxt [_{a}^{C}]D_{t}^{\alpha} y (group () t))",
        ),
    ]);
}

/// Group 8: symbol meanings and angles (§15). Degrees attach to what they follow; D°M′S″ is one number.
#[test]
fn group_8_meanings_and_angles() {
    check(&[
        (r"F\cdot r^2=k\cdot e^2", r"((F · r^{2}) = (k · e^{2}))"),
        (
            r"I=I_0\left(e^{eV/(kT)}-1\right)",
            r"(I = (juxt I_{0} (group L() (e^{((juxt e V) / (group () (juxt k T)))} - 1))))",
        ),
        (
            r"I=I_0\left(\mathrm{e}^{\htmlData{sym=elementary-charge}{e}V/(kT)}-1\right)",
            r"(I = (juxt I_{0} (group L() (rm:e^{((juxt e#elementary-charge V) / (group () (juxt k T)))} - 1))))",
        ),
        (
            r"\frac{1}{2}\cdot k\cdot x^2=\frac{1}{2}\cdot\htmlData{sym=boltzmann}{k}\cdot T",
            r"(((frac 1 2) · k · x^{2}) = ((frac 1 2) · k#boltzmann · T))",
        ),
        (r"E=m\cdot c^2", r"(E = (m · c^{2}))"),
        (r"\log x=2", r"((juxt op:log x) = 2)"),
        (r"\log_{10}x=2", r"((juxt op:log_{10} x) = 2)"),
        (r"\lg x=2", r"((juxt op:lg x) = 2)"),
        (r"\operatorname{lg}x=2", r"((juxt op:lg x) = 2)"),
        (r"\operatorname{lb}x=3", r"((juxt op:lb x) = 3)"),
        (
            r"\sin30^{\circ}+\cos\left(\frac{\pi}{3}\right)=1",
            r"(((juxt op:sin (dms 30 _ _)) + (juxt op:cos (group L() (frac \pi 3)))) = 1)",
        ),
        (
            r"\sin\left(\left(x+5\right)^{\circ}\right)=\frac{1}{2}",
            r"((juxt op:sin (group L() (deg (group L() (x + 5))))) = (frac 1 2))",
        ),
        (
            r"\left(2x+10\right)^{\circ}+\left(3x-20\right)^{\circ}=180^{\circ}",
            r"(((deg (group L() ((juxt 2 x) + 10))) + (deg (group L() ((juxt 3 x) - 20)))) = (dms 180 _ _))",
        ),
        (
            r"\sin\left(x+5^{\circ}\right)=\frac{1}{2}",
            r"((juxt op:sin (group L() (x + (dms 5 _ _)))) = (frac 1 2))",
        ),
        (
            r"0^{\circ}\le\theta<360^{\circ}",
            r"((dms 0 _ _) ≤ \theta < (dms 360 _ _))",
        ),
        (r"\sin\theta=\frac{1}{3}", r"((juxt op:sin \theta) = (frac 1 3))"),
        (r"x^{2}^{\circ}", r"(deg x^{2})"),
        (r"1/2^{\circ}", r"(1 / (dms 2 _ _))"),
        (
            r"\left(\arcsin x\right)^{\circ}",
            r"(deg (group L() (juxt op:arcsin x)))",
        ),
        (
            r"30^{\circ}15'=\frac{121\pi}{720}",
            r"((dms 30 15 _) = (frac (juxt 121 \pi) 720))",
        ),
        (
            r"-30^{\circ}15^{\prime}=-\frac{121\pi}{720}",
            r"((neg (dms 30 15 _)) = (neg (frac (juxt 121 \pi) 720)))",
        ),
    ]);
}

/// Units spec §13 and §16: unit tokens and uncertainty tokens. A plain ± keeps its mathematical meaning; the bare
/// `150 ±ᵤ 1 km` reads as written, so the binder can give its fix.
#[test]
fn units_and_uncertainty_tokens() {
    check(&[
        (
            r"150\htmlData{unit=km}{\mathrm{km}}=v\cdot2.5\htmlData{unit=h}{\mathrm{h}}",
            r#"((juxt 150 (unit km "\mathrm{km}")) = (v · (juxt 2.5 (unit h "\mathrm{h}"))))"#,
        ),
        (
            r"d=150\htmlData{unit=km}{\mathrm{km}}\htmlData{unc=std}{\pm}1\htmlData{unit=km}{\mathrm{km}}",
            r#"(d = ((juxt 150 (unit km "\mathrm{km}")) ±u (juxt 1 (unit km "\mathrm{km}"))))"#,
        ),
        (
            r"d=\left(150\htmlData{unc=std}{\pm}1\right)\htmlData{unit=km}{\mathrm{km}}",
            r#"(d = (juxt (group L() (150 ±u 1)) (unit km "\mathrm{km}")))"#,
        ),
        (
            r"d=150\htmlData{unc=std}{\pm}1\htmlData{unit=km}{\mathrm{km}}",
            r#"(d = (150 ±u (juxt 1 (unit km "\mathrm{km}"))))"#,
        ),
        (r"x=10\htmlData{unc=exp,k=2}{\pm}1", r"(x = (10 ±U[k=2] 1))"),
        (r"c=0.05\htmlData{unc=bnd}{\pm}0.15", r"(c = (0.05 ±b 0.15))"),
        (
            r"\left(10\htmlData{unc=std}{\pm}0.1\right)-\left(10\htmlData{unc=std}{\pm}0.1\right)",
            r"((group L() (10 ±u 0.1)) - (group L() (10 ±u 0.1)))",
        ),
        (r"x=2\pm1", r"(x = (2 ± 1))"),
        (
            r"T=25\htmlData{unit=degC}{{}^{\circ}\mathrm{C}}\htmlData{unc=std}{\pm}0.5\htmlData{unit=degC}{{}^{\circ}\mathrm{C}}",
            r#"(T = ((juxt 25 (unit degC "{}^{\circ}\mathrm{C}")) ±u (juxt 0.5 (unit degC "{}^{\circ}\mathrm{C}"))))"#,
        ),
        (
            r"g=9.80665\htmlData{unit=m}{\mathrm{m}}/\htmlData{unit=s}{\mathrm{s}}^{2}",
            r#"(g = ((juxt 9.80665 (unit m "\mathrm{m}")) / (scripts (unit s "\mathrm{s}") ^{2})))"#,
        ),
    ]);
}

/// Marker errors are typed.
#[test]
fn marker_errors() {
    for (src, want) in [
        (r"x\htmlData{unc=std}{+}1", "error bad-marker"),
        (r"\htmlData{unc=std}{\pm}1", "error expected-operand"),
        (r"x=\htmlData{unit=km}{}", "error empty-slot"),
        (r"\htmlData{sym=e-charge}{e+1}", "error bad-marker"),
        (r"\htmlData{sym=x}{\htmlData{sym=y}{e}}", "error bad-marker"),
        (r"\htmlData{unc=exp}{\pm}", "error bad-marker"),
    ] {
        assert_eq!(read(src), want, "{src}");
    }
}
