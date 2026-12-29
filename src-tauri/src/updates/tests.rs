// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The files in tests/fixtures/updates are signed with a throwaway key whose secret half was deleted.

use super::*;
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
};
use tauri::{
    async_runtime::block_on,
    test::{mock_builder, mock_context, noop_assets, MockRuntime},
    App,
};

fn fixture(name: &str) -> Vec<u8> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/updates");
    fs::read(dir.join(name)).expect("the fixture")
}

fn text(name: &str) -> String {
    String::from_utf8(fixture(name)).expect("text")
}

/// Answers every request from the list, by path; anything else gets a web page, as the site itself answers.
fn serve(files: Vec<(&'static str, Vec<u8>)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let address = format!("http://{}", listener.local_addr().expect("an address"));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut request = [0u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let line = String::from_utf8_lossy(&request[..read]).into_owned();
            let path = line.split_whitespace().nth(1).unwrap_or("/").to_string();
            let page = b"<!doctype html><title>REZANOVA</title>".to_vec();
            let body = files
                .iter()
                .find(|(name, _)| path == format!("/{name}"))
                .map_or(page, |(_, body)| body.clone());
            let head = format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        }
    });
    address
}

/// An app at version 0.4.0 that asks `endpoint`.
fn app_asking(endpoint: &str) -> App<MockRuntime> {
    let mut context = mock_context(noop_assets());
    context.package_info_mut().version = "0.4.0".parse().expect("a version");
    context.config_mut().plugins.0.insert(
        "updater".into(),
        serde_json::json!({
            "endpoints": [endpoint],
            "pubkey": text("owner.pub"),
            "requireSignedVersion": true,
            "dangerousInsecureTransportProtocol": true,
        }),
    );
    mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)
        .expect("the app")
}

/// The version file announces `version`, with `file` and `signature` behind it.
fn offered(version: &str, file: &str, signature: &str) -> Result<Option<Update>, UpdateFailure> {
    offered_bytes(version, fixture(file), signature)
}

fn offered_bytes(
    version: &str,
    bytes: Vec<u8>,
    signature: &str,
) -> Result<Option<Update>, UpdateFailure> {
    let files = serve(vec![("app.AppImage", bytes)]);
    let version_file = serde_json::json!({
        "version": version,
        "platforms": { format!("linux-{}", std::env::consts::ARCH): {
            "url": format!("{files}/app.AppImage"),
            "signature": text(signature),
        } },
    });
    let site = serve(vec![("latest.json", version_file.to_string().into_bytes())]);
    let app = app_asking(&format!("{site}/latest.json"));
    block_on(check(app.handle()))
}

/// An "installed" app file in a folder of its own.
struct Installed(PathBuf);

