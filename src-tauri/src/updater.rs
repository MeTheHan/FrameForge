use crate::models::UpdateCheckResult;
use std::fs;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_GITHUB_REPO: &str = "MeTheHan/FrameForge";

/// Normalizes user input such as:
/// - "" -> "MeTheHan/FrameForge"
/// - "https://github.com/MeTheHan/FrameForge" -> "MeTheHan/FrameForge"
/// - "https://github.com/MeTheHan/FrameForge.git/" -> "MeTheHan/FrameForge"
/// - "MeTheHan/FrameForge" -> "MeTheHan/FrameForge"
pub fn normalize_github_repo(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    if s.is_empty() {
        return DEFAULT_GITHUB_REPO.to_string();
    }
    for prefix in [
        "https://github.com/",
        "http://github.com/",
        "https://www.github.com/",
        "github.com/",
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.to_string();
            break;
        }
    }
    s = s.trim_matches('/').to_string();
    if let Some(stripped) = s.strip_suffix(".git") {
        s = stripped.to_string();
    }
    // Keep only owner/repo if extra path segments like /releases were pasted
    let parts: Vec<&str> = s.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() >= 2 {
        format!("{}/{}", parts[0], parts[1])
    } else {
        DEFAULT_GITHUB_REPO.to_string()
    }
}

/// Parses semantic version strings like "v11.2.0" or "11.0.1" into comparable (major, minor, patch).
fn parse_semver(raw: &str) -> (u32, u32, u32) {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let base = clean.split('-').next().unwrap_or(clean);
    let mut parts = base.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

/// Checks GitHub Releases API (`MeTheHan/FrameForge` by default) for the latest FrameForge release.
/// Falls back to `/releases` list if `/releases/latest` returns 404 (e.g., prereleases).
pub async fn check_github_update(github_repo: &str) -> UpdateCheckResult {
    let repo = normalize_github_repo(github_repo);
    let latest_url = format!("https://api.github.com/repos/{}/releases/latest", repo);
    let list_url = format!("https://api.github.com/repos/{}/releases?per_page=1", repo);

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent(format!("FrameForge/{}", CURRENT_VERSION))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return UpdateCheckResult {
                current_version: CURRENT_VERSION.into(),
                latest_version: None,
                update_available: false,
                release_title: None,
                release_notes: None,
                download_url: None,
                release_page_url: Some(format!("https://github.com/{}/releases", repo)),
                checked_repo: repo,
                status_message: format!("HTTP istemci hatası: {}", e),
            };
        }
    };

    let mut resp = match client
        .get(&latest_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            return UpdateCheckResult {
                current_version: CURRENT_VERSION.into(),
                latest_version: None,
                update_available: false,
                release_title: None,
                release_notes: None,
                download_url: None,
                release_page_url: Some(format!("https://github.com/{}/releases", repo)),
                checked_repo: repo,
                status_message: format!("GitHub'a ulaşılamadı (internet bağlantını kontrol et): {}", e),
            };
        }
    };

    let val: serde_json::Value = if resp.status().is_success() {
        match resp.json::<serde_json::Value>().await {
            Ok(v) => v,
            Err(_) => {
                return UpdateCheckResult {
                    current_version: CURRENT_VERSION.into(),
                    latest_version: None,
                    update_available: false,
                    release_title: None,
                    release_notes: None,
                    download_url: None,
                    release_page_url: Some(format!("https://github.com/{}/releases", repo)),
                    checked_repo: repo,
                    status_message: "GitHub Release JSON ayrıştırılamadı.".into(),
                };
            }
        }
    } else if resp.status().as_u16() == 404 {
        // Fallback: check /releases list in case latest release is a prerelease
        resp = match client
            .get(&list_url)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                return UpdateCheckResult {
                    current_version: CURRENT_VERSION.into(),
                    latest_version: None,
                    update_available: false,
                    release_title: None,
                    release_notes: None,
                    download_url: None,
                    release_page_url: Some(format!("https://github.com/{}/releases", repo)),
                    checked_repo: repo,
                    status_message: format!("GitHub'a ulaşılamadı: {}", e),
                };
            }
        };
        let arr_opt = resp
            .json::<serde_json::Value>()
            .await
            .ok()
            .and_then(|v| v.as_array().and_then(|a| a.first().cloned()));
        match arr_opt {
            Some(first) => first,
            None => {
                return UpdateCheckResult {
                    current_version: CURRENT_VERSION.into(),
                    latest_version: None,
                    update_available: false,
                    release_title: None,
                    release_notes: None,
                    download_url: None,
                    release_page_url: Some(format!("https://github.com/{}/releases", repo)),
                    checked_repo: repo.clone(),
                    status_message: format!(
                        "github.com/{} deposunda henüz yayınlanmış bir Release bulunamadı.",
                        repo
                    ),
                };
            }
        }
    } else {
        return UpdateCheckResult {
            current_version: CURRENT_VERSION.into(),
            latest_version: None,
            update_available: false,
            release_title: None,
            release_notes: None,
            download_url: None,
            release_page_url: Some(format!("https://github.com/{}/releases", repo)),
            checked_repo: repo,
            status_message: format!("GitHub API yanıtı: HTTP {}", resp.status()),
        };
    };

    let tag = val["tag_name"].as_str().unwrap_or("").to_string();
    let title = val["name"].as_str().map(|s| s.to_string());
    let notes = val["body"].as_str().map(|s| {
        let trimmed = s.trim();
        if trimmed.chars().count() > 380 {
            let short: String = trimmed.chars().take(380).collect();
            format!("{}...", short)
        } else {
            trimmed.to_string()
        }
    });
    let page_url = val["html_url"]
        .as_str()
        .map(|s| s.to_string())
        .or_else(|| Some(format!("https://github.com/{}/releases", repo)));

    // Find NSIS setup .exe asset first, then any .exe asset
    let download_url = val["assets"]
        .as_array()
        .and_then(|arr| {
            arr.iter()
                .find(|a| {
                    let n = a["name"].as_str().unwrap_or("").to_lowercase();
                    n.ends_with("-setup.exe") || n.contains("setup.exe")
                })
                .or_else(|| {
                    arr.iter().find(|a| {
                        a["name"]
                            .as_str()
                            .unwrap_or("")
                            .to_lowercase()
                            .ends_with(".exe")
                    })
                })
                .and_then(|a| a["browser_download_url"].as_str())
                .map(|s| s.to_string())
        })
        .or_else(|| page_url.clone());

    let cur_sem = parse_semver(CURRENT_VERSION);
    let lat_sem = parse_semver(&tag);
    let update_available = lat_sem > cur_sem;

    let status_message = if update_available {
        format!(
            "Yeni sürüm hazır! v{} → {} güncellemesini tek tıkla indirebilirsin.",
            CURRENT_VERSION, tag
        )
    } else if !tag.is_empty() {
        format!(
            "FrameForge v{} en güncel sürümde (GitHub'daki son sürüm: {}).",
            CURRENT_VERSION, tag
        )
    } else {
        format!("FrameForge v{} güncel (github.com/{}).", CURRENT_VERSION, repo)
    };

    UpdateCheckResult {
        current_version: CURRENT_VERSION.into(),
        latest_version: if tag.is_empty() { None } else { Some(tag) },
        update_available,
        release_title: title,
        release_notes: notes,
        download_url,
        release_page_url: page_url,
        checked_repo: repo,
        status_message,
    }
}

