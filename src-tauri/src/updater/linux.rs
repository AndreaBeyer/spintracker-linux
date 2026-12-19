//! Linux releases use GitHub's latest stable release and a version-bound Tauri signature.
use super::CheckSource;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use reqwest::Client;
use semver::Version;
use serde::Deserialize;
use serde_json::json;
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

const REPO: &str = "AndreaBeyer/spintracker-linux";
const METADATA_LIMIT: usize = 1024 * 1024;
const SIGNATURE_LIMIT: usize = 4096;
const PACKAGE_LIMIT: u64 = 128 * 1024 * 1024;
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    body: Option<String>,
    prerelease: bool,
    draft: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
}

impl Release {
    fn package(&self, current: &Version) -> Result<Option<String>> {
        let version = Version::parse(self.tag_name.strip_prefix('v').ok_or("Expected a v-prefixed release tag")?)?;
        if self.draft || self.prerelease || !version.pre.is_empty() || version <= *current {
            return Ok(None);
        }
        let name = format!("SpinTracker_{version}_amd64.deb");
        for (file, limit) in [(&name, PACKAGE_LIMIT), (&format!("{name}.sig"), SIGNATURE_LIMIT as u64)] {
            if !self.assets.iter().any(|a| a.name == *file && (1..=limit).contains(&a.size)) {
                return Err(format!("Missing or invalid release asset: {file}").into());
            }
        }
        Ok(Some(name))
    }
}

async fn read(client: &Client, url: &str, limit: usize) -> Result<Vec<u8>> {
    let mut response = client.get(url).send().await?.error_for_status()?;
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if data.len() + chunk.len() > limit {
            return Err("Update metadata too large".into());
        }
        data.extend_from_slice(&chunk);
    }
    Ok(data)
}

pub(super) fn check_failure<E: std::fmt::Display>(
    source: CheckSource,
    open: impl FnOnce(String) -> std::result::Result<(), E>,
) -> &'static str {
    if source == CheckSource::Manual {
        // Never open a URL supplied by the release metadata or the webview.
        match open(format!("https://github.com/{REPO}/releases")) {
            Ok(()) => return "releases",
            Err(err) => log::error!("[Updater] Cannot open the releases page: {err}"),
        }
    }
    "check"
}

pub(super) async fn check<R: tauri::Runtime>(app: &AppHandle<R>) -> Result<Option<Update>> {
    if !cfg!(target_arch = "x86_64") {
        return Err("Linux updates require amd64".into());
    }
    // The Tauri plugin initializes its TLS provider only in check(), not restore_update().
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    let client = Client::builder().https_only(true).user_agent("SpinTracker-Linux").timeout(CHECK_TIMEOUT).build()?;
    let api = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let release: Release = serde_json::from_slice(&read(&client, &api, METADATA_LIMIT).await?)?;
    let Some(name) = release.package(&app.package_info().version)? else {
        return Ok(None);
    };
    let url = format!("https://github.com/{REPO}/releases/download/{}/{name}", release.tag_name);
    let signature = String::from_utf8(read(&client, &format!("{url}.sig"), SIGNATURE_LIMIT).await?)?;
    let updater = app.updater()?;
    let mut update = updater.restore_update(json!({
        "version": release.tag_name,
        "notes": release.body.unwrap_or_default(),
        "url": url,
        "signature": signature.trim(),
    }))?;
    if let Some(update) = &mut update {
        update.timeout = Some(DOWNLOAD_TIMEOUT);
    }
    Ok(update)
}

pub(super) fn install(app: &AppHandle, update: &Update, bytes: &[u8]) -> Result<()> {
    let exe = std::env::current_exe()?;
    if exe == Path::new("/usr/bin/spintracker") {
        if !matches!(tauri::utils::platform::bundle_type(), Some(tauri::utils::config::BundleType::Deb)) {
            return Err("Expected a Debian installation".into());
        }
        // Tauri re-verifies the package and asks for administrator approval.
        update.install(bytes)?;
    } else {
        let bin = app.path().home_dir()?.join(".local/bin");
        if exe != bin.join("spintracker") {
            return Err("Unsupported Linux installation directory".into());
        }
        update.verify(bytes)?;
        replace_local(&bin, bytes)?;
    }
    Ok(())
}

// The per-user installation must never try to install a second, system-wide copy.
fn replace_local(bin: &Path, verified_package: &[u8]) -> Result<()> {
    let staging = tempfile::tempdir_in(bin)?;
    let package = staging.path().join("update.deb");
    fs::write(&package, verified_package)?;
    let root = staging.path().join("root");
    let status = Command::new("/usr/bin/dpkg-deb").arg("--extract").arg(&package).arg(&root).status()?;
    if !status.success() {
        return Err(format!("Package extraction failed: {status}").into());
    }
    let binary = root.join("usr/bin/spintracker");
    let metadata = binary.symlink_metadata()?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.permissions().mode() & 0o100 == 0
        || !binary.canonicalize()?.starts_with(root.canonicalize()?) {
        return Err("Invalid SpinTracker executable".into());
    }
    // Rename on the same filesystem leaves the running binary intact until restart.
    fs::rename(binary, bin.join("spintracker"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_failed_manual_check_opens_the_linux_releases_page() {
        let stage = check_failure(CheckSource::Manual, |url| {
            assert_eq!(url, "https://github.com/AndreaBeyer/spintracker-linux/releases");
            Ok::<_, &str>(())
        });
        assert_eq!(stage, "releases");
        assert_eq!(check_failure(CheckSource::Startup, |_| -> std::result::Result<(), &str> {
            panic!("Startup must not open the browser")
        }), "check");
        assert_eq!(check_failure(CheckSource::Manual, |_| Err("No browser")), "check");
    }

    fn release(tag: &str) -> Release {
        let version = tag.trim_start_matches('v');
        Release {
            tag_name: tag.into(),
            body: None,
            prerelease: false,
            draft: false,
            assets: [".deb", ".deb.sig"].map(|suffix| Asset {
                name: format!("SpinTracker_{version}_amd64{suffix}"),
                size: 100,
            }).into(),
        }
    }

    #[test]
    fn only_offers_newer_stable_debian_packages() {
        let current = Version::new(1, 6, 2);
        for tag in ["v1.6.1", "v1.6.2", "v2.0.0-beta.1"] {
            assert!(release(tag).package(&current).unwrap().is_none());
        }
        let mut next = release("v1.10.0");
        assert_eq!(next.package(&current).unwrap().as_deref(), Some("SpinTracker_1.10.0_amd64.deb"));
        next.draft = true;
        assert!(next.package(&current).unwrap().is_none());
        next.draft = false;
        next.prerelease = true;
        assert!(next.package(&current).unwrap().is_none());
    }

    #[test]
    fn rejects_unsigned_mismatched_and_oversized_updates() {
        let current = Version::new(1, 6, 2);
        let mut next = release("v1.6.3");
        next.assets[0].size = PACKAGE_LIMIT + 1;
        assert!(next.package(&current).is_err());
        next.assets[0].size = 100;
        next.assets.pop();
        assert!(next.package(&current).is_err());
        assert!(release("v1.6.3/other").package(&current).is_err());
        let mut wrong = release("v1.6.3");
        wrong.assets[0].name = "SpinTracker_1.6.2_amd64.deb".into();
        assert!(wrong.package(&current).is_err());
    }
}
