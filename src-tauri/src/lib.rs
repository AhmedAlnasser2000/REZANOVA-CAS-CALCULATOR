// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

mod closing;
#[cfg(test)]
mod command_threads;
mod freezing;
pub mod notebook_storage;
pub mod ooe;
mod updates;

use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::Mutex};
use tauri::{Manager, State};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum OutputStyle {
    Exact,
    Decimal,
    Both,
}

impl Default for OutputStyle {
    fn default() -> Self {
        Self::Both
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum MathNotationDisplay {
    Rendered,
    PlainText,
    Latex,
}

impl Default for MathNotationDisplay {
    fn default() -> Self {
        Self::Rendered
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Settings {
    language_code: String,
    output_style: OutputStyle,
    math_notation_display: MathNotationDisplay,
    history_enabled: bool,
    /// Whether the open tabs are kept for the next start (APP-FRAME1). The web side keeps them.
    remember_tabs: bool,
    /// Whether the app asks for a newer version when it starts (RELEASE4), and the version the user skipped.
    check_for_updates: bool,
    skipped_update: String,
    calculator_memory_enabled: bool,
    calculator_memory_autosave_mode: String,
    calculator_memory_autosave_interval_seconds: i32,
    ui_scale: i32,
    math_scale: i32,
    result_scale: i32,
    high_contrast: bool,
    symbolic_display_mode: String,
    flatten_nested_roots_when_safe: bool,
    approx_digits: i32,
    numeric_notation_mode: String,
    scientific_notation_style: String,
    detailed_facts_enabled: bool,
    graph_gpu_rendering: String,
    /// Warning and hint rules of the Equation input language the user hid (W0B-1 WIRING1 part 1b).
    equation_hidden_rules: Vec<String>,
    /// What the mouse and the keys do on 3D graphs (GRAPH-TRUTH1 T2). The web side reads what is in it.
    graph3d_controls: serde_json::Value,
    /// Plain numbers or multiples of π on each axis of 2D graphs (GRAPH-TRUTH1 T3), read by the web side too.
    graph_axes: serde_json::Value,
    /// The 3D space a new graph opens in (APP-FRAME1), a name the web side knows.
    graph_space: String,
    /// The line at the horizon of 3D graphs (GRAPH3D-FIX1).
    graph_horizon_line: bool,
    /// How the History page writes mathematics.
    history_page_notation_mode: MathNotationDisplay,
    /// Notebook's preferences. The web side reads what is in it.
    notebook: serde_json::Value,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language_code: "en".into(),
            output_style: OutputStyle::Both,
            math_notation_display: MathNotationDisplay::Rendered,
            history_enabled: true,
            remember_tabs: true,
            check_for_updates: true,
            skipped_update: String::new(),
            calculator_memory_enabled: true,
            calculator_memory_autosave_mode: "settled".into(),
            calculator_memory_autosave_interval_seconds: 20,
            ui_scale: 100,
            math_scale: 100,
            result_scale: 100,
            high_contrast: false,
            symbolic_display_mode: "auto".into(),
            flatten_nested_roots_when_safe: true,
            approx_digits: 6,
            numeric_notation_mode: "decimal".into(),
            scientific_notation_style: "times10".into(),
            detailed_facts_enabled: false,
            graph_gpu_rendering: "auto".into(),
            equation_hidden_rules: Vec::new(),
            graph3d_controls: no_web_choice(),
            graph_axes: no_web_choice(),
            graph_space: String::new(),
            graph_horizon_line: false,
            history_page_notation_mode: MathNotationDisplay::Rendered,
            notebook: no_web_choice(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SettingsPatch {
    language_code: Option<String>,
    output_style: Option<OutputStyle>,
    math_notation_display: Option<MathNotationDisplay>,
    history_enabled: Option<bool>,
    remember_tabs: Option<bool>,
    check_for_updates: Option<bool>,
    skipped_update: Option<String>,
    calculator_memory_enabled: Option<bool>,
    calculator_memory_autosave_mode: Option<String>,
    calculator_memory_autosave_interval_seconds: Option<i32>,
    ui_scale: Option<i32>,
    math_scale: Option<i32>,
    result_scale: Option<i32>,
    high_contrast: Option<bool>,
    symbolic_display_mode: Option<String>,
    flatten_nested_roots_when_safe: Option<bool>,
    approx_digits: Option<i32>,
    numeric_notation_mode: Option<String>,
    scientific_notation_style: Option<String>,
    detailed_facts_enabled: Option<bool>,
    graph_gpu_rendering: Option<String>,
    equation_hidden_rules: Option<Vec<String>>,
    graph3d_controls: Option<serde_json::Value>,
    graph_axes: Option<serde_json::Value>,
    graph_space: Option<String>,
    graph_horizon_line: Option<bool>,
    history_page_notation_mode: Option<MathNotationDisplay>,
    notebook: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppBootstrap {
    settings: Settings,
    history_count: usize,
    version: String,
}

/// The desktop state file. Older files also carry the calculator shell's mode and stored variables (`currentMode`,
/// `variableMemory`), which OLD-CODE-REMOVAL retired (2026-12-04): serde ignores them on load, so an old mode such as
/// `calculus` cannot fail the load and reset the file, and the next save drops them.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct PersistedState {
    settings: Settings,
    history: Vec<serde_json::Value>,
    calculator_memory: Option<serde_json::Value>,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            history: Vec::new(),
            calculator_memory: None,
        }
    }
}

const HISTORY_ENTRY_LIMIT: usize = 80;
const HISTORY_ENTRY_MAX_SERIALIZED_BYTES: usize = 2_000_000;

fn history_envelope_string<'a>(
    entry: &'a serde_json::Value,
    field: &str,
) -> Result<&'a str, String> {
    entry
        .as_object()
        .ok_or_else(|| "History entry must be a JSON object.".to_string())?
        .get(field)
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("History entry requires a non-empty {field}."))
}

fn validate_history_envelope(
    entry: &serde_json::Value,
    enforce_append_size: bool,
) -> Result<(), String> {
    history_envelope_string(entry, "id")?;
    let mode = history_envelope_string(entry, "mode")?;
    if !matches!(
        mode,
        "calculate"
            | "equation"
            | "matrix"
            | "vector"
            | "table"
            | "guide"
            | "calculus"
            | "trigonometry"
            | "statistics"
            | "geometry"
            | "labs"
    ) {
        return Err("History entry mode is not supported.".into());
    }
    history_envelope_string(entry, "inputLatex")?;
    history_envelope_string(entry, "timestamp")?;

    if enforce_append_size {
        let serialized_bytes = serde_json::to_vec(entry)
            .map_err(|error| format!("History entry could not be serialized: {error}"))?
            .len();
        if serialized_bytes > HISTORY_ENTRY_MAX_SERIALIZED_BYTES {
            return Err(format!(
                "History entry exceeds the {HISTORY_ENTRY_MAX_SERIALIZED_BYTES}-byte append limit."
            ));
        }
    }

    Ok(())
}

fn history_result_document_version(entry: &serde_json::Value) -> Option<u64> {
    entry
        .get("resultDocument")
        .and_then(serde_json::Value::as_object)
        .and_then(|document| document.get("version"))
        .and_then(serde_json::Value::as_u64)
}

/// The current result format (schema 7). Rows of an older format (V1–V6) were retired with CANONICAL-RESULT-RETIREMENT1:
/// the app removes them on load, with its notice, and appends accept schema 7 only. Rows of a newer format are kept
/// unread.
const CURRENT_RESULT_VERSION: u64 = 7;

fn is_future_history_value(entry: &serde_json::Value) -> bool {
    history_result_document_version(entry).is_some_and(|version| version > CURRENT_RESULT_VERSION)
}

fn is_current_history_value(entry: &serde_json::Value) -> bool {
    history_result_document_version(entry) == Some(CURRENT_RESULT_VERSION)
}

/// The History count the app starts with: rows with a valid envelope in the current result format.
fn current_history_count(history: &[serde_json::Value]) -> usize {
    history
        .iter()
        .filter(|entry| {
            validate_history_envelope(entry, false).is_ok() && is_current_history_value(entry)
        })
        .count()
}

fn validate_current_history_append(entry: &serde_json::Value) -> Result<(), String> {
    validate_history_envelope(entry, true)?;
    if !is_current_history_value(entry) {
        return Err(
            "History append requires a current canonical result document (schema 7).".into(),
        );
    }
    let object = entry
        .as_object()
        .ok_or_else(|| "History entry must be a JSON object.".to_string())?;
    for field in [
        "resolvedInputLatex",
        "resultLatex",
        "exactSupplementLatex",
        "approxText",
        "detailSections",
        "systemReadback",
        "answerDomain",
        "solutionKind",
        "variableSubstitutions",
        "resultDocumentOmissionReason",
        "resultStorageMode",
    ] {
        if object.contains_key(field) {
            return Err(format!(
                "History append contains removed legacy field {field}."
            ));
        }
    }
    Ok(())
}

fn preserve_history_envelopes(history: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    history
        .into_iter()
        .filter(|entry| validate_history_envelope(entry, false).is_ok())
        .collect()
}

fn sanitize_history_values(history: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    let mut current_count = 0;
    let mut retained = preserve_history_envelopes(history)
        .into_iter()
        .rev()
        .filter(|entry| {
            if is_future_history_value(entry) {
                return true;
            }
            current_count += 1;
            current_count <= HISTORY_ENTRY_LIMIT
        })
        .collect::<Vec<_>>();
    retained.reverse();
    retained
}

fn sanitize_language_code(language_code: String) -> String {
    if language_code == "en" {
        language_code
    } else {
        "en".into()
    }
}

/// Hidden rule ids as the app stores them: rule ids (lowercase letters, digits and hyphens), each once, at most 200.
/// The web side keeps only the rules a user may hide; this side only keeps the list well formed.
fn sanitize_hidden_rules(ids: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in ids {
        let well_formed = !id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if well_formed && !out.contains(&id) && out.len() < 200 {
            out.push(id);
        }
    }
    out
}

/// No choice of one's own: the web side then takes what the app starts with.
fn no_web_choice() -> serde_json::Value {
    serde_json::Value::Object(serde_json::Map::new())
}

/// A setting that only the web side understands, as the app stores it: an object of a sensible size, as it came. The web side knows what may stand in
/// it and leaves out what is damaged; this side only keeps the state file from being filled with something else.
fn sanitize_web_choice(choice: serde_json::Value) -> serde_json::Value {
    if choice.is_object() && choice.to_string().len() <= 64 * 1024 {
        choice
    } else {
        no_web_choice()
    }
}

fn sanitize_settings(settings: &mut Settings) {
    if settings.language_code != "en" {
        settings.language_code = "en".into();
    }
    if settings.calculator_memory_autosave_mode != "interval" {
        settings.calculator_memory_autosave_mode = "settled".into();
    }
    if settings.graph_gpu_rendering != "off" {
        settings.graph_gpu_rendering = "auto".into();
    }
    settings.equation_hidden_rules =
        sanitize_hidden_rules(std::mem::take(&mut settings.equation_hidden_rules));
    settings.graph3d_controls = sanitize_web_choice(std::mem::take(&mut settings.graph3d_controls));
    settings.graph_axes = sanitize_web_choice(std::mem::take(&mut settings.graph_axes));
    settings.notebook = sanitize_web_choice(std::mem::take(&mut settings.notebook));
    // The web side reads a name it does not know as its first space.
    if settings.graph_space.len() > 32 {
        settings.graph_space = String::new();
    }
    settings.calculator_memory_autosave_interval_seconds =
        settings.calculator_memory_autosave_interval_seconds.max(20);
    settings.approx_digits = settings.approx_digits.clamp(0, 20);
}

struct AppState {
    storage_dir: PathBuf,
    state: Mutex<PersistedState>,
}

impl AppState {
    fn load(storage_dir: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&storage_dir).map_err(|error| error.to_string())?;
        let file_path = storage_dir.join("calculator-state.json");
        let mut persisted = match fs::read_to_string(&file_path) {
            Ok(contents) => serde_json::from_str::<PersistedState>(&contents).unwrap_or_default(),
            Err(_) => PersistedState::default(),
        };
        persisted.history = preserve_history_envelopes(persisted.history);
        sanitize_settings(&mut persisted.settings);

