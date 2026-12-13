// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A source check for Tauri commands (DEPS-SECURITY1 gate 5).
//!
//! Tauri runs a synchronous `#[tauri::command]` on the main thread. A dialog
//! plugin `blocking_*` call waits for a dialog that only the main thread can
//! show, so calling one from a synchronous command freezes the whole app: every
//! Notebook export did, until `notebook_begin_export_save` became `async`.
//! This test reads the crate's sources and fails if any synchronous command
//! calls a blocking dialog API again.

use std::{
    fs,
    path::{Path, PathBuf},
};

/// The dialog plugin's calls that wait for the user.
const BLOCKING_DIALOG_CALLS: [&str; 6] = [
    ".blocking_save_file(",
    ".blocking_pick_file(",
    ".blocking_pick_files(",
    ".blocking_pick_folder(",
    ".blocking_pick_folders(",
    ".blocking_show(",
];

const COMMAND_ATTRIBUTE: &str = "#[tauri::command";

struct Command {
    file: PathBuf,
    name: String,
    is_async: bool,
    body: String,
}

fn source_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let mut entries = fs::read_dir(dir)
        .expect("source directory should be readable")
        .map(|entry| entry.expect("source entry should be readable").path())
        .collect::<Vec<_>>();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            source_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs")
            && path
                .file_name()
                .is_some_and(|name| name != "command_threads.rs")
        {
            files.push(path);
        }
    }
}

/// The text from `open` (a `{`) to its matching `}`, skipping string literals.
fn braced_body(text: &str, open: usize) -> &str {
    let bytes = text.as_bytes();
    let (mut depth, mut index, mut in_string) = (0usize, open, false);
    while index < bytes.len() {
        match bytes[index] {
            b'\\' if in_string => index += 1,
            b'"' => in_string = !in_string,
            b'{' if !in_string => depth += 1,
            b'}' if !in_string => {
                depth -= 1;
                if depth == 0 {
                    return &text[open..=index];
                }
            }
            _ => {}
        }
        index += 1;
    }
    panic!("a command body has no closing brace");
}

fn commands_in(file: &Path) -> Vec<Command> {
    let text = fs::read_to_string(file).expect("source file should be readable");
    let mut commands = Vec::new();
    let mut search = 0;
    while let Some(found) = text[search..].find(COMMAND_ATTRIBUTE) {
        let attribute = search + found;
        let fn_at = attribute
            + text[attribute..]
                .find("fn ")
                .expect("a command attribute should precede a function");
        let header = &text[attribute..fn_at];
        let name_start = fn_at + "fn ".len();
        let name_end = name_start
            + text[name_start..]
                .find(|character: char| !(character.is_alphanumeric() || character == '_'))
                .expect("a command should have a name");
        let open = fn_at
            + text[fn_at..]
                .find('{')
                .expect("a command should have a body");
        commands.push(Command {
            file: file.to_path_buf(),
            name: text[name_start..name_end].to_string(),
            is_async: header.split_whitespace().any(|word| word == "async"),
            body: braced_body(&text, open).to_string(),
        });
        search = open;
    }
    commands
}

fn all_commands() -> Vec<Command> {
    let mut files = Vec::new();
    source_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    files.iter().flat_map(|file| commands_in(file)).collect()
}

#[test]
fn synchronous_commands_never_wait_for_a_dialog() {
    let commands = all_commands();
    // A scanner that finds nothing would pass vacuously. 41 commands since OLD-CODE-REMOVAL (2026-12-04) removed the
    // calculator shell's 11.
    assert!(
        commands.len() >= 40,
        "only {} commands found; the scanner is broken",
        commands.len()
    );
    let export = commands
        .iter()
        .find(|command| command.name == "notebook_begin_export_save")
        .expect("the export save command should be found");
    assert!(export.body.contains(".blocking_save_file("));

    let offenders = commands
        .iter()
        .filter(|command| {
            !command.is_async
                && BLOCKING_DIALOG_CALLS
                    .iter()
                    .any(|call| command.body.contains(call))
        })
        .map(|command| format!("{} in {}", command.name, command.file.display()))
        .collect::<Vec<_>>();
    assert!(
        offenders.is_empty(),
        "synchronous commands run on the main thread, so a blocking dialog there \
         freezes the app; make these `async` or use the callback API: {offenders:?}"
    );
}
