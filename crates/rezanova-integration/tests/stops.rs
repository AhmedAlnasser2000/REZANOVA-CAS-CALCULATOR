// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Resource stops: every module (PORT1, and PORT2 from G1), run under every budget from zero up to what it needs,
//! either finishes with the unlimited answer or stops with a typed work or allocation stop; never a panic or another
//! error, and the context stays stopped afterwards.

use rezanova_bigint::BigInt;
use rezanova_integration::admission::build_exponential;
use rezanova_integration::decision::{integrate_rational, rational_candidate};
use rezanova_integration::differential::Differential;
use rezanova_integration::execution::{Code, Ctx, Limits, Res, Stop};
use rezanova_integration::execution_input::{ExecutionInput, ExponentialInput, construct_execution_input};
use rezanova_integration::exp_certificate::{certify_nonelementary, check_nonelementary};
use rezanova_integration::exp_decision::exp_candidate;
use rezanova_integration::exp_verify::{certify_exponential, check_exponential};
use rezanova_integration::factor::factor_rational;
use rezanova_integration::field::{Field, RationalField, Ring};
use rezanova_integration::finite::{PrimeField, berlekamp};
use rezanova_integration::first_hermite::first_hermite;
use rezanova_integration::first_residue::first_residues;
use rezanova_integration::hermite::hermite_reduce;
use rezanova_integration::linear::{LinearSystem, solve_linear_system};
use rezanova_integration::lrt::lrt_reduce;
use rezanova_integration::multivariate::{MvRing, Term, mv_gcd};
use rezanova_integration::normalize::{Node, NormalizationInput, normalize_exponential};
use rezanova_integration::poly::{Poly, PolyRing, extended_gcd};
use rezanova_integration::primitive::FormalDomain;
use rezanova_integration::proof::exp::{decode_exponential, encode_exponential, replay_exponential};
use rezanova_integration::proof::negative::{decode_nonelementary, encode_nonelementary, replay_nonelementary};
use rezanova_integration::proof::{DEFAULT_BOUNDS, RationalProof, decode_rational, encode_rational, replay_rational};
use rezanova_integration::quotient::Quotient;
use rezanova_integration::rational::Rational;
use rezanova_integration::rational_function::FractionField;
use rezanova_integration::rde::solve_rde;
use rezanova_integration::readable::{check_readable, readable_rational};
use rezanova_integration::readable_exp::{check_readable_exponential, readable_exponential};
use rezanova_integration::square_free::square_free;
use rezanova_integration::subresultant::subresultants;
use rezanova_integration::verify::{certify_rational, check_rational};

fn unlimited() -> Ctx {
    Ctx::new(Limits {
        work: u64::MAX / 4,
        allocation: u64::MAX / 4,
    })
}

fn p(v: &[i64]) -> Poly<Rational> {
    let r = PolyRing::new(RationalField, "x").unwrap();
    r.make(
        &mut unlimited(),
        v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect(),
    )
    .unwrap()
}

/// Runs `job` unlimited, then under every work budget and every allocation budget below what it used.
fn sweep<T: PartialEq + core::fmt::Debug>(name: &str, job: impl Fn(&mut Ctx) -> Res<T>) {
    let mut full = unlimited();
    let answer = job(&mut full).unwrap();
    let used = full.usage();
    let points = |n: u64| -> Vec<u64> {
        let mut v: Vec<u64> = (0..n.min(64)).collect();
        v.extend((1..=24).map(|k| n * k / 25));
        v
    };
    for (stop, budgets) in [
        (Stop::Work, points(used.work)),
        (Stop::Allocation, points(used.allocation)),
    ] {
        for budget in budgets {
            let limits = match stop {
                Stop::Work => Limits {
                    work: budget,
                    allocation: u64::MAX / 4,
                },
                Stop::Allocation => Limits {
                    work: u64::MAX / 4,
                    allocation: budget,
                },
            };
            let mut c = Ctx::new(limits);
            match job(&mut c) {
                Ok(v) => assert_eq!(v, answer, "{name}: a finished run differs at budget {budget}"),
                Err(e) => {
                    assert_eq!(
                        e.code,
                        Code::Resource(stop),
                        "{name}: wrong stop at budget {budget}: {e}"
                    );
                    assert_eq!(
                        c.tick(0).unwrap_err().code,
                        Code::Resource(stop),
                        "{name}: context must stay stopped"
                    );
                }
            }
        }
    }
}