impl Installed {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("rezanova-update-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).expect("a folder");
        fs::write(dir.join("REZANOVA.AppImage"), b"the old version").expect("the old app");
        Self(dir)
    }
    fn file(&self) -> PathBuf {
        self.0.join("REZANOVA.AppImage")
    }
    fn bytes(&self) -> Vec<u8> {
        fs::read(self.file()).expect("the app file")
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Offers the file to an installed app and installs it there.
fn install_into(
    installed: &Installed,
    version: &str,
    bytes: Vec<u8>,
    signature: &str,
) -> Result<(), UpdateFailure> {
    let files = serve(vec![("app.AppImage", bytes)]);
    let version_file = serde_json::json!({
        "version": version,
        "platforms": { format!("linux-{}", std::env::consts::ARCH): {
            "url": format!("{files}/app.AppImage"),
            "signature": text(signature),
        } },
    });
    let site = serve(vec![("latest.json", version_file.to_string().into_bytes())]);
    let app = app_asking(&format!("{site}/latest.json"));
    let updates = Updates::default();
    let result = block_on(async {
        let update = app
            .updater_builder()
            .executable_path(installed.file())
            .build()?
            .check()
            .await?
            .expect("an update");
        install(update, &updates, |_, _| {}).await
    });
    assert_eq!(*lock(&updates.installed), result.is_ok());
    assert!(lock(&updates.stop_download).is_none());
    result
}

#[test]
fn offers_only_a_newer_version() {
    let version_of = |version| {
        offered(version, "app-0.5.0.AppImage", "app-0.5.0.sig")
            .expect("an answer")
            .map(|update| update.version)
    };
    assert_eq!(version_of("0.5.0").as_deref(), Some("0.5.0"));
    assert_eq!(version_of("0.4.0"), None);
    assert_eq!(version_of("0.3.0"), None);
}

#[test]
fn says_why_a_check_failed() {
    let page_instead = serve(vec![]);
    let app = app_asking(&format!("{page_instead}/latest.json"));
    assert_eq!(
        block_on(check(app.handle())).err(),
        Some(UpdateFailure::Unreadable)
    );

    let closed = TcpListener::bind("127.0.0.1:0").expect("a port");
    let address = closed.local_addr().expect("an address");
    drop(closed);
    let app = app_asking(&format!("http://{address}/latest.json"));
    assert_eq!(
        block_on(check(app.handle())).err(),
        Some(UpdateFailure::Unreachable)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn replaces_the_app_file_with_the_signed_one() {
    let installed = Installed::new();
    let new = fixture("app-0.5.0.AppImage");
    assert_eq!(
        install_into(&installed, "0.5.0", new.clone(), "app-0.5.0.sig"),
        Ok(())
    );
    assert_eq!(installed.bytes(), new);
}

#[cfg(target_os = "linux")]
#[test]
fn refuses_what_the_owner_did_not_sign_and_keeps_the_old_app() {
    let mut changed = fixture("app-0.5.0.AppImage");
    *changed.last_mut().expect("a byte") ^= 1;
    let cases = [
        ("a changed file", "0.5.0", changed, "app-0.5.0.sig"),
        (
            "another key",
            "0.5.0",
            fixture("app-0.5.0.AppImage"),
            "app-0.5.0-other-key.sig",
        ),
        (
            "an old file under a new number",
            "0.5.0",
            fixture("app-0.4.9.AppImage"),
            "app-0.4.9.sig",
        ),
        (
            "a signature without a version",
            "0.5.0",
            fixture("app-0.5.0.AppImage"),
            "app-0.5.0-without-version.sig",
        ),
    ];
    for (what, version, bytes, signature) in cases {
        let installed = Installed::new();
        assert_eq!(
            install_into(&installed, version, bytes, signature),
            Err(UpdateFailure::Untrusted),
            "{what}"
        );
        assert_eq!(installed.bytes(), b"the old version", "{what}");
    }
}

#[test]
fn a_download_can_be_cancelled_and_leaves_nothing_behind() {
    // A server that promises a file and never sends it.
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let files = format!("http://{}", listener.local_addr().expect("an address"));
    let (asked, was_asked) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("a request");
        let _ = stream.read(&mut [0u8; 4096]);
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 1000\r\n\r\nstart");
        asked.send(()).expect("the test waits");
        std::thread::sleep(Duration::from_secs(30));
    });
    let version_file = serde_json::json!({
        "version": "0.5.0",
        "platforms": { format!("linux-{}", std::env::consts::ARCH): {
            "url": format!("{files}/app.AppImage"), "signature": text("app-0.5.0.sig"),
        } },
    });
    let site = serve(vec![("latest.json", version_file.to_string().into_bytes())]);
    let app = app_asking(&format!("{site}/latest.json"));
    let update = block_on(check(app.handle()))
        .expect("an answer")
        .expect("an update");

    let updates = std::sync::Arc::new(Updates::default());
    let running = {
        let updates = updates.clone();
        let update = update.clone();
        tauri::async_runtime::spawn(async move { install(update, &updates, |_, _| {}).await })
    };
    was_asked
        .recv_timeout(Duration::from_secs(20))
        .expect("the download started");
    // A second click while it runs starts nothing.
    assert_eq!(
        block_on(install(update, &updates, |_, _| {})),
        Err(UpdateFailure::NotReady)
    );
    let stop = lock(&updates.stop_download);
    stop.as_ref().expect("a running download")();
    drop(stop);
    assert_eq!(
        block_on(running).expect("no panic"),
        Err(UpdateFailure::Cancelled)
    );
    assert!(!*lock(&updates.installed));
    assert!(lock(&updates.stop_download).is_none());
}

#[test]
fn a_build_without_the_owners_key_never_replaces_itself() {
    let with_key = |key: &str| {
        let updater = serde_json::json!({ "pubkey": key });
        PluginConfig([("updater".to_string(), updater)].into_iter().collect())
    };
    assert!(knows_the_owners_key(&with_key(&text("owner.pub"))));
    assert!(!knows_the_owners_key(&with_key("")));
    assert!(!knows_the_owners_key(&PluginConfig::default()));
    // This test program is no AppImage, so it opens the download page.
    let app = app_asking("http://127.0.0.1:1/latest.json");
    assert!(!installs_itself(app.handle()));
}

#[test]
fn keeps_only_a_version_number_as_the_skipped_version() {
    assert_eq!(well_formed_version("0.5.0-rc.1".into()), "0.5.0-rc.1");
    assert_eq!(well_formed_version("<b>0.5.0</b>".into()), "");
    assert_eq!(well_formed_version("1".repeat(65)), "");
}

/// The shipped configuration: one https address on our own site, and signatures bound to their version.
#[test]
fn the_shipped_configuration_is_strict() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../../tauri.conf.json")).expect("the configuration");
    let updater = config["plugins"]["updater"]
        .as_object()
        .expect("the updater");
    assert_eq!(
        updater["endpoints"],
        serde_json::json!(["https://rezanova-cas.com/desktop/latest.json"])
    );
    assert_eq!(updater["requireSignedVersion"], true);
    let known = ["endpoints", "pubkey", "requireSignedVersion"];
    let extra: Vec<_> = updater
        .keys()
        .filter(|key| !known.contains(&key.as_str()))
        .collect();
    assert!(
        extra.is_empty(),
        "no downgrades and no unsafe transport: {extra:?}"
    );
}