        Ok(Self {
            storage_dir,
            state: Mutex::new(persisted),
        })
    }

    fn file_path(&self) -> PathBuf {
        self.storage_dir.join("calculator-state.json")
    }

    fn save_snapshot(&self, snapshot: &PersistedState) -> Result<(), String> {
        let contents = serde_json::to_string_pretty(snapshot).map_err(|error| error.to_string())?;
        let temporary_path = self.storage_dir.join("calculator-state.json.tmp");
        fs::write(&temporary_path, contents).map_err(|error| error.to_string())?;
        fs::rename(temporary_path, self.file_path()).map_err(|error| error.to_string())
    }
}

fn append_history_value(entry: serde_json::Value, state: &AppState) -> Result<(), String> {
    validate_current_history_append(&entry)?;
    let mut snapshot = state
        .state
        .lock()
        .map_err(|_| "Calculator state is currently unavailable.".to_string())?;
    snapshot.history.push(entry);
    snapshot.history = sanitize_history_values(std::mem::take(&mut snapshot.history));
    let clone = snapshot.clone();
    drop(snapshot);
    state.save_snapshot(&clone)
}

fn load_history_values(state: &AppState) -> Result<Vec<serde_json::Value>, String> {
    let history = state
        .state
        .lock()
        .map_err(|_| "Calculator state is currently unavailable.".to_string())?
        .history
        .clone();
    Ok(preserve_history_envelopes(history))
}

