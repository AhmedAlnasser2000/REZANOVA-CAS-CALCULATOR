// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Optional updates of the desktop app (RELEASE4, docs/architecture/app-shell/release4-updater-spec.md).
//!
//! The page can ask for a check, start or cancel an install, and restart after one. It never names an address, a
//! file or a key: those come from tauri.conf.json. Tauri's updater plugin checks the signature, which covers the
//! version number too, before the old file is touched.

use serde::Serialize;
use std::{sync::Mutex, time::Duration};
use tauri::{ipc::Channel, utils::config::PluginConfig, AppHandle, Runtime, State};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

#[cfg(test)]
mod tests;

const CHECK_TIMEOUT: Duration = Duration::from_secs(20);

type StopDownload = Box<dyn Fn() + Send>;

/// What the last check offered, the running download, and whether an update is installed and waits for a restart.
#[derive(Default)]
pub struct Updates {
    offered: Mutex<Option<Update>>,
    stop_download: Mutex<Option<StopDownload>>,
    installed: Mutex<bool>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheck {
    /// The version that runs now.
    current: String,
    /// The newer version, if there is one.
    available: Option<String>,
    /// Whether this package can replace itself (the AppImage). The others open the download page.
    installs_itself: bool,
}

/// Why a check or an install did not work. The page has one sentence for each.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateFailure {
    /// No answer: no internet, or the server is down.
    Unreachable,
    /// An answer that names no version for this computer.
    Unreadable,
    /// The file's signature is missing, not the owner's, or for another version.
    Untrusted,
    /// The app's own file could not be replaced.
    NotWritable,
    Cancelled,
    /// Nothing was offered, or an install already runs.
    NotReady,
}

impl From<Error> for UpdateFailure {
    fn from(error: Error) -> Self {
        log::warn!("update: {error}");
        match error {
            Error::Reqwest(error) if error.is_decode() => Self::Unreadable,
            Error::Reqwest(_) | Error::Network(_) | Error::ReleaseNotFound => Self::Unreachable,
            Error::Minisign(_)
            | Error::Base64(_)
            | Error::SignatureUtf8(_)
            | Error::SignedVersionMismatch { .. }
            | Error::MissingSignedVersion
            | Error::InvalidUpdaterFormat => Self::Untrusted,
            Error::Io(_)
            | Error::TempDirNotOnSameMountPoint
            | Error::TempDirNotFound
            | Error::PreviousAppNotRestored(_) => Self::NotWritable,
            _ => Self::Unreadable,
        }
    }
}

/// A version number as the version file writes it, or nothing.
pub fn well_formed_version(version: String) -> String {
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+');
    if version.len() <= 64 && version.chars().all(allowed) {
        version
    } else {
        String::new()
    }
}

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Only the AppImage replaces its own file, and only when this build knows the owner's public key.
fn installs_itself<R: Runtime>(app: &AppHandle<R>) -> bool {
    knows_the_owners_key(&app.config().plugins) && is_app_image(app)
}

fn knows_the_owners_key(plugins: &PluginConfig) -> bool {
    let key = plugins
        .0
        .get("updater")
        .and_then(|it| it["pubkey"].as_str());
    key.is_some_and(|key| !key.is_empty())
}

#[cfg(target_os = "linux")]
fn is_app_image<R: Runtime>(app: &AppHandle<R>) -> bool {
    use tauri::{
        utils::{config::BundleType, platform::bundle_type},
        Manager,
    };
    app.env().appimage.is_some() && matches!(bundle_type(), Some(BundleType::AppImage))
}

#[cfg(not(target_os = "linux"))]
fn is_app_image<R: Runtime>(_app: &AppHandle<R>) -> bool {
    false
}

async fn check<R: Runtime>(app: &AppHandle<R>) -> Result<Option<Update>, UpdateFailure> {
    let updater = app.updater_builder().timeout(CHECK_TIMEOUT).build()?;
    Ok(updater.check().await?)
}

/// Downloads the offered file, checks its signature and puts it in the old file's place.
async fn install(
    update: Update,
    updates: &Updates,
    progress: impl FnMut(usize, Option<u64>) + Send + 'static,
) -> Result<(), UpdateFailure> {
    let download = {
        let mut stop_download = lock(&updates.stop_download);
        if stop_download.is_some() {
            return Err(UpdateFailure::NotReady);
        }
        let offered = update.clone();
        let download =
            tauri::async_runtime::spawn(async move { offered.download(progress, || {}).await });
        let running = download.inner().abort_handle();
        *stop_download = Some(Box::new(move || running.abort()));
        download
    };
    let downloaded = download.await;
    // From here on the file is replaced, and Cancel has nothing left to stop.
    *lock(&updates.stop_download) = None;
    let bytes = downloaded.map_err(|_| UpdateFailure::Cancelled)??;
    tauri::async_runtime::spawn_blocking(move || update.install(bytes))
        .await
        .map_err(|_| UpdateFailure::NotWritable)??;
    *lock(&updates.offered) = None;
    *lock(&updates.installed) = true;
    Ok(())
}

#[tauri::command]
pub async fn check_for_update<R: Runtime>(
    app: AppHandle<R>,
    updates: State<'_, Updates>,
) -> Result<UpdateCheck, UpdateFailure> {
    let update = check(&app).await?;
    let available = update.as_ref().map(|update| update.version.clone());
    *lock(&updates.offered) = update;
    Ok(UpdateCheck {
        current: app.package_info().version.to_string(),
        available,
        installs_itself: installs_itself(&app),
    })
}

/// How much of the file has arrived, in whole percent; sent only when the number changes.
#[tauri::command]
pub async fn install_update<R: Runtime>(
    app: AppHandle<R>,
    updates: State<'_, Updates>,
    progress: Channel<u8>,
) -> Result<(), UpdateFailure> {
    let offered = lock(&updates.offered).clone();
    let update = offered
        .filter(|_| installs_itself(&app))
        .ok_or(UpdateFailure::NotReady)?;
    let (mut received, mut told) = (0u64, 0u8);
    install(update, &updates, move |bytes, total| {
        received += bytes as u64;
        let Some(total) = total.filter(|total| *total > 0) else {
            return;
        };
        let percent = (received.saturating_mul(100) / total).min(100) as u8;
        if percent != told {
            told = percent;
            let _ = progress.send(percent);
        }
    })
    .await
}

#[tauri::command]
pub fn cancel_update(updates: State<'_, Updates>) {
    if let Some(stop) = lock(&updates.stop_download).as_ref() {
        stop();
    }
}

/// Starts the new version. Without an installed update this does nothing.
#[tauri::command]
pub fn restart_after_update<R: Runtime>(app: AppHandle<R>, updates: State<'_, Updates>) {
    if *lock(&updates.installed) {
        app.request_restart();
    }
}