/// 1-Click In-App Update Installer: downloads the official GitHub Release `.exe` to `%TEMP%` and launches it!
pub async fn download_and_run_github_update(download_url: &str) -> Result<String, String> {
    let url = download_url.trim();
    if !url.starts_with("https://github.com/")
        && !url.starts_with("https://objects.githubusercontent.com/")
    {
        return Err("Yalnızca resmi GitHub Release kurulum dosyaları indirilebilir.".into());
    }

    // If it's a release page (not a direct .exe asset), open in browser
    if !url.to_lowercase().ends_with(".exe") {
        #[cfg(windows)]
        {
            Command::new("cmd")
                .args(["/C", "start", "", url])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        return Ok("GitHub Release sayfası tarayıcıda açıldı.".into());
    }

    let file_name = url
        .rsplit('/')
        .next()
        .filter(|s| s.to_lowercase().ends_with(".exe"))
        .unwrap_or("FrameForge_Update_Setup.exe");
    let dest = std::env::temp_dir().join(file_name);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .user_agent(format!("FrameForge/{}", CURRENT_VERSION))
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Güncelleme indirilemedi: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub indirme hatası: HTTP {}", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("İndirme tamamlanamadı: {}", e))?;
    if bytes.len() < 100_000 {
        return Err("İndirilen güncelleme dosyası geçersiz görünüyor.".into());
    }

    fs::write(&dest, &bytes).map_err(|e| format!("Güncelleme diske yazılamadı: {}", e))?;

    #[cfg(windows)]
    {
        Command::new(&dest)
            .spawn()
            .map_err(|e| format!("Kurulum başlatılamadı: {}", e))?;
        return Ok(format!(
            "{} indirildi ve kurulum başlatıldı!",
            file_name
        ));
    }
    #[cfg(not(windows))]
    Err("Yalnızca Windows'ta desteklenir.".into())
}