#[test]
fn every_module_stops_cleanly() {
    let x = PolyRing::new(RationalField, "x").unwrap();
    let (a, b) = (p(&[-6, 11, -6, 1]), p(&[2, -3, 1]));
    sweep("extended gcd", |c| extended_gcd(c, &x, &a, &b));
    sweep("subresultants", |c| subresultants(c, &x, &a, &b).map(|s| s.resultant));
    let repeated = p(&[4, -12, 13, -6, 1]);
    sweep("square-free", |c| {
        square_free(c, &x, &repeated).map(|s| s.factors.len())
    });
    let k = FractionField::new(x.clone());
    sweep("rational functions", |c| {
        let f = k.make(c, &a, &b)?;
        let g = k.derivative(c, &f)?;
        k.add(c, &f, &g)
    });
    let m = p(&[5, -2, 0, 1]);
    sweep("quotient trace", |c| {
        let q = Quotient::new(c, x.clone(), m.clone())?;
        let v = p(&[1, 2, 3]);
        let unit = q.analyze_unit(c, &v)?;
        Ok((q.trace(c, &v)?, unit))
    });
    let q = |n: i64| Rational::integer(BigInt::from(n));
    let system = LinearSystem {
        columns: 3,
        matrix: vec![vec![q(1), q(2), q(1)], vec![q(2), q(4), q(3)]],
        rhs: vec![q(3), q(7)],
    };
    sweep("linear system", |c| {
        solve_linear_system(c, &RationalField, &system).map(|s| s.outcome)
    });
    let ring = MvRing::new(RationalField, 2);
    let term = |k: i64, e: [u64; 2]| Term {
        powers: e.to_vec(),
        coefficient: q(k),
    };
    sweep("multivariate gcd", |c| {
        let g = ring.make(c, vec![term(2, [1, 1]), term(1, [0, 0])])?;
        let u = ring.make(c, vec![term(1, [1, 0]), term(-1, [0, 2])])?;
        let v = ring.make(c, vec![term(3, [0, 1]), term(1, [0, 0])])?;
        let (gu, gv) = (ring.mul(c, &g, &u)?, ring.mul(c, &g, &v)?);
        mv_gcd(c, &ring, &gu, &gv).map(|r| r.gcd)
    });
    sweep("berlekamp", |c| {
        let r = PolyRing::new(PrimeField::new(c, 5)?, "x")?;
        let f = r.make(c, vec![1, 0, 0, 0, 1])?;
        berlekamp(c, &r, &f)
    });
    let quartic = p(&[1, 0, 0, 0, 1]);
    sweep("factorization", |c| factor_rational(c, &x, &quartic));
    let inverse = |c: &mut Ctx| RationalField.inverse(c, &q(7));
    sweep("rationals", inverse);
    // G2: (x^3 + 1) / ((x^2 + 1)^2 (x − 2)) has Hermite steps and an LRT split; 1/(x^3 − 2) has a cubic modulus.
    let o = FormalDomain::new("x").unwrap();
    let mut c = unlimited();
    let (n, d1, d2) = (p(&[1, 0, 0, 1]), p(&[1, 0, 1]), p(&[-2, 1]));
    let d = o.x.power(&mut c, &d1, 2).unwrap();
    let d = o.x.mul(&mut c, &d, &d2).unwrap();
    let f = o.fractions.make(&mut c, &n, &d).unwrap();
    let g = o.fractions.make(&mut c, &p(&[1]), &p(&[-2, 0, 0, 1])).unwrap();
    sweep("hermite", |c| hermite_reduce(c, &o.fractions, &f));
    sweep("lrt", |c| lrt_reduce(c, &o, &g));
    sweep("candidate", |c| rational_candidate(c, &o, &f));
    let atom = |v| Node::Rational(v);
    let input = NormalizationInput {
        nodes: vec![
            atom(o.fractions.from_poly(n.clone())),
            atom(o.fractions.from_poly(d.clone())),
            Node::Divide(0, 1),
        ],
        root: 2,
        supplied: vec![],
    };
    sweep("normalization and candidate", |c| integrate_rational(c, &o, &input));
    // G3: certify, check, encode, decode and replay the same candidate.
    let (normalization, candidate) = integrate_rational(&mut unlimited(), &o, &input).unwrap();
    let target = normalization.integrand.clone();
    sweep("certify", |c| certify_rational(c, &o, &target, &candidate));
    let certificate = certify_rational(&mut unlimited(), &o, &target, &candidate).unwrap();
    sweep("check", |c| check_rational(c, &o, &target, &candidate, &certificate));
    let proof = RationalProof {
        candidate: candidate.clone(),
        certificate: certificate.clone(),
    };
    sweep("encode", |c| encode_rational(c, &proof));
    let bytes = encode_rational(&mut unlimited(), &proof).unwrap();
    sweep("decode", |c| decode_rational(c, &o, &bytes, DEFAULT_BOUNDS));
    sweep("replay", |c| {
        replay_rational(c, &o, &input, &bytes, DEFAULT_BOUNDS).map(|(_, p)| p)
    });
    // G4: the readable form and its check.
    sweep("readable", |c| readable_rational(c, &o, &normalization, &candidate));
    let readable = readable_rational(&mut unlimited(), &o, &normalization, &candidate).unwrap();
    sweep("check readable", |c| {
        check_readable(c, &o, &normalization, &candidate, &readable)
    });
}

