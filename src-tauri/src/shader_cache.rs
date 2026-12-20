use crate::models::{ShaderCacheEntry, ShaderCachePurgeResult};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

struct CacheTarget {
    id: &'static str,
    vendor: &'static str,
    label: &'static str,
    rel_local: Option<&'static str>,
    rel_roaming: Option<&'static str>,
}

const CACHE_TARGETS: &[CacheTarget] = &[
    CacheTarget {
        id: "nvidia_dxcache",
        vendor: "NVIDIA",
        label: "NVIDIA DirectX Shader Cache (DXCache)",
        rel_local: Some(r"NVIDIA\DXCache"),
        rel_roaming: None,
    },
    CacheTarget {
        id: "nvidia_glcache",
        vendor: "NVIDIA",
        label: "NVIDIA OpenGL / Vulkan Cache (GLCache)",
        rel_local: Some(r"NVIDIA\GLCache"),
        rel_roaming: None,
    },
    CacheTarget {
        id: "nvidia_compute",
        vendor: "NVIDIA",
        label: "NVIDIA Compute Cache",
        rel_local: None,
        rel_roaming: Some(r"NVIDIA\ComputeCache"),
    },
    CacheTarget {
        id: "amd_dxcache",
        vendor: "AMD",
        label: "AMD DirectX Shader Cache (DxCache)",
        rel_local: Some(r"AMD\DxCache"),
        rel_roaming: None,
    },
    CacheTarget {
        id: "amd_dxccache",
        vendor: "AMD",
        label: "AMD DX12 Pipeline Cache (DxcCache)",
        rel_local: Some(r"AMD\DxcCache"),
        rel_roaming: None,
    },
    CacheTarget {
        id: "amd_glcache",
        vendor: "AMD",
        label: "AMD OpenGL Cache (GLCache)",
        rel_local: Some(r"AMD\GLCache"),
        rel_roaming: None,
    },
    CacheTarget {
        id: "intel_shader",
        vendor: "Intel",
        label: "Intel Graphics Shader Cache",
        rel_local: Some(r"Intel\ShaderCache"),
        rel_roaming: None,
    },
    CacheTarget {
        id: "windows_d3d",
        vendor: "Windows",
        label: "Windows Direct3D Shader Cache (D3DSCache)",
        rel_local: Some("D3DSCache"),
        rel_roaming: None,
    },
];

fn resolve_target_path(t: &CacheTarget) -> Option<PathBuf> {
    if let Some(rel) = t.rel_local {
        let base = dirs::data_local_dir()?;
        let p = base.join(rel);
        if p.exists() {
            return Some(p);
        }
    }
    if let Some(rel) = t.rel_roaming {
        let base = dirs::config_dir()?;
        let p = base.join(rel);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn measure_dir(path: &Path) -> (usize, u64) {
    let mut files = 0usize;
    let mut bytes = 0u64;
    for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            files += 1;
            bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    (files, bytes)
}

/// Scans all real Windows/NVIDIA/AMD/Intel GPU shader cache directories on disk.
pub fn scan_shader_caches() -> Vec<ShaderCacheEntry> {
    let mut out = Vec::new();
    for target in CACHE_TARGETS {
        if let Some(path) = resolve_target_path(target) {
            let (file_count, total_bytes) = measure_dir(&path);
            let size_mb = (total_bytes as f64) / (1024.0 * 1024.0);
            let health_note = if size_mb > 2048.0 {
                "Önbellek 2 GB'ı aşmış; eski sürücü artıkları takılmaya (stutter) yol açabilir. Temizlenmesi önerilir.".into()
            } else if file_count == 0 {
                "Temiz — bozuk veya şişmiş shader dosyası yok.".into()
            } else {
                "Sağlıklı boyut. Sürücü güncellemesi sonrası takılma yaşıyorsan temizleyebilirsin.".into()
            };

            out.push(ShaderCacheEntry {
                id: target.id.into(),
                vendor: target.vendor.into(),
                label: target.label.into(),
                path: path.to_string_lossy().to_string(),
                file_count,
                size_mb: (size_mb * 10.0).round() / 10.0,
                health_note,
            });
        }
    }
    out.sort_by(|a, b| {
        b.size_mb
            .partial_cmp(&a.size_mb)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

/// Safely purges unlocked shader cache files for a specific cache ID (or `"all"`).
/// Gracefully skips any file currently locked by Windows/active apps — zero crash risk!
pub fn purge_shader_cache(target_id: &str) -> ShaderCachePurgeResult {
    let mut removed_files = 0usize;
    let mut skipped_locked = 0usize;
    let mut freed_bytes = 0u64;

    for target in CACHE_TARGETS {
        if target_id != "all" && target.id != target_id {
            continue;
        }
        let Some(root) = resolve_target_path(target) else {
            continue;
        };

        for entry in WalkDir::new(&root).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
                match fs::remove_file(entry.path()) {
                    Ok(_) => {
                        removed_files += 1;
                        freed_bytes += len;
                    }
                    Err(_) => {
                        skipped_locked += 1;
                    }
                }
            }
        }
    }

    let freed_mb = ((freed_bytes as f64) / (1024.0 * 1024.0) * 10.0).round() / 10.0;
    let message = if removed_files > 0 {
        format!(
            "{} shader dosyası temizlendi ({:.1} MB boşaltıldı).{} İlk oyun açılışında shader'lar taze ve hatasız derlenecek.",
            removed_files,
            freed_mb,
            if skipped_locked > 0 {
                format!(" ({} aktif Windows dosyası güvenle atlandı.)", skipped_locked)
            } else {
                String::new()
            }
        )
    } else if skipped_locked > 0 {
        format!(
            "Önbellekteki {} dosya şu an Windows/sürücü tarafından kilitli olduğu için güvenle atlandı.",
            skipped_locked
        )
    } else {
        "Seçilen shader önbelleği zaten tamamen temiz.".into()
    };

    ShaderCachePurgeResult {
        removed_files,
        skipped_locked,
        freed_mb,
        message,
    }
}
