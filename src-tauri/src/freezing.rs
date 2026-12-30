// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A page that has stopped answering (owner's decision, 2026-12-30: after eight seconds the user is told).
//!
//! The page says every second that it answers (src/lib/freeze-watch/watch-page.ts). When it has been silent for eight,
//! a window of the system's own asks whether to reload: the page's own buttons hear nothing while it is frozen.
//! Reloading starts the app again, which ends the frozen page's process with it.

use serde::Deserialize;
use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

const LOOK_EVERY: Duration = Duration::from_secs(1);
/// Silent looks before the user is asked. Looks are counted, not time: a computer that slept missed both sides.
const SILENT_LOOKS: u32 = 8;

/// What the window says. The page sends it, because the app's words live with its languages.
#[derive(Debug, Clone, Deserialize)]
pub struct Words {
    title: String,
    body: String,
    reload: String,
    wait: String,
}

#[derive(Default)]
pub struct PageWatch(Mutex<Watch>);

#[derive(Default)]
struct Watch {
    /// The looks since the page last answered; nothing while it is out of sight or was never drawn.
    silent: Option<u32>,
    words: Option<Words>,
    asking: bool,
    looking: bool,
}

impl Watch {
    /// The page answers. True the first time, when somebody has to start looking.
    fn answers(&mut self, words: Words) -> bool {
        self.silent = Some(0);
        self.words = Some(words);
        !std::mem::replace(&mut self.looking, true)
    }

    /// One look at the page: the words to ask with, when it has been silent too long and nobody asked yet.
    fn look(&mut self) -> Option<Words> {
        let silent = self.silent.as_mut()?;
        *silent += 1;
        if *silent < SILENT_LOOKS || self.asking {
            return None;
        }
        self.asking = true;
        self.words.clone()
    }

    /// The user wants to wait: the next question comes after another eight silent looks.
    fn wait(&mut self) {
        self.asking = false;
        self.silent = self.silent.map(|_| 0);
    }
}

impl PageWatch {
    fn lock(&self) -> MutexGuard<'_, Watch> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn keep_looking<R: Runtime>(app: AppHandle<R>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(LOOK_EVERY);
        let Some(words) = app.state::<PageWatch>().lock().look() else {
            continue;
        };
        log::warn!("the page has stopped answering");
        let asked = app.clone();
        app.dialog()
            .message(words.body)
            .title(words.title)
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::OkCancelCustom(
                words.reload,
                words.wait,
            ))
            .show(move |reload| {
                if reload {
                    asked.request_restart();
                } else {
                    asked.state::<PageWatch>().lock().wait();
                }
            });
    });
}

#[tauri::command]
pub fn page_answers<R: Runtime>(app: AppHandle<R>, watch: State<'_, PageWatch>, words: Words) {
    let first = watch.lock().answers(words);
    if first {
        keep_looking(app);
    }
}

/// The page is out of sight, where WebKitGTK slows it down on purpose: nobody waits for it.
#[tauri::command]
pub fn page_rests(watch: State<'_, PageWatch>) {
    watch.lock().silent = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Words {
        Words {
            title: "title".into(),
            body: "body".into(),
            reload: "Reload".into(),
            wait: "Wait".into(),
        }
    }

    fn asked_in(watch: &mut Watch, looks: u32) -> usize {
        (0..looks).filter(|_| watch.look().is_some()).count()
    }

    #[test]
    fn asks_once_after_eight_silent_seconds_and_again_only_after_wait() {
        let mut watch = Watch::default();
        assert!(
            watch.answers(words()),
            "the first answer starts the looking"
        );
        assert!(!watch.answers(words()), "later ones do not");
        assert_eq!(asked_in(&mut watch, 7), 0);
        assert_eq!(asked_in(&mut watch, 1), 1);
        assert_eq!(asked_in(&mut watch, 60), 0, "the question is still open");
        watch.wait();
        assert_eq!(asked_in(&mut watch, 7), 0);
        assert_eq!(asked_in(&mut watch, 1), 1);
    }

    #[test]
    fn a_page_that_answers_or_is_out_of_sight_is_left_alone() {
        let mut watch = Watch::default();
        assert_eq!(asked_in(&mut watch, 60), 0, "never drawn");
        for _ in 0..60 {
            watch.answers(words());
            assert_eq!(asked_in(&mut watch, 1), 0);
        }
        watch.silent = None;
        assert_eq!(asked_in(&mut watch, 60), 0);
    }
}
