//! Consulta apenas releases públicos do Notker. O aviso não instala nada.
use serde::{Deserialize, Serialize};
use std::time::Duration;

const API: &str = "https://api.github.com/repos/AISCGre-BR/notker/releases/latest";
const RELEASES: &str = "https://github.com/AISCGre-BR/notker/releases";
const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    body: Option<String>,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
    size: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Package {
    WindowsInstaller,
    WindowsPortable,
    MacAppleSilicon,
    MacIntel,
    LinuxAppImage,
}

impl Package {
    fn filename(self) -> &'static str {
        match self {
            Self::WindowsInstaller => "Notker-Windows-Setup.exe",
            Self::WindowsPortable => "Notker-Windows.zip",
            Self::MacAppleSilicon => "Notker-macOS-Apple-Silicon.dmg",
            Self::MacIntel => "Notker-macOS-Intel.dmg",
            Self::LinuxAppImage => "Notker-Linux.AppImage",
        }
    }
}

fn packages(os: &str, arch: &str) -> &'static [Package] {
    match (os, arch) {
        ("windows", "x86_64") => &[Package::WindowsInstaller, Package::WindowsPortable],
        ("macos", "aarch64") => &[Package::MacAppleSilicon],
        ("macos", "x86_64") => &[Package::MacIntel],
        ("linux", "x86_64") => &[Package::LinuxAppImage],
        _ => &[], // arquitetura não distribuída: somente a página oficial
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Available {
    version: String,
    notes: String,
    downloads: Vec<Package>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Check {
    current_version: String,
    available: Option<Available>,
}

// A distribuição pública usa SemVer estável (três inteiros, sem zero à
// esquerda). Pré-releases não pertencem ao canal estável do aplicativo.
fn stable_version(value: &str) -> Option<[u64; 3]> {
    let mut result = [0; 3];
    let mut parts = value.split('.');
    for component in &mut result {
        let part = parts.next()?;
        if part.is_empty()
            || (part.len() > 1 && part.starts_with('0'))
            || !part.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        *component = part.parse().ok()?;
    }
    parts.next().is_none().then_some(result)
}

fn inspect(data: &[u8], current: &str, os: &str, arch: &str) -> Result<Check, String> {
    let release: Release = serde_json::from_slice(data).map_err(|_| "invalid-release")?;
    let installed = stable_version(current).ok_or("invalid-current-version")?;
    let mut result = Check {
        current_version: current.into(),
        available: None,
    };
    if release.draft || release.prerelease {
        return Ok(result);
    }
    let version = release
        .tag_name
        .strip_prefix('v')
        .ok_or("invalid-release")?;
    if stable_version(version).ok_or("invalid-release")? <= installed {
        return Ok(result);
    }
    let downloads = packages(os, arch)
        .iter()
        .copied()
        .filter(|package| {
            release.assets.iter().any(|asset| {
                asset.name == package.filename() && asset.state == "uploaded" && asset.size > 0
            })
        })
        .collect();
    result.available = Some(Available {
        version: version.into(),
        // Texto simples, limitado; a página oficial contém as notas completas.
        notes: release
            .body
            .unwrap_or_default()
            .chars()
            .take(8_000)
            .collect(),
        downloads,
    });
    Ok(result)
}

#[tauri::command]
pub async fn check_updates() -> Result<Check, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(4)))
            .timeout_global(Some(Duration::from_secs(10)))
            .user_agent("Notker")
            .build()
            .into();
        let data = agent
            .get(API)
            .header("Accept", "application/vnd.github+json")
            .call()
            .and_then(|response| {
                response
                    .into_body()
                    .with_config()
                    .limit(512 * 1024)
                    .read_to_vec()
            })
            .map_err(|_| "release-unavailable")?;
        inspect(&data, CURRENT, std::env::consts::OS, std::env::consts::ARCH)
    })
    .await
    .map_err(|_| "release-unavailable".to_owned())?
}

// Não aceitamos URLs do JSON externo nem do frontend. Constrói somente links
// para tags SemVer e nomes oficiais do projeto, da arquitetura em uso.
fn release_link(
    version: &str,
    package: Option<Package>,
    current: &str,
    os: &str,
    arch: &str,
) -> Option<String> {
    if stable_version(version)? <= stable_version(current)? {
        return None;
    }
    match package {
        None => Some(format!("{RELEASES}/tag/v{version}")),
        Some(package) if packages(os, arch).contains(&package) => Some(format!(
            "{RELEASES}/download/v{version}/{}",
            package.filename()
        )),
        _ => None,
    }
}

