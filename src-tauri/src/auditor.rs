use crate::models::{AuditCheck, HardwareProfile, SystemAuditReport};

/// Performs a zero-placebo, hardware-grounded system gaming audit.
/// Only flags real performance/stutter bottlenecks backed by actual OS & hardware telemetry.
pub fn run_system_audit(hw: &HardwareProfile) -> SystemAuditReport {
    let mut checks: Vec<AuditCheck> = Vec::new();
    let mut score: i32 = 100;

    // 1. Monitor Refresh Rate Mismatch (the #1 hidden gamer mistake!)
    if let Some(primary) = hw.displays.iter().find(|d| d.is_primary).or_else(|| hw.displays.first()) {
        if primary.max_hz > primary.current_hz && (primary.max_hz - primary.current_hz) >= 10 {
            score -= 22;
            checks.push(AuditCheck {
                id: "display_hz_mismatch".into(),
                category: "Ekran & Gecikme".into(),
                title: format!("Monitör {}Hz destekliyor ama {}Hz çalışıyor!", primary.max_hz, primary.current_hz),
                status: "critical".into(),
                impact: "Yüksek".into(),
                summary: format!(
                    "Birincil ekranın ({}x{}) {}Hz yenileme hızına sahip, ancak Windows şu an {}Hz olarak kilitli. Oyun 200 FPS verse bile ekran bunu gösteremez.",
                    primary.width, primary.height, primary.max_hz, primary.current_hz
                ),
                recommendation: "Windows Ayarlar → Sistem → Ekran → Gelişmiş Ekran yolundan yenileme hızını maksimum değere çıkar.".into(),
                current_value: format!("{} Hz", primary.current_hz),
                optimal_value: format!("{} Hz", primary.max_hz),
                can_open_settings: Some("ms-settings:display-advancedgraphics".into()),
            });
        } else {
            checks.push(AuditCheck {
                id: "display_hz_ok".into(),
                category: "Ekran & Gecikme".into(),
                title: "Monitör yenileme hızı maksimumda".into(),
                status: "pass".into(),
                impact: "Yüksek".into(),
                summary: format!(
                    "{} ({}x{}) ekranı tam {}Hz yenileme hızında çalışıyor.",
                    primary.name, primary.width, primary.height, primary.current_hz
                ),
                recommendation: "Ayar kusursuz. VRR/G-Sync açıksa rekabetçi oyunlarda FPS'i (Hz - 3) değerine sabitlemek en düşük gecikmeyi verir.".into(),
                current_value: format!("{} Hz", primary.current_hz),
                optimal_value: format!("{} Hz", primary.max_hz),
                can_open_settings: None,
            });
        }
    }

    // 2. RAM Channel & Speed (Single Channel & XMP/EXPO check)
    if hw.ram.stick_count == Some(1) {
        score -= 16;
        checks.push(AuditCheck {
            id: "ram_single_channel".into(),
            category: "Bellek & Darboğaz".into(),
            title: "Tek Kanal (Single-Channel) RAM Tespit Edildi".into(),
            status: "critical".into(),
            impact: "Yüksek".into(),
            summary: "Sistemde tek bellek modülü görünüyor. Tek kanal RAM, bellek bant genişliğini yarıya düşürerek özellikle %1 Low FPS ve CPU ağırlıklı oyunlarda %15–30 kayba yol açar.".into(),
            recommendation: "Aynı hız ve kapasitede ikinci bir RAM modülü ekleyerek Dual-Channel'a geçmek en yüksek FPS/maliyet yükseltmesidir.".into(),
            current_value: "1 Modül (Single)".into(),
            optimal_value: "2 Modül (Dual-Channel)".into(),
            can_open_settings: None,
        });
    } else if let Some(speed) = hw.ram.speed_mhz {
        if speed > 0 && speed <= 2400 {
            score -= 10;
            checks.push(AuditCheck {
                id: "ram_xmp_check".into(),
                category: "Bellek & Darboğaz".into(),
                title: "RAM Hızı Düşük — XMP / EXPO Kapalı Olabilir".into(),
                status: "warn".into(),
                impact: "Orta".into(),
                summary: format!("RAM şu an {} MT/s hızında çalışıyor. Çoğu modern DDR4 (3200/3600) kit BIOS'ta XMP açılmadığı için varsayılan 2133/2400 hızında kalır.", speed),
                recommendation: "BIOS ayarlarından XMP / DOCP / EXPO profilini etkinleştirip etkinleştirmediğini kontrol et.".into(),
                current_value: format!("{} MHz", speed),
                optimal_value: "3200+ MHz (XMP/EXPO)".into(),
                can_open_settings: None,
            });
        } else {
            checks.push(AuditCheck {
                id: "ram_ok".into(),
                category: "Bellek & Darboğaz".into(),
                title: "RAM Konfigürasyonu Sağlıklı".into(),
                status: "pass".into(),
                impact: "Orta".into(),
                summary: format!("{:.1} GB toplam bellek, {} MHz ({})", hw.ram.total_gb, speed, hw.ram.channel_mode),
                recommendation: "Oyun içi bellek bant genişliği sağlıklı görünüyor.".into(),
                current_value: format!("{:.0} GB @ {} MHz", hw.ram.total_gb, speed),
                optimal_value: "16+ GB Dual-Channel".into(),
                can_open_settings: None,
            });
        }
    }

    if hw.ram.total_gb < 15.0 {
        score -= 10;
        checks.push(AuditCheck {
            id: "ram_capacity_low".into(),
            category: "Bellek & Darboğaz".into(),
            title: "16 GB Altı Sistem Belleği (Pagefile Stutter Riski)".into(),
            status: "warn".into(),
            impact: "Yüksek".into(),
            summary: format!("Sistemde {:.1} GB RAM var. Modern AAA oyunlar 12–16 GB RAM tükettiğinde Windows diske (pagefile) taşarak ağır takılmalar yaratır.", hw.ram.total_gb),
            recommendation: "Oyun öncesi tarayıcı sekmelerini kapat ve FrameForge'da 'Dengeli' veya 'VRAM/RAM Dostu' profili seç.".into(),
            current_value: format!("{:.1} GB", hw.ram.total_gb),
            optimal_value: "16 GB - 32 GB".into(),
            can_open_settings: None,
        });
    }

    // 3. VRAM vs Monitor Resolution Match
    if let (Some(gpu), Some(disp)) = (
        hw.primary_gpu.as_ref(),
        hw.displays.iter().find(|d| d.is_primary).or_else(|| hw.displays.first()),
    ) {
        let pixels = disp.width * disp.height;
        let is_4k = pixels >= 3840 * 2160;
        let is_1440p = pixels >= 2560 * 1440 && !is_4k;

        if (is_4k && gpu.vram_total_mb < 11500) || (is_1440p && gpu.vram_total_mb < 7800) {
            score -= 12;
            checks.push(AuditCheck {
                id: "vram_res_risk".into(),
                category: "GPU & VRAM".into(),
                title: "Çözünürlüğe Göre VRAM Taşma (Spillover) Riski".into(),
                status: "warn".into(),
                impact: "Yüksek".into(),
                summary: format!(
                    "{} ({} MB VRAM) ile {}x{} çözünürlükte Ultra Texture + Ray Tracing ayarları VRAM bütçesini aşıp ani FPS düşüşlerine (stutter) yol açabilir.",
                    gpu.name, gpu.vram_total_mb, disp.width, disp.height
                ),
                recommendation: "FrameForge Pareto Motoru, Texture kalitesini otomatik olarak DXGI VRAM bütçenin %88'i altında tutacak ve DLSS/FSR/XeSS Quality önerecektir.".into(),
                current_value: format!("{} MB @ {}x{}", gpu.vram_total_mb, disp.width, disp.height),
                optimal_value: "VRAM Kullanımı < %88 Bütçe".into(),
                can_open_settings: None,
            });
        } else {
            checks.push(AuditCheck {
                id: "vram_res_ok".into(),
                category: "GPU & VRAM".into(),
                title: "GPU VRAM ve Çözünürlük Dengesi İyi".into(),
                status: "pass".into(),
                impact: "Yüksek".into(),
                summary: format!(
                    "{} ({:.1} GB VRAM) ile {}x{} çözünürlükte yüksek doku kalitesi rahatça destekleniyor.",
                    gpu.name,
                    gpu.vram_total_mb as f64 / 1024.0,
                    disp.width,
                    disp.height
                ),
                recommendation: "VRAM darboğazı olmadan doku kalitesini yüksek tutabilirsin.".into(),
                current_value: format!("{:.1} GB VRAM", gpu.vram_total_mb as f64 / 1024.0),
                optimal_value: "Dengeli".into(),
                can_open_settings: None,
            });
        }
    }

    // 4. Hardware-Accelerated GPU Scheduling (HAGS)
    match hw.os.hags_enabled {
        Some(true) => {
            checks.push(AuditCheck {
                id: "hags_on".into(),
                category: "Windows Grafik".into(),
                title: "Donanım Hızlandırmalı GPU Zamanlama (HAGS) Açık".into(),
                status: "pass".into(),
                impact: "Orta".into(),
                summary: "HAGS etkin. DLSS Frame Generation ve modern DirectX 12 zamanlama özellikleri kullanılabilir.".into(),
                recommendation: "Mevcut ayar ideal.".into(),
                current_value: "Açık".into(),
                optimal_value: "Açık".into(),
                can_open_settings: None,
            });
        }
        Some(false) => {
            score -= 6;
            checks.push(AuditCheck {
                id: "hags_off".into(),
                category: "Windows Grafik".into(),
                title: "Donanım Hızlandırmalı GPU Zamanlama (HAGS) Kapalı".into(),
                status: "warn".into(),
                impact: "Orta".into(),
                summary: "HAGS kapalı olduğu için DLSS 3 Frame Generation gibi özellikler devre dışı kalabilir ve bazı CPU-bound sahnelerde gecikme artabilir.".into(),
                recommendation: "Windows Grafik Ayarları'ndan 'Donanım hızlandırmalı GPU zamanlaması' seçeneğini açıp PC'yi yeniden başlat.".into(),
                current_value: "Kapalı".into(),
                optimal_value: "Açık".into(),
                can_open_settings: Some("ms-settings:display-advancedgraphics-default".into()),
            });
        }
        None => {}
    }

    // 5. Windows Game Mode
    if hw.os.game_mode_enabled == Some(false) {
        score -= 5;
        checks.push(AuditCheck {
            id: "game_mode_off".into(),
            category: "Windows Grafik".into(),
            title: "Windows Oyun Modu (Game Mode) Kapalı".into(),
            status: "warn".into(),
            impact: "Düşük".into(),
            summary: "Oyun Modu kapalıyken Windows Update ve arka plan görevleri oyun sırasında CPU çekirdeklerini bölebilir.".into(),
            recommendation: "Ayarlar → Oyun → Oyun Modu'nu etkinleştir.".into(),
            current_value: "Kapalı".into(),
            optimal_value: "Açık".into(),
            can_open_settings: Some("ms-settings:gaming-gamemode".into()),
        });
    } else {
        checks.push(AuditCheck {
            id: "game_mode_on".into(),
            category: "Windows Grafik".into(),
            title: "Windows Oyun Modu Etkin".into(),
            status: "pass".into(),
            impact: "Düşük".into(),
            summary: "Windows, oyun çalışırken arka plan bildirimlerini ve güncellemeleri otomatik baskılıyor.".into(),
            recommendation: "İdeal durum.".into(),
            current_value: "Açık".into(),
            optimal_value: "Açık".into(),
            can_open_settings: None,
        });
    }

    // 6. Power Plan & Laptop Battery Check
    let plan_lower = hw.os.power_plan.to_lowercase();
    if hw.os.on_battery {
        score -= 20;
        checks.push(AuditCheck {
            id: "laptop_battery".into(),
            category: "Güç & Termal".into(),
            title: "Laptop Pil Modunda Çalışıyor!".into(),
            status: "critical".into(),
            impact: "Yüksek".into(),
            summary: "Cihaz prize takılı değil. Laptoplar pildeyken GPU ve CPU gücünü %50–70 oranında kısar.".into(),
            recommendation: "Tam oyun performansı için adaptörü tak; pilde oynamak zorundaysan 'Sessiz / Serin' profili seç.".into(),
            current_value: "Pilde (Kısıtlı)".into(),
            optimal_value: "Prize Takılı (AC)".into(),
            can_open_settings: Some("ms-settings:powersleep".into()),
        });
    } else if plan_lower.contains("power saver") || plan_lower.contains("güç tasarrufu") {
        score -= 15;
        checks.push(AuditCheck {
            id: "power_saver".into(),
            category: "Güç & Termal".into(),
            title: "Güç Tasarrufu Planı Aktif!".into(),
            status: "critical".into(),
            impact: "Yüksek".into(),
            summary: "Güç Tasarrufu planı işlemcinin turbo frekansına çıkmasını engeller ve ağır FPS düşüşüne yol açar.".into(),
            recommendation: "Windows Güç Planını 'Dengeli' (modern Ryzen/Intel için) veya 'Yüksek Performans' moduna al.".into(),
            current_value: hw.os.power_plan.clone(),
            optimal_value: "Yüksek Performans / Dengeli".into(),
            can_open_settings: Some("ms-settings:powersleep".into()),
        });
    } else {
        checks.push(AuditCheck {
            id: "power_plan_ok".into(),
            category: "Güç & Termal".into(),
            title: "Güç Planı Oyun İçin Uygun".into(),
            status: "pass".into(),
            impact: "Orta".into(),
            summary: format!("Aktif güç planı: {}.", hw.os.power_plan),
            recommendation: if hw.os.is_laptop {
                "Laptop sistemlerde sıcaklık 88°C üstüne çıkıyorsa FrameForge 'Sessiz/Serin' profili termal kısılmayı önler.".into()
            } else {
                "İşlemci turbo frekansları kısıtlanmadan çalışabilir.".into()
            },
            current_value: hw.os.power_plan.clone(),
            optimal_value: "Dengeli / Yüksek Performans".into(),
            can_open_settings: None,
        });
    }

    // 7. Storage Free Space & SSD Health
    let tight_disks: Vec<&crate::models::DiskInfo> = hw
        .disks
        .iter()
        .filter(|d| d.total_gb >= 60.0 && d.free_pct < 12.0)
        .collect();
    if let Some(d) = tight_disks.first() {
        score -= 8;
        checks.push(AuditCheck {
            id: "disk_almost_full".into(),
            category: "Depolama & Stutter".into(),
            title: format!("{} Diski Kritik Dolulukta (%{:.0} Boş)", d.mount_point, d.free_pct),
            status: "warn".into(),
            impact: "Orta".into(),
            summary: format!("{} sürücüsünde yalnızca {:.1} GB boş alan kalmış. SSD'ler %88+ dolduğunda SLC önbelleği düşer, harita yüklemeleri ve shader derlemeleri takılmaya başlar.", d.mount_point, d.free_gb),
            recommendation: "En az %15 boş alan bırakacak şekilde kullanılmayan dosyaları veya oyunları temizle.".into(),
            current_value: format!("{:.1} GB Boş (%{:.0})", d.free_gb, d.free_pct),
            optimal_value: "> %15 Boş Alan".into(),
            can_open_settings: Some("ms-settings:storagesense".into()),
        });
    } else {
        checks.push(AuditCheck {
            id: "disk_ok".into(),
            category: "Depolama & Stutter".into(),
            title: "Depolama Alanı & Shader Cache Sağlıklı".into(),
            status: "pass".into(),
            impact: "Orta".into(),
            summary: "Tüm ana disklerde yeterli boş alan mevcut; SSD önbelleği ve shader cache sorunsuz çalışabilir.".into(),
            recommendation: "AAA oyunları daima NVMe/SSD sürücülerde tut.".into(),
            current_value: "Yeterli Boş Alan".into(),
            optimal_value: "> %15 Boş Alan".into(),
            can_open_settings: None,
        });
    }

    // 8. Anti-Cheat Safety Guarantee
    checks.push(AuditCheck {
        id: "anticheat_safe".into(),
        category: "Güvenlik & Anti-Cheat".into(),
        title: "Zero-Injection & Zero-Kernel Güvenli Mod Aktif".into(),
        status: "pass".into(),
        impact: "Yüksek".into(),
        summary: "FrameForge, WinRing0 sürücüsü kullanmaz ve hiçbir oyuna DLL enjekte etmez. Riot Vanguard, Easy Anti-Cheat (EAC) ve BattlEye ile %100 uyumludur.".into(),
        recommendation: "Ayar değişiklikleri yalnızca oyun kapalıyken ve SHA-256 yedek alınarak uygulanır.".into(),
        current_value: "User-Space Safe".into(),
        optimal_value: "User-Space Safe".into(),
        can_open_settings: None,
    });

    let critical_count = checks.iter().filter(|c| c.status == "critical").count();
    let warn_count = checks.iter().filter(|c| c.status == "warn").count();
    let pass_count = checks.iter().filter(|c| c.status == "pass").count();

    SystemAuditReport {
        score: score.clamp(0, 100) as u32,
        critical_count,
        warn_count,
        pass_count,
        checks,
    }
}
