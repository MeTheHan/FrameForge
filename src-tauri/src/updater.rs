use crate::models::UpdateCheckResult;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Parses semantic version strings like "v5.6.0" or "5.5.1" into comparable (major, minor, patch).
fn parse_semver(raw: &str) -> (u32, u32, u32) {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let base = clean.split('-').next().unwrap_or(clean);
    let mut parts = base.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

/// Checks GitHub Releases API (`owner/repo`) for a newer FrameForge release.
/// Zero telemetry, pure read-only public GitHub API call.
pub async fn check_github_update(github_repo: &str) -> UpdateCheckResult {
    let repo = github_repo.trim().trim_matches('/');
    if repo.is_empty() || !repo.contains('/') {
        return UpdateCheckResult {
            current_version: CURRENT_VERSION.into(),
            latest_version: None,
            update_available: false,
            release_title: None,
            release_notes: None,
            download_url: None,
            release_page_url: None,
            checked_repo: repo.into(),
            status_message: "GitHub deposu ayarlanmadı (Yedek Kasası & Ayarlar → 'kullanici/repo').".into(),
        };
    }

    let url = format!("https://api.github.com/repos/{}/releases/latest", repo);
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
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
                release_page_url: None,
                checked_repo: repo.into(),
                status_message: format!("HTTP istemci hatası: {}", e),
            };
        }
    };

    let resp = match client.get(&url).send().await {
        Ok(r) => r,
        Err(e) => {
            return UpdateCheckResult {
                current_version: CURRENT_VERSION.into(),
                latest_version: None,
                update_available: false,
                release_title: None,
                release_notes: None,
                download_url: None,
                release_page_url: None,
                checked_repo: repo.into(),
                status_message: format!("GitHub'a ulaşılamadı: {}", e),
            };
        }
    };

    if resp.status().as_u16() == 404 {
        return UpdateCheckResult {
            current_version: CURRENT_VERSION.into(),
            latest_version: None,
            update_available: false,
            release_title: None,
            release_notes: None,
            download_url: None,
            release_page_url: Some(format!("https://github.com/{}/releases", repo)),
            checked_repo: repo.into(),
            status_message: format!(
                "{} deposunda henüz yayınlanmış bir GitHub Release bulunamadı.",
                repo
            ),
        };
    }

    if !resp.status().is_success() {
        return UpdateCheckResult {
            current_version: CURRENT_VERSION.into(),
            latest_version: None,
            update_available: false,
            release_title: None,
            release_notes: None,
            download_url: None,
            release_page_url: None,
            checked_repo: repo.into(),
            status_message: format!("GitHub API yanıtı: HTTP {}", resp.status()),
        };
    }

    let Ok(val) = resp.json::<serde_json::Value>().await else {
        return UpdateCheckResult {
            current_version: CURRENT_VERSION.into(),
            latest_version: None,
            update_available: false,
            release_title: None,
            release_notes: None,
            download_url: None,
            release_page_url: None,
            checked_repo: repo.into(),
            status_message: "GitHub Release JSON ayrıştırılamadı.".into(),
        };
    };

    let tag = val["tag_name"].as_str().unwrap_or("").to_string();
    let title = val["name"].as_str().map(|s| s.to_string());
    let notes = val["body"].as_str().map(|s| {
        if s.len() > 420 {
            format!("{}...", &s[..420])
        } else {
            s.to_string()
        }
    });
    let page_url = val["html_url"].as_str().map(|s| s.to_string());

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
            "Yeni sürüm hazır! {} → {} güncellemesini tek tıkla indirebilirsin.",
            CURRENT_VERSION, tag
        )
    } else {
        format!(
            "FrameForge v{} en güncel sürümde ({} kontrol edildi).",
            CURRENT_VERSION, repo
        )
    };

    UpdateCheckResult {
        current_version: CURRENT_VERSION.into(),
        latest_version: if tag.is_empty() { None } else { Some(tag) },
        update_available,
        release_title: title,
        release_notes: notes,
        download_url,
        release_page_url: page_url,
        checked_repo: repo.into(),
        status_message,
    }
}