fn replace_history_values(entries: Vec<serde_json::Value>, state: &AppState) -> Result<(), String> {
    for entry in &entries {
        validate_history_envelope(entry, false)?;
        if !is_future_history_value(entry) {
            validate_current_history_append(entry)?;
        }
    }
    let mut snapshot = state
        .state
        .lock()
        .map_err(|_| "Calculator state is currently unavailable.".to_string())?;
    snapshot.history = sanitize_history_values(entries);
    let clone = snapshot.clone();
    drop(snapshot);
    state.save_snapshot(&clone)
}

fn clear_history_values(state: &AppState) -> Result<(), String> {
    let mut snapshot = state
        .state
        .lock()
        .map_err(|_| "Calculator state is currently unavailable.".to_string())?;
    snapshot.history.retain(is_future_history_value);
    let clone = snapshot.clone();
    drop(snapshot);
    state.save_snapshot(&clone)
}

fn delete_history_value(id: &str, state: &AppState) -> Result<(), String> {
    let mut snapshot = state
        .state
        .lock()
        .map_err(|_| "Calculator state is currently unavailable.".to_string())?;
    snapshot
        .history
        .retain(|entry| entry.get("id").and_then(serde_json::Value::as_str) != Some(id));
    let clone = snapshot.clone();
    drop(snapshot);
    state.save_snapshot(&clone)
}

fn save_calculator_memory_value(
    calculator_memory: serde_json::Value,
    state: &AppState,
) -> Result<Option<serde_json::Value>, String> {
    let mut persisted = state
        .state
        .lock()
        .map_err(|_| "Calculator state is currently unavailable.".to_string())?;
    persisted.calculator_memory = Some(calculator_memory);
    let saved = persisted.calculator_memory.clone();
    let clone = persisted.clone();
    drop(persisted);
    state.save_snapshot(&clone)?;
    Ok(saved)
}