#[test]
fn the_exponential_field_and_normalization_stop_cleanly() {
    let o = FormalDomain::new("x").unwrap();
    let k = &o.fractions;
    let (one, x) = (k.one(), k.from_poly(p(&[0, 1])));
    let x2 = k.from_poly(p(&[0, 2]));
    // (x e^x + 1) / (e^{2x} + x), visited in post-order.
    let input = NormalizationInput {
        nodes: vec![
            Node::Rational(x.clone()),
            Node::Exponential(x.clone()),
            Node::Multiply(0, 1),
            Node::Rational(one.clone()),
            Node::Add(2, 3),
            Node::Exponential(x2.clone()),
            Node::Rational(x.clone()),
            Node::Add(5, 6),
            Node::Divide(4, 7),
        ],
        root: 8,
        supplied: vec![],
    };
    sweep("exponential normalization", |c| normalize_exponential(c, k, &input));
    sweep("admission", |c| build_exponential(c, k, "t", &[x.clone(), x2.clone()]));
    let normalization = normalize_exponential(&mut unlimited(), k, &input).unwrap();
    sweep("execution input", |c| {
        construct_execution_input(c, k, "x", &normalization.classification)
    });
    let ExecutionInput::Exponential(e) =
        construct_execution_input(&mut unlimited(), k, "x", &normalization.classification).unwrap()
    else {
        panic!("not exponential")
    };
    sweep("exponential derivative", |c| e.field.derive(c, &e.input));
    // G2a: Hermite in t and the residues of e^x / (e^{2x} + 1), whose residues ±i/2 are constant.
    let one = k.one();
    let arctan = NormalizationInput {
        nodes: vec![
            Node::Exponential(x.clone()),
            Node::Exponential(x2.clone()),
            Node::Rational(one),
            Node::Add(1, 2),
            Node::Divide(0, 3),
        ],
        root: 4,
        supplied: vec![],
    };
    let n = normalize_exponential(&mut unlimited(), k, &arctan).unwrap();
    let ExecutionInput::Exponential(e) =
        construct_execution_input(&mut unlimited(), k, "x", &n.classification).unwrap()
    else {
        panic!("not exponential")
    };
    sweep("exponential hermite", |c| first_hermite(c, &e.field, &e.input));
    let h = first_hermite(&mut unlimited(), &e.field, &e.input).unwrap();
    sweep("exponential residues", |c| first_residues(c, &e.field, &h.residual));
    // G2b: its candidate (elementary: an arctangent's log terms), the candidate of e^{x²} (the Laurent obstruction),
    // and a rational Risch equation.
    sweep("exponential candidate", |c| exp_candidate(c, &o, &e));
    // G3a: its proof, from certification to replay.
    let candidate = exp_candidate(&mut unlimited(), &o, &e).unwrap();
    sweep("exponential certify", |c| certify_exponential(c, &e, &candidate));
    let proof = certify_exponential(&mut unlimited(), &e, &candidate).unwrap();
    sweep("exponential check", |c| check_exponential(c, &e, &proof));
    sweep("exponential encode", |c| encode_exponential(c, &proof));
    let bytes = encode_exponential(&mut unlimited(), &proof).unwrap();
    sweep("exponential decode", |c| {
        decode_exponential(c, &o, &bytes, DEFAULT_BOUNDS)
    });
    sweep("exponential replay", |c| {
        replay_exponential(c, &o, &arctan, &bytes, DEFAULT_BOUNDS).map(|(_, p)| p)
    });
    let square = k.from_poly(p(&[0, 0, 1]));
    let gauss = NormalizationInput {
        nodes: vec![Node::Exponential(square)],
        root: 0,
        supplied: vec![],
    };
    let n = normalize_exponential(&mut unlimited(), k, &gauss).unwrap();
    let ExecutionInput::Exponential(e) =
        construct_execution_input(&mut unlimited(), k, "x", &n.classification).unwrap()
    else {
        panic!("not exponential")
    };
    sweep("exponential candidate (Laurent)", |c| exp_candidate(c, &o, &e));
    // G3b: the Laurent proof of e^{x²}, then the nonconstant-residue proof of x / (e^x + 1).
    let negative = |name: &str, input: &NormalizationInput, e: &ExponentialInput| {
        let candidate = exp_candidate(&mut unlimited(), &o, e).unwrap();
        sweep(&format!("{name} certify"), |c| certify_nonelementary(c, e, &candidate));
        let proof = certify_nonelementary(&mut unlimited(), e, &candidate).unwrap();
        sweep(&format!("{name} check"), |c| check_nonelementary(c, e, &proof));
        sweep(&format!("{name} encode"), |c| encode_nonelementary(c, &proof));
        let bytes = encode_nonelementary(&mut unlimited(), &proof).unwrap();
        sweep(&format!("{name} decode"), |c| {
            decode_nonelementary(c, &o, &bytes, DEFAULT_BOUNDS)
        });
        sweep(&format!("{name} replay"), |c| {
            replay_nonelementary(c, &o, input, &bytes, DEFAULT_BOUNDS).map(|(_, p)| p)
        });
    };
    negative("Laurent proof", &gauss, &e);
    // G4: the readable form of arctan(e^x) and its check (from e^x / (e^{2x} + 1)).
    let n = normalize_exponential(&mut unlimited(), k, &arctan).unwrap();
    let ExecutionInput::Exponential(ea) =
        construct_execution_input(&mut unlimited(), k, "x", &n.classification).unwrap()
    else {
        panic!("not exponential")
    };
    let candidate = exp_candidate(&mut unlimited(), &o, &ea).unwrap();
    let primitive = candidate.primitive.clone().unwrap();
    let z = &candidate.conditions;
    sweep("exponential readable", |c| {
        readable_exponential(c, &o, &n, &ea, &primitive, z)
    });
    let readable = readable_exponential(&mut unlimited(), &o, &n, &ea, &primitive, z).unwrap();
    sweep("exponential readable check", |c| {
        check_readable_exponential(c, &o, &n, &ea, &primitive, z, &readable)
    });
    let dilog = NormalizationInput {
        nodes: vec![
            Node::Rational(x.clone()),
            Node::Exponential(x.clone()),
            Node::Rational(k.one()),
            Node::Add(1, 2),
            Node::Divide(0, 3),
        ],
        root: 4,
        supplied: vec![],
    };
    let n = normalize_exponential(&mut unlimited(), k, &dilog).unwrap();
    let ExecutionInput::Exponential(e) =
        construct_execution_input(&mut unlimited(), k, "x", &n.classification).unwrap()
    else {
        panic!("not exponential")
    };
    negative("residue proof", &dilog, &e);
    let (two, x2) = (k.from_poly(p(&[2])), k.from_poly(p(&[0, 0, 1])));
    sweep("rational Risch equation", |c| solve_rde(c, k, &two, &x2));
}
