//! Parity with TypeScript (W0A-2 SPIKE1): every small and medium spike case must reproduce
//! `benchmarks/spike1/expected.json` exactly. Heavy and stress cases are checked by `spike-native` before timing,
//! and here too with `SPIKE_PARITY_ALL=1`.

use rezanova_spike::json::{self, Json};
use rezanova_spike::kernels::{case_id, prepare};

fn load(name: &str) -> Json {
    let path = format!("{}/../../benchmarks/spike1/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    json::parse(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn check(kernel: &str) {
    let all = std::env::var("SPIKE_PARITY_ALL").is_ok_and(|v| v == "1");
    let cases = load("cases.json");
    let expected = load("expected.json");
    let outputs = expected.get("outputs").expect("outputs");
    let mut checked = 0;
    for c in cases.get("cases").and_then(Json::arr).expect("cases") {
        let size = c.get("size").and_then(Json::str).expect("size");
        if c.get("kernel").and_then(Json::str) != Some(kernel) || (!all && !matches!(size, "small" | "medium")) {
            continue;
        }
        let id = case_id(c).expect("id");
        let want = outputs.get(id).and_then(Json::str).expect("expected output");
        let got = prepare(c)
            .and_then(|p| p.run())
            .unwrap_or_else(|e| panic!("{id}: {e:?}"));
        assert_eq!(got, want, "{id}");
        checked += 1;
    }
    assert!(checked >= 2, "{kernel}: too few cases checked");
}

#[test]
fn factor_matches_typescript() {
    check("factor");
}

#[test]
fn cad_matches_typescript() {
    check("cad");
}

#[test]
fn groebner_matches_typescript() {
    check("groebner");
}