fn load_calculator_memory_value(state: &AppState) -> Result<Option<serde_json::Value>, String> {
    Ok(state
        .state
        .lock()
        .map_err(|_| "Calculator state is currently unavailable.".to_string())?
        .calculator_memory
        .clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_test_storage_dir(label: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system time should follow the Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("calcwiz-{label}-{}-{nonce}", std::process::id()))
    }

    #[test]
    fn isolates_the_desktop_cache_home_from_shared_user_caches() {
        use std::ffi::OsString;
        assert_eq!(
            isolated_cache_home(
                Some(OsString::from("/home/u/.cache")),
                Some(OsString::from("/home/u"))
            ),
            Some(PathBuf::from(
                "/home/u/.cache/com.ahmed.calcwizdesktop/runtime"
            ))
        );
        assert_eq!(
            isolated_cache_home(None, Some(OsString::from("/home/u"))),
            Some(PathBuf::from(
                "/home/u/.cache/com.ahmed.calcwizdesktop/runtime"
            ))
        );
        // A relative XDG_CACHE_HOME is invalid per the XDG spec and ignored.
        assert_eq!(
            isolated_cache_home(
                Some(OsString::from("relative")),
                Some(OsString::from("/home/u"))
            ),
            Some(PathBuf::from(
                "/home/u/.cache/com.ahmed.calcwizdesktop/runtime"
            ))
        );
        assert_eq!(isolated_cache_home(None, None), None);
    }

    #[test]
    fn defaults_sanitizes_and_patches_graph_gpu_rendering() {
        let mut settings = Settings::default();
        assert_eq!(settings.graph_gpu_rendering, "auto");
        settings.graph_gpu_rendering = "off".into();
        sanitize_settings(&mut settings);
        assert_eq!(settings.graph_gpu_rendering, "off");
        settings.graph_gpu_rendering = "turbo".into();
        sanitize_settings(&mut settings);
        assert_eq!(settings.graph_gpu_rendering, "auto");

        let legacy: Settings =
            serde_json::from_str(r#"{"languageCode":"en"}"#).expect("legacy settings");
        assert_eq!(legacy.graph_gpu_rendering, "auto");
        let patch: SettingsPatch =
            serde_json::from_str(r#"{"graphGpuRendering":"off"}"#).expect("patch");
        assert_eq!(patch.graph_gpu_rendering.as_deref(), Some("off"));
    }

    #[test]
    fn keeps_the_3d_graph_controls_as_they_came() {
        let legacy: Settings =
            serde_json::from_str(r#"{"languageCode":"en"}"#).expect("legacy settings");
        assert_eq!(legacy.graph3d_controls, serde_json::json!({}));
        let own = serde_json::json!({
            "set": "trackpad", "feel": { "glide": true, "turnSpeed": 1.5 },
            "inputs": { "trackpad": { "look": ["Alt+drag:0"] } }
        });
        // The names the web side sends and reads.
        let patch: SettingsPatch =
            serde_json::from_value(serde_json::json!({ "graph3dControls": own })).expect("patch");
        let mut settings = Settings {
            graph3d_controls: patch.graph3d_controls.expect("the 3D controls"),
            ..Settings::default()
        };
        sanitize_settings(&mut settings);
        let written = serde_json::to_value(&settings).expect("write");
        assert_eq!(written["graph3dControls"], own);
        let round: Settings = serde_json::from_value(written).expect("read");
        assert_eq!(round.graph3d_controls, own);
        for broken in [
            serde_json::json!(null),
            serde_json::json!("x"),
            serde_json::json!(["x"]),
            serde_json::json!({ "set": "x".repeat(70_000) }),
        ] {
            assert_eq!(sanitize_web_choice(broken), serde_json::json!({}));
        }
    }

    #[test]
    fn keeps_the_choice_for_the_graph_axes_as_it_came() {
        let legacy: Settings =
            serde_json::from_str(r#"{"languageCode":"en"}"#).expect("legacy settings");
        assert_eq!(legacy.graph_axes, serde_json::json!({}));
        let own = serde_json::json!({ "x": "pi", "y": "plain" });
        // The names the web side sends and reads.
        let patch: SettingsPatch =
            serde_json::from_value(serde_json::json!({ "graphAxes": own })).expect("patch");
        let mut settings = Settings {
            graph_axes: patch.graph_axes.expect("the axes"),
            ..Settings::default()
        };
        sanitize_settings(&mut settings);
        let written = serde_json::to_value(&settings).expect("write");
        assert_eq!(written["graphAxes"], own);
        let round: Settings = serde_json::from_value(written).expect("read");
        assert_eq!(round.graph_axes, own);
    }

    #[test]
    fn keeps_the_space_of_3d_graphs_and_whether_tabs_come_back() {
        let legacy: Settings =
            serde_json::from_str(r#"{"languageCode":"en"}"#).expect("legacy settings");
        assert!(legacy.remember_tabs && legacy.graph_space.is_empty());
        assert!(legacy.check_for_updates && legacy.skipped_update.is_empty());
        // The names the web side sends and reads.
        let patch: SettingsPatch = serde_json::from_value(
            serde_json::json!({ "graphSpace": "evening", "rememberTabs": false }),
        )
        .expect("patch");
        let mut settings = Settings {
            graph_space: patch.graph_space.expect("the space"),
            remember_tabs: patch.remember_tabs.expect("the switch"),
            ..Settings::default()
        };
        sanitize_settings(&mut settings);
        let written = serde_json::to_value(&settings).expect("write");
        assert_eq!(written["graphSpace"], "evening");
        assert_eq!(written["rememberTabs"], false);
        settings.graph_space = "x".repeat(33);
        sanitize_settings(&mut settings);
        assert!(settings.graph_space.is_empty());
    }

    #[test]
    fn keeps_hidden_equation_rules_well_formed() {
        let legacy: Settings =
            serde_json::from_str(r#"{"languageCode":"en"}"#).expect("legacy settings");
        assert!(legacy.equation_hidden_rules.is_empty());
        let mut settings = Settings {
            equation_hidden_rules: vec![
                "unused".into(),
                "case-only".into(),
                "unused".into(),
                "Bad Id".into(),
                String::new(),
            ],
            ..Settings::default()
        };
        sanitize_settings(&mut settings);
        assert_eq!(settings.equation_hidden_rules, ["unused", "case-only"]);
        let patch: SettingsPatch =
            serde_json::from_str(r#"{"equationHiddenRules":["look-alike"]}"#).expect("patch");
        assert_eq!(
            patch.equation_hidden_rules.as_deref(),
            Some(&["look-alike".to_string()][..])
        );
        let round: Settings =
            serde_json::from_str(&serde_json::to_string(&settings).expect("write")).expect("read");
        assert_eq!(round.equation_hidden_rules, ["unused", "case-only"]);
        assert_eq!(
            sanitize_hidden_rules((0..300).map(|i| format!("r{i}")).collect()).len(),
            200
        );
    }

    #[test]
    fn sanitizes_language_code_settings() {
        let mut settings = Settings::default();
        assert_eq!(settings.language_code, "en");
        settings.language_code = "ar".into();
        sanitize_settings(&mut settings);
        assert_eq!(settings.language_code, "en");

        assert_eq!(sanitize_language_code("en".into()), "en");
        assert_eq!(sanitize_language_code("fr".into()), "en");
    }

    #[test]
    fn loads_older_settings_files_that_carry_the_settings_g1_strip1_removed() {
        // G1 STRIP1 (2026-12-04) removed the angle unit, the old Equation's answer mode, domain intent and auto-switch,
        // and the complex exact form. Older settings files still load: serde ignores the unknown keys.
        let older: Settings = serde_json::from_str(
            r#"{"languageCode":"en","angleUnit":"grad","outputStyle":"exact","equationAnswerMode":"isolate","equationDomainIntent":"complex","complexExactForm":"cis","autoSwitchToEquation":true,"approxDigits":9}"#,
        )
        .expect("older settings file");
        assert!(matches!(older.output_style, OutputStyle::Exact));
        assert_eq!(older.approx_digits, 9);
        let written = serde_json::to_value(&older).expect("settings json");
        for removed in [
            "angleUnit",
            "equationAnswerMode",
            "equationDomainIntent",
            "complexExactForm",
            "autoSwitchToEquation",
        ] {
            assert!(
                written.get(removed).is_none(),
                "{removed} should not be written back"
            );
        }
        let patch: SettingsPatch =
            serde_json::from_str(r#"{"angleUnit":"rad","approxDigits":7}"#).expect("older patch");
        assert_eq!(patch.approx_digits, Some(7));
    }

    #[test]
    fn loads_older_state_files_that_carry_the_retired_mode_and_variables() {
        // OLD-CODE-REMOVAL (2026-12-04) retired the calculator shell's saved mode and stored variables. A state file
        // that names old Calculus keeps its settings, History and calculator memory, and the next save drops both.
        let storage_dir = unique_test_storage_dir("older-state-file");
        fs::create_dir_all(&storage_dir).expect("temporary state directory");
        let row = serde_json::json!({
            "id": "history.kept",
            "mode": "equation",
            "inputLatex": "x=1",
            "resultDocument": {"version": 7, "outcomeKind": "success", "title": "Result",
                "primary": {"kind": "math", "value": {"canonicalLatex": "1", "mathJson": 1}}, "warnings": []},
            "timestamp": "2026-07-15T00:00:00.000Z"
        });
        let older = serde_json::json!({
            "currentMode": "calculus",
            "settings": {"languageCode": "en", "approxDigits": 9},
            "history": [row.clone()],
            "variableMemory": [{"name": "a", "valueLatex": "2", "numericValue": 2.0}],
            "calculatorMemory": {"version": 1, "currentMode": "calculus"}
        });
        fs::write(storage_dir.join("calculator-state.json"), older.to_string())
            .expect("older state file");

        let state = AppState::load(storage_dir.clone()).expect("older state should load");
        let snapshot = state.state.lock().unwrap().clone();
        assert_eq!(snapshot.settings.approx_digits, 9);
        assert_eq!(load_history_values(&state).unwrap(), vec![row]);
        assert!(load_calculator_memory_value(&state).unwrap().is_some());

        state.save_snapshot(&snapshot).expect("state should save");
        let written: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(storage_dir.join("calculator-state.json"))
                .expect("saved state file"),
        )
        .expect("saved state json");
        assert!(written.get("currentMode").is_none());
        assert!(written.get("variableMemory").is_none());
        fs::remove_dir_all(storage_dir).expect("temporary state should be removed");
    }

    #[test]
    fn preserves_history_extensions_across_native_and_calculator_memory_restart() {
        let storage_dir = unique_test_storage_dir("history-parity");
        let entry = serde_json::json!({
            "id": "history.rich.1",
            "mode": "equation",
            "inputLatex": "x+y=3",
            "calculusScreen": "finiteLimit",
            "calculusSeed": {"bodyLatex": "1/x", "target": "0"},
            "trigSeed": {
                "screen": "periodPhase",
                "request": {"kind": "periodPhase", "expressionLatex": "sin(x)", "variable": "x"}
            },
            "matrixSeed": {"operation": "rankA", "matrixA": [[1.0]]},
            "vectorSeed": {"operation": "normA", "vectorA": [1.0], "angleUnit": "rad"},
            "equationScreen": "symbolic",
            "equationSeed": {"screen": "symbolic", "equationLatex": "x+y=3"},
            "runtimeElapsedMs": 17,
            "replaySnapshot": {"version": 1, "futureReplayField": {"kept": true}},
            "resultDocument": {
                "version": 7,
                "outcomeKind": "success",
                "title": "Solved system",
                "primary": {"kind": "math", "value": {"canonicalLatex": "(x,y)=(1,2)", "mathJson": ["Latex", "(x,y)=(1,2)"]}},
                "details": [{
                    "title": "Verification",
                    "lines": [[{"kind": "math", "math": {"canonicalLatex": "x+y=3", "mathJson": ["Equal", ["Add", "x", "y"], 3]}}]]
                }],
                "systemReadback": {
                    "variables": [{"canonicalLatex": "x", "mathJson": "x"}, {"canonicalLatex": "y", "mathJson": "y"}],
                    "rows": [{"values": [
                        {"canonicalLatex": "1", "mathJson": 1},
                        {"canonicalLatex": "2", "mathJson": 2}
                    ]}],
                    "source": "linear-system"
                },
                "warnings": []
            },
            "futureHistoryExtension": {"version": 2, "payload": [1, 2, 3]},
            "timestamp": "2026-07-11T00:00:00.000Z"
        });
        let calculator_memory = serde_json::json!({
            "version": 1,
            "history": [entry.clone()],
            "futureMemoryExtension": {"version": 3}
        });

        {
            let state = AppState::load(storage_dir.clone()).expect("state should initialize");
            append_history_value(entry.clone(), &state).expect("history should append");
            save_calculator_memory_value(calculator_memory.clone(), &state)
                .expect("calculator memory should save");
        }

        {
            let restarted = AppState::load(storage_dir.clone()).expect("state should restart");
            assert_eq!(
                load_history_values(&restarted).unwrap(),
                vec![entry.clone()]
            );
            assert_eq!(
                load_calculator_memory_value(&restarted).unwrap(),
                Some(calculator_memory)
            );
            delete_history_value("history.rich.1", &restarted)
                .expect("history deletion should persist");
        }

        let restarted = AppState::load(storage_dir.clone()).expect("state should restart again");
        assert!(load_history_values(&restarted).unwrap().is_empty());
        fs::remove_dir_all(storage_dir).expect("temporary state should be removed");
    }

    #[test]
    fn rejects_invalid_or_oversized_history_appends() {
        let storage_dir = unique_test_storage_dir("history-validation");
        let state = AppState::load(storage_dir.clone()).expect("state should initialize");

        let invalid = serde_json::json!({
            "id": "history.invalid",
            "mode": "retired-mode",
            "inputLatex": "1+1",
            "timestamp": "2026-07-11T00:00:00.000Z"
        });
        assert!(append_history_value(invalid, &state).is_err());

        let oversized = serde_json::json!({
            "id": "history.oversized",
            "mode": "calculate",
            "inputLatex": "1+1",
            "futurePayload": "x".repeat(HISTORY_ENTRY_MAX_SERIALIZED_BYTES),
            "timestamp": "2026-07-11T00:00:00.000Z"
        });
        let error =
            append_history_value(oversized, &state).expect_err("oversized history should fail");
        assert!(error.contains("append limit"));
        assert!(load_history_values(&state).unwrap().is_empty());
        fs::remove_dir_all(storage_dir).expect("temporary state should be removed");
    }

    #[test]
    fn sanitizes_sparse_history_without_stripping_extensions_and_keeps_newest_eighty() {
        let mut history = vec![serde_json::json!({"id": "invalid"})];
        history.extend((0..85).map(|index| {
            serde_json::json!({
                "id": format!("history.{index}"),
                "mode": "calculate",
                "inputLatex": format!("{index}+1"),
                "resultDocument": {
                    "version": 7,
                    "outcomeKind": "success",
                    "title": "Result",
                    "primary": {"kind": "math", "value": {"canonicalLatex": format!("{}", index + 1), "mathJson": index + 1}},
                    "warnings": []
                },
                "futureExtension": {"index": index},
                "timestamp": "2026-07-11T00:00:00.000Z"
            })
        }));

        let sanitized = sanitize_history_values(history);
        assert_eq!(sanitized.len(), HISTORY_ENTRY_LIMIT);
        assert_eq!(sanitized[0]["id"], "history.5");
        assert_eq!(sanitized[79]["futureExtension"]["index"], 84);
    }

    #[test]
    fn appends_only_current_schema_seven_rows_and_counts_them() {
        // CANONICAL-RESULT-RETIREMENT1: rows of the retired V1–V6 formats are refused, and so is a newer format the app
        // does not write; the start-up count reads schema 7 only.
        let storage_dir = unique_test_storage_dir("history-current-version");
        let state = AppState::load(storage_dir.clone()).expect("state should initialize");
        let row = |version: u64| {
            serde_json::json!({
                "id": format!("history.v{version}"),
                "mode": "calculate",
                "inputLatex": "1+1",
                "resultDocument": {
                    "version": version,
                    "outcomeKind": "success",
                    "title": "Result",
                    "primary": {"kind": "math", "value": {"canonicalLatex": "2", "mathJson": 2}},
                    "warnings": []
                },
                "timestamp": "2026-07-15T00:00:00.000Z"
            })
        };
        for version in (1..=6).chain([8]) {
            let error = append_history_value(row(version), &state)
                .expect_err("only the current result format may be appended");
            assert!(error.contains("schema 7"), "{error}");
        }
        append_history_value(row(7), &state).expect("the current result format should append");
        let mut retired_field = row(7);
        retired_field["resultStorageMode"] = serde_json::json!("canonical-only-fallback");
        assert!(append_history_value(retired_field, &state).is_err());

        let history = load_history_values(&state).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(current_history_count(&history), 1);
        assert_eq!(
            current_history_count(&[row(1), row(3), row(6), row(7), row(8)]),
            1
        );
        fs::remove_dir_all(storage_dir).expect("temporary state should be removed");
    }

    #[test]
    fn current_schema_seven_history_is_supported_and_clearable() {
        let storage_dir = unique_test_storage_dir("history-schema-seven");
        let state = AppState::load(storage_dir.clone()).expect("state should initialize");
        let entry = serde_json::json!({
            "id": "history.current", "mode": "calculate", "inputLatex": "1+1",
            "resultDocument": { "version": 7, "outcomeKind": "success", "title": "Result",
                "primary": { "kind": "math", "value": { "canonicalLatex": "2", "mathJson": 2 } },
                "warnings": [] },
            "timestamp": "2026-10-06T00:00:00.000Z"
        });
        assert!(!is_future_history_value(&entry));
        append_history_value(entry, &state).expect("current result should append");
        assert_eq!(load_history_values(&state).unwrap().len(), 1);
        clear_history_values(&state).expect("current history should clear");
        assert!(load_history_values(&state).unwrap().is_empty());
        fs::remove_dir_all(storage_dir).expect("temporary state should be removed");
    }

    #[test]
    fn preserves_future_history_rows_through_retention_clear_and_restart() {
        let storage_dir = unique_test_storage_dir("history-future-preservation");
        let future = serde_json::json!({
            "id": "history.future.v8",
            "mode": "calculate",
            "inputLatex": "future()",
            "resultDocument": {
                "version": 8,
                "title": "Future result",
                "payload": ["kept", "verbatim"]
            },
            "timestamp": "2026-07-13T00:00:00.000Z"
        });
        let current = serde_json::json!({
            "id": "history.current",
            "mode": "calculate",
            "inputLatex": "2+2",
            "resultDocument": {
                "version": 7,
                "outcomeKind": "success",
                "title": "Calculate",
                "primary": {"kind": "math", "value": {"canonicalLatex": "4", "mathJson": 4}},
                "warnings": []
            },
            "timestamp": "2026-07-13T00:00:01.000Z"
        });

        {
            let state = AppState::load(storage_dir.clone()).expect("state should initialize");
            replace_history_values(vec![future.clone(), current], &state)
                .expect("mixed-version ledger should persist");
            clear_history_values(&state).expect("clear should preserve future rows");
            assert_eq!(load_history_values(&state).unwrap(), vec![future.clone()]);
        }

        let restarted = AppState::load(storage_dir.clone()).expect("state should restart");
        assert_eq!(load_history_values(&restarted).unwrap(), vec![future]);
        fs::remove_dir_all(storage_dir).expect("temporary state should be removed");
    }
}

#[tauri::command]
fn boot_app(state: State<'_, AppState>) -> Result<AppBootstrap, String> {
    let snapshot = state
        .state
        .lock()
        .map_err(|_| "Calculator state is currently unavailable.".to_string())?
        .clone();

    Ok(AppBootstrap {
        settings: snapshot.settings,
        history_count: current_history_count(&snapshot.history),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

#[tauri::command]
fn save_settings(patch: SettingsPatch, state: State<'_, AppState>) -> Result<Settings, String> {
    let mut snapshot = state
        .state
        .lock()
        .map_err(|_| "Calculator state is currently unavailable.".to_string())?;

    if let Some(output_style) = patch.output_style {
        snapshot.settings.output_style = output_style;
    }
    if let Some(language_code) = patch.language_code {
        snapshot.settings.language_code = sanitize_language_code(language_code);
    }
    if let Some(math_notation_display) = patch.math_notation_display {
        snapshot.settings.math_notation_display = math_notation_display;
    }
    if let Some(history_enabled) = patch.history_enabled {
        snapshot.settings.history_enabled = history_enabled;
    }
    if let Some(remember_tabs) = patch.remember_tabs {
        snapshot.settings.remember_tabs = remember_tabs;
    }
    if let Some(check_for_updates) = patch.check_for_updates {
        snapshot.settings.check_for_updates = check_for_updates;
    }
    if let Some(skipped_update) = patch.skipped_update {
        snapshot.settings.skipped_update = updates::well_formed_version(skipped_update);
    }
    if let Some(calculator_memory_enabled) = patch.calculator_memory_enabled {
        snapshot.settings.calculator_memory_enabled = calculator_memory_enabled;
    }
    if let Some(equation_hidden_rules) = patch.equation_hidden_rules {
        snapshot.settings.equation_hidden_rules = sanitize_hidden_rules(equation_hidden_rules);
    }
    if let Some(graph3d_controls) = patch.graph3d_controls {
        snapshot.settings.graph3d_controls = sanitize_web_choice(graph3d_controls);
    }
    if let Some(graph_axes) = patch.graph_axes {
        snapshot.settings.graph_axes = sanitize_web_choice(graph_axes);
    }
    if let Some(graph_space) = patch.graph_space {
        snapshot.settings.graph_space = graph_space;
    }
    if let Some(graph_horizon_line) = patch.graph_horizon_line {
        snapshot.settings.graph_horizon_line = graph_horizon_line;
    }
    if let Some(history_page_notation_mode) = patch.history_page_notation_mode {
        snapshot.settings.history_page_notation_mode = history_page_notation_mode;
    }
    if let Some(notebook) = patch.notebook {
        snapshot.settings.notebook = sanitize_web_choice(notebook);
    }
    if let Some(graph_gpu_rendering) = patch.graph_gpu_rendering {
        snapshot.settings.graph_gpu_rendering = if graph_gpu_rendering == "off" {
            "off".into()
        } else {
            "auto".into()
        };
    }
    if let Some(calculator_memory_autosave_mode) = patch.calculator_memory_autosave_mode {
        snapshot.settings.calculator_memory_autosave_mode =
            if calculator_memory_autosave_mode == "interval" {
                "interval".into()
            } else {
                "settled".into()
            };
    }
    if let Some(calculator_memory_autosave_interval_seconds) =
        patch.calculator_memory_autosave_interval_seconds
    {
        snapshot
            .settings
            .calculator_memory_autosave_interval_seconds =
            calculator_memory_autosave_interval_seconds.max(20);
    }
    if let Some(ui_scale) = patch.ui_scale {
        snapshot.settings.ui_scale = ui_scale;
    }
    if let Some(math_scale) = patch.math_scale {
        snapshot.settings.math_scale = math_scale;
    }
    if let Some(result_scale) = patch.result_scale {
        snapshot.settings.result_scale = result_scale;
    }
    if let Some(high_contrast) = patch.high_contrast {
        snapshot.settings.high_contrast = high_contrast;
    }
    if let Some(symbolic_display_mode) = patch.symbolic_display_mode {
        snapshot.settings.symbolic_display_mode = symbolic_display_mode;
    }
    if let Some(flatten_nested_roots_when_safe) = patch.flatten_nested_roots_when_safe {
        snapshot.settings.flatten_nested_roots_when_safe = flatten_nested_roots_when_safe;
    }
    if let Some(approx_digits) = patch.approx_digits {
        snapshot.settings.approx_digits = approx_digits.clamp(0, 20);
    }
    if let Some(numeric_notation_mode) = patch.numeric_notation_mode {
        snapshot.settings.numeric_notation_mode = numeric_notation_mode;
    }
    if let Some(scientific_notation_style) = patch.scientific_notation_style {
        snapshot.settings.scientific_notation_style = scientific_notation_style;
    }
    if let Some(detailed_facts_enabled) = patch.detailed_facts_enabled {
        snapshot.settings.detailed_facts_enabled = detailed_facts_enabled;
    }

    let settings = snapshot.settings.clone();
    let clone = snapshot.clone();
    drop(snapshot);
    state.save_snapshot(&clone)?;
    Ok(settings)
}

#[tauri::command]
fn append_history(entry: serde_json::Value, state: State<'_, AppState>) -> Result<(), String> {
    append_history_value(entry, &state)
}

#[tauri::command]
fn load_history(state: State<'_, AppState>) -> Result<Vec<serde_json::Value>, String> {
    load_history_values(&state)
}

#[tauri::command]
fn replace_history(
    entries: Vec<serde_json::Value>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    replace_history_values(entries, &state)
}

#[tauri::command]
fn clear_history(state: State<'_, AppState>) -> Result<(), String> {
    clear_history_values(&state)
}

#[tauri::command]
fn delete_history_entry(id: String, state: State<'_, AppState>) -> Result<(), String> {
    delete_history_value(&id, &state)
}

#[tauri::command]
fn load_calculator_memory(state: State<'_, AppState>) -> Result<Option<serde_json::Value>, String> {
    load_calculator_memory_value(&state)
}

#[tauri::command]
fn save_calculator_memory(
    snapshot: serde_json::Value,
    state: State<'_, AppState>,
) -> Result<Option<serde_json::Value>, String> {
    save_calculator_memory_value(snapshot, &state)
}

#[tauri::command]
fn clear_calculator_memory(state: State<'_, AppState>) -> Result<(), String> {
    let mut snapshot = state
        .state
        .lock()
        .map_err(|_| "Calculator state is currently unavailable.".to_string())?;
    snapshot.calculator_memory = None;
    let clone = snapshot.clone();
    drop(snapshot);
    state.save_snapshot(&clone)
}

/// Per-app cache root for the desktop webview process tree on Linux.
///
/// Newer fontconfig builds bundled by other applications (observed with
/// Google Chrome 154) rewrite the shared user font cache with `cache-9`
/// symlinks to their `cache-12` files. The system fontconfig used by
/// WebKitGTK then hangs the webview before the page loads (a blank window).
/// Giving Calcwiz its own `XDG_CACHE_HOME` keeps fontconfig, GStreamer, and
/// shader caches private to the app; only a one-time rebuild is paid.
fn isolated_cache_home(
    xdg_cache_home: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    let base = xdg_cache_home
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| home.map(|home| PathBuf::from(home).join(".cache")))?;
    Some(base.join("com.ahmed.calcwizdesktop").join("runtime"))
}

#[cfg(target_os = "linux")]
fn isolate_linux_runtime_caches() {
    let Some(cache_home) =
        isolated_cache_home(std::env::var_os("XDG_CACHE_HOME"), std::env::var_os("HOME"))
    else {
        return;
    };
    if fs::create_dir_all(&cache_home).is_ok() {
        // Runs before Tauri, GTK, or WebKit start any threads or child processes.
        std::env::set_var("XDG_CACHE_HOME", &cache_home);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    isolate_linux_runtime_caches();
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        // SPONSOR1: opens the support pages in the system browser.
        // capabilities/default.json allows only those two addresses and the releases page.
        .plugin(tauri_plugin_opener::init())
        // RELEASE4: optional updates. The page has no permission for the plugin's own commands; it uses `updates` only.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .setup(|app| {
            let storage_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| tauri::Error::Io(std::io::Error::other(error.to_string())))?;

            app.manage(
                AppState::load(storage_dir)
                    .map_err(|error| tauri::Error::Io(std::io::Error::other(error)))?,
            );
            let notebook_storage_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| tauri::Error::Io(std::io::Error::other(error.to_string())))?
                .join("notebook-library");
            app.manage(
                notebook_storage::NotebookStorage::load(notebook_storage_dir)
                    .map_err(|error| tauri::Error::Io(std::io::Error::other(error)))?,
            );
            app.manage(updates::Updates::default());
            app.manage(closing::Closing::default());
            app.manage(freezing::PageWatch::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            boot_app,
            save_settings,
            append_history,
            load_history,
            replace_history,
            clear_history,
            delete_history_entry,
            load_calculator_memory,
            save_calculator_memory,
            clear_calculator_memory,
            notebook_storage::notebook_list_records,
            notebook_storage::notebook_load_record,
            notebook_storage::notebook_load_raw_recovery,
            notebook_storage::notebook_save_record,
            notebook_storage::notebook_delete_record,
            notebook_storage::notebook_put_asset,
            notebook_storage::notebook_begin_asset_upload,
            notebook_storage::notebook_append_asset_upload,
            notebook_storage::notebook_finish_asset_upload,
            notebook_storage::notebook_abort_asset_upload,
            notebook_storage::notebook_begin_export_save,
            notebook_storage::notebook_append_export_save,
            notebook_storage::notebook_finish_export_save,
            notebook_storage::notebook_abort_export_save,
            notebook_storage::notebook_load_asset,
            notebook_storage::notebook_delete_asset,
            notebook_storage::notebook_resolve_asset_url,
            notebook_storage::notebook_export_package,
            notebook_storage::notebook_inspect_package,
            notebook_storage::notebook_import_package,
            notebook_storage::notebook_list_versions,
            notebook_storage::notebook_save_version,
            notebook_storage::notebook_move_record_to_trash,
            notebook_storage::notebook_list_trash,
            notebook_storage::notebook_restore_record_from_trash,
            notebook_storage::notebook_delete_record_permanently,
            ooe::commands::ooe_list_builtin_plans,
            ooe::commands::ooe_list_builtin_hosts,
            ooe::commands::ooe_get_builtin_plan,
            ooe::commands::ooe_get_builtin_host,
            ooe::commands::ooe_validate_plan,
            updates::check_for_update,
            updates::install_update,
            updates::cancel_update,
            updates::restart_after_update,
            closing::saved_before_close,
            freezing::page_answers,
            freezing::page_rests
        ])
        .on_window_event(closing::on_window_event)
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