#[tauri::command]
pub async fn open_update_link(version: String, package: Option<Package>) -> Result<(), String> {
    let url = release_link(
        &version,
        package,
        CURRENT,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
    .ok_or("invalid-release-link")?;
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(|_| "cannot-open-release".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn release(tag: &str) -> serde_json::Value {
        json!({
            "tag_name": tag, "draft": false, "prerelease": false, "body": "Melhorias",
            "assets": [
                {"name":"Notker-Windows.zip", "state":"uploaded", "size":100},
                {"name":"Notker-Windows-Setup.exe", "state":"uploaded", "size":100},
                {"name":"Notker-macOS-Intel.dmg", "state":"uploaded", "size":100},
                {"name":"Notker-macOS-Apple-Silicon.dmg", "state":"uploaded", "size":100},
                {"name":"Notker-Linux.AppImage", "state":"uploaded", "size":100},
                {"name":"fake.exe", "state":"uploaded", "size":100},
            ], "html_url": "https://example.invalid"
        })
    }

    fn check(value: &serde_json::Value, os: &str, arch: &str) -> Result<Check, String> {
        inspect(value.to_string().as_bytes(), "0.3.1", os, arch)
    }

    #[test]
    fn compares_numeric_stable_versions_and_ignores_nonpublic_releases() {
        for tag in ["v0.3.0", "v0.3.1", "v0.2.99"] {
            assert!(
                check(&release(tag), "linux", "x86_64")
                    .unwrap()
                    .available
                    .is_none()
            );
        }
        for tag in ["v0.3.2", "v0.10.0", "v1.0.0"] {
            assert_eq!(
                check(&release(tag), "linux", "x86_64")
                    .unwrap()
                    .available
                    .unwrap()
                    .version,
                &tag[1..]
            );
        }
        for flag in ["draft", "prerelease"] {
            let mut value = release("v1.0.0-rc.1");
            value[flag] = json!(true);
            assert!(
                check(&value, "linux", "x86_64")
                    .unwrap()
                    .available
                    .is_none()
            );
        }
        for tag in [
            "v1.0",
            "v01.0.0",
            "v1.0.0-rc.1",
            "v1.0.0+meta",
            "v1.0.0/other",
            "v+1.0.0",
            "v999999999999999999999.0.0",
        ] {
            assert!(check(&release(tag), "linux", "x86_64").is_err(), "{tag}");
        }
        assert!(inspect(b"{", "0.3.1", "linux", "x86_64").is_err());
        assert!(inspect(b"{}", "0.3.1", "linux", "x86_64").is_err());
    }

    #[test]
    fn selects_only_uploaded_nonempty_packages_for_this_platform() {
        let mut value = release("v1.0.0");
        for (os, arch, expected) in [
            (
                "windows",
                "x86_64",
                vec![Package::WindowsInstaller, Package::WindowsPortable],
            ),
            ("macos", "aarch64", vec![Package::MacAppleSilicon]),
            ("macos", "x86_64", vec![Package::MacIntel]),
            ("linux", "x86_64", vec![Package::LinuxAppImage]),
            ("linux", "aarch64", vec![]),
        ] {
            assert_eq!(
                check(&value, os, arch)
                    .unwrap()
                    .available
                    .unwrap()
                    .downloads,
                expected
            );
        }
        value["assets"][0]["size"] = json!(0);
        value["assets"][1]["state"] = json!("new");
        assert!(
            check(&value, "windows", "x86_64")
                .unwrap()
                .available
                .unwrap()
                .downloads
                .is_empty()
        );
        value["body"] = json!("é".repeat(9_000));
        assert_eq!(
            check(&value, "linux", "x86_64")
                .unwrap()
                .available
                .unwrap()
                .notes
                .chars()
                .count(),
            8_000
        );
    }

    #[test]
    fn links_are_constrained_to_official_newer_versions_and_matching_packages() {
        assert_eq!(
            release_link("1.0.0", None, "0.3.1", "windows", "x86_64").unwrap(),
            format!("{RELEASES}/tag/v1.0.0")
        );
        assert_eq!(
            release_link(
                "1.0.0",
                Some(Package::WindowsPortable),
                "0.3.1",
                "windows",
                "x86_64"
            )
            .unwrap(),
            format!("{RELEASES}/download/v1.0.0/Notker-Windows.zip")
        );
        assert!(
            release_link(
                "1.0.0",
                Some(Package::MacIntel),
                "0.3.1",
                "windows",
                "x86_64"
            )
            .is_none()
        );
        for version in [
            "0.3.0",
            "0.3.1",
            "https://example.invalid",
            "1.0.0/../../foo",
        ] {
            assert!(release_link(version, None, "0.3.1", "windows", "x86_64").is_none());
        }
    }
}
