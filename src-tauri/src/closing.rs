// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Closing the window without losing the last words (RELEASE4).
//!
//! A closing WebKitGTK window ends the page before it can save. So the window is hidden first, the page is asked to
//! save (src/app/runtime/desktop-close.ts), and the window goes when the page answers. A page that is frozen or was
//! never drawn does not answer, so the wait ends by itself.

use std::{
    sync::{
        mpsc::{channel, Receiver, Sender},
        Mutex,
    },
    time::Duration,
};
use tauri::{Emitter, Manager, Runtime, State, Window, WindowEvent};

const WAIT_AT_MOST: Duration = Duration::from_secs(3);

/// The window that is closing waits on this for the page's answer.
#[derive(Default)]
pub struct Closing(Mutex<Option<Sender<()>>>);

impl Closing {
    /// What to wait on, or nothing when the window is closing already.
    fn begin(&self) -> Option<Receiver<()>> {
        let mut closing = self.0.lock().ok()?;
        if closing.is_some() {
            return None;
        }
        let (saved, wait) = channel();
        *closing = Some(saved);
        Some(wait)
    }

    fn saved(&self) {
        if let Some(saved) = self.0.lock().ok().as_deref().and_then(Option::as_ref) {
            let _ = saved.send(());
        }
    }
}

pub fn on_window_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    api.prevent_close();
    let Some(saved) = window.state::<Closing>().begin() else {
        return;
    };
    let _ = window.hide();
    let _ = window.emit("save-before-close", ());
    let window = window.clone();
    std::thread::spawn(move || {
        let _ = saved.recv_timeout(WAIT_AT_MOST);
        let _ = window.destroy();
    });
}

/// The page has saved everything; the window may go.
#[tauri::command]
pub fn saved_before_close(closing: State<'_, Closing>) {
    closing.saved();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::RecvTimeoutError;

    #[test]
    fn a_window_closes_once_and_waits_for_the_page() {
        let closing = Closing::default();
        closing.saved(); // An answer nobody asked for changes nothing.
        let wait = closing.begin().expect("the first request waits");
        assert!(closing.begin().is_none(), "a second click starts nothing");
        assert_eq!(
            wait.recv_timeout(Duration::from_millis(20)),
            Err(RecvTimeoutError::Timeout)
        );
        closing.saved();
        assert_eq!(wait.recv_timeout(Duration::from_millis(20)), Ok(()));
    }
}
