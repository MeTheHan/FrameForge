use crate::models::{BiosGuideReport, BiosMenuStep};
use chrono::{NaiveDate, Utc};

#[cfg(windows)]
use winreg::enums::HKEY_LOCAL_MACHINE;
#[cfg(windows)]
use winreg::RegKey;

#[cfg(windows)]
fn read_bios_reg_str(key: &RegKey, name: &str) -> String {
    key.get_value::<String, _>(name)
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn parse_bios_age_months(date_str: &str) -> Option<i64> {
    // Windows BIOSReleaseDate is typically MM/DD/YYYY (e.g. "08/14/2023")
    let parsed = NaiveDate::parse_from_str(date_str.trim(), "%m/%d/%Y")
        .or_else(|_| NaiveDate::parse_from_str(date_str.trim(), "%Y-%m-%d"))
        .or_else(|_| NaiveDate::parse_from_str(date_str.trim(), "%d/%m/%Y"))
        .ok()?;
    let today = Utc::now().date_naive();
    let days = (today - parsed).num_days();
    if days < 0 {
        return Some(0);
    }
    Some(days / 30)
}

/// Reads real motherboard manufacturer, model, BIOS version & release date purely from Windows Registry
/// (HKLM\HARDWARE\DESCRIPTION\System\BIOS — zero kernel drivers!) and generates brand-specific BIOS tuning steps.
pub fn collect_bios_guide(cpu_name: &str, ram_speed_mhz: Option<u32>) -> BiosGuideReport {
    #[cfg(windows)]
    let (board_vendor, board_model, bios_vendor, bios_version, bios_release_date) = {
        if let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"HARDWARE\DESCRIPTION\System\BIOS")
        {
            (
                read_bios_reg_str(&key, "BaseBoardManufacturer"),
                read_bios_reg_str(&key, "BaseBoardProduct"),
                read_bios_reg_str(&key, "BIOSVendor"),
                read_bios_reg_str(&key, "BIOSVersion"),
                read_bios_reg_str(&key, "BIOSReleaseDate"),
            )
        } else {
            (String::new(), String::new(), String::new(), String::new(), String::new())
        }
    };

    #[cfg(not(windows))]
    let (board_vendor, board_model, bios_vendor, bios_version, bios_release_date) = (
        "Generic".to_string(),
        "Desktop".to_string(),
        "UEFI".to_string(),
        "1.0".to_string(),
        String::new(),
    );

    let bios_age_months = parse_bios_age_months(&bios_release_date);
    let combined_upper = format!("{} {} {}", board_vendor, board_model, bios_vendor).to_uppercase();
    let cpu_upper = cpu_name.to_uppercase();

    let is_intel_13_14 = (cpu_upper.contains("13") || cpu_upper.contains("14"))
        && (cpu_upper.contains("I5-") || cpu_upper.contains("I7-") || cpu_upper.contains("I9-"));
    let is_amd_am5 = cpu_upper.contains("7500")
        || cpu_upper.contains("7600")
        || cpu_upper.contains("7700")
        || cpu_upper.contains("7800")
        || cpu_upper.contains("7900")
        || cpu_upper.contains("7950")
        || cpu_upper.contains("9600")
        || cpu_upper.contains("9700")
        || cpu_upper.contains("9800")
        || cpu_upper.contains("9950");

    let bios_age_warning = match bios_age_months {
        Some(months) if months >= 12 && is_intel_13_14 => Some(format!(
            "KRİTİK: BIOS'un {} aylık! Intel 13./14. nesil işlemciler için 0x129/0x12B mikro-kod voltaj düzeltmesini içeren güncel BIOS'u kurman önerilir.",
            months
        )),
        Some(months) if months >= 12 && is_amd_am5 => Some(format!(
            "ÖNERİLEN: BIOS'un {} aylık! AMD AM5 (AGESA) güncellemeleri DDR5 bellek kararlılığını ve açılış hızını belirgin artırır.",
            months
        )),
        Some(months) if months >= 18 => Some(format!(
            "BIOS'un {} aylık ({}). Yeni RAM uyumluluğu ve güvenlik yamaları için üretici sitesinden güncel sürümü kontrol edebilirsin.",
            months, bios_release_date
        )),
        _ => None,
    };

    let (brand_family, enter_bios_key, xmp_path, rebar_path, cpu_path) = if combined_upper.contains("ASUS")
        || combined_upper.contains("ASUSTEK")
        || combined_upper.contains("ROG")
        || combined_upper.contains("TUF")
    {
        (
            "ASUS (ROG / TUF / Prime)",
            "Del veya F2",
            "F7 (Advanced Mode) → Ai Tweaker → Ai Overclock Tuner → DOCP / XMP I / EXPO I",
            "Üst Çubuk: Resize BAR → Enabled (veya Advanced → PCI Subsystem Settings → Above 4G Decoding & Re-Size BAR)",
            "Ai Tweaker → ASUS MultiCore Enhancement → Auto / Enabled (Sıcaklık iyiyse)",
        )
    } else if combined_upper.contains("MSI") || combined_upper.contains("MICRO-STAR") {
        (
            "MSI (MAG / MPG / PRO)",
            "Del",
            "F7 (Advanced) → OC → Extreme Memory Profile (XMP / A-XMP / EXPO) → Enabled (Profile 1)",
            "Settings → Advanced → PCIe/PCI Subsystem Settings → Above 4G Memory & Re-Size BAR Support → Enabled",
            "OC → Advanced CPU Configuration → Precision Boost Overdrive (AMD) / Cooler Tuning (Intel)",
        )
    } else if combined_upper.contains("GIGABYTE") || combined_upper.contains("AORUS") {
        (
            "Gigabyte / AORUS",
            "Del",
            "F2 (Advanced) → Tweaker → Extreme Memory Profile (X.M.P. / EXPO) → Profile 1",
            "Settings → IO Ports → Above 4G Decoding: Enabled → Re-Size BAR Support: Auto",
            "Tweaker → Advanced CPU Settings → SVM / Virtualization & Global C-state Kontrolü",
        )
    } else if combined_upper.contains("ASROCK") {
        (
            "ASRock",
            "F2 veya Del",
            "F6 (Advanced) → OC Tweaker → DRAM Configuration → Load XMP / EXPO Setting → Profile 1",
            "Advanced → PCI Configuration → Above 4G Decoding: Enabled → C.A.M. (Clever Access Memory): Enabled",
            "OC Tweaker → CPU Configuration → Power Limit (PL1/PL2) Kontrolü",
        )
    } else if combined_upper.contains("LENOVO") {
        (
            "Lenovo (Legion / LOQ / IdeaPad)",
            "F2 veya Fn+F2",
            "Configuration → Memory Overclocking (destekliyorsa) / Lenovo Vantage Performance Mode",
            "Configuration → Graphic Device → Discrete Graphics (MUX Switch varsa FPS'i +%10–15 artırır!)",
            "Configuration → Thermal Mode → Performance / Balanced",
        )
    } else if combined_upper.contains("HP") || combined_upper.contains("OMEN") || combined_upper.contains("VICTUS") {
        (
            "HP (OMEN / Victus)",
            "F10 veya Esc → F10",
            "Advanced → Memory Profile (Masaüstü) / OMEN Gaming Hub Performance Control",
            "Advanced → Graphics Switcher → Discrete (MUX Switch destekli modellerde)",
            "Advanced → Fan Always On / Thermal Profile",
        )
    } else if combined_upper.contains("ACER") || combined_upper.contains("PREDATOR") || combined_upper.contains("NITRO") {
        (
            "Acer (Nitro / Predator)",
            "F2",
            "Main / Advanced → NitroSense veya PredatorSense Performans Profili",
            "Display Mode → NVIDIA GPU Only (MUX Switch destekli modellerde +%10–15 FPS)",
            "Advanced → Thermal / CoolBoost Modu",
        )
    } else {
        (
            "Standart UEFI Anakart",
            "Del veya F2",
            "Advanced / Overclocking → Memory Profile → XMP / DOCP / EXPO Profile 1",
            "Advanced → PCIe Subsystem → Above 4G Decoding: Enabled + Resizable BAR: Enabled",
            "Advanced → CPU Configuration → Güç Limitleri & Fan Eğrisi",
        )
    };

    let xmp_note = match ram_speed_mhz {
        Some(mhz) if mhz <= 2666 => format!(
            "RAM'in şu an {} MHz çalışıyor — XMP/EXPO kapalı olabilir! Açmak %1 Low FPS'i +%10–18 artırır.",
            mhz
        ),
        Some(mhz) => format!(
            "RAM hızın şu an {} MHz. Kutudaki nominal hız (ör. 3200/3600/6000 MHz) ile eşleştiğini doğrula.",
            mhz
        ),
        None => "Belleğin tam frekansında çalışması için XMP / DOCP / EXPO profilinin aktif olduğunu kontrol et.".into(),
    };

    let steps = vec![
        BiosMenuStep {
            title: "1. XMP / DOCP / EXPO (RAM Tam Hız)".into(),
            menu_path: xmp_path.into(),
            target_value: "Profile 1 (Aktif)".into(),
            benefit: xmp_note,
        },
        BiosMenuStep {
            title: "2. Resizable BAR / Smart Access Memory (veya Laptop MUX)".into(),
            menu_path: rebar_path.into(),
            target_value: "Enabled / Auto".into(),
            benefit: "İşlemcinin ekran kartı VRAM'inin tamamına tek seferde erişmesini sağlar (+%5–12 FPS, sıfır kalite kaybı).".into(),
        },
        BiosMenuStep {
            title: "3. İşlemci Güç & Termal Profili".into(),
            menu_path: cpu_path.into(),
            target_value: "Dengeli / Performans".into(),
            benefit: "Oyun yükü altında kararlı boost saat hızı ve düzenli fan eğrisi sağlar.".into(),
        },
    ];

    BiosGuideReport {
        board_vendor: if board_vendor.is_empty() { "Algılanamadı".into() } else { board_vendor },
        board_model: if board_model.is_empty() { "Bilinmeyen Anakart".into() } else { board_model },
        bios_vendor: if bios_vendor.is_empty() { "UEFI".into() } else { bios_vendor },
        bios_version: if bios_version.is_empty() { "—".into() } else { bios_version },
        bios_release_date: if bios_release_date.is_empty() { "—".into() } else { bios_release_date },
        bios_age_months,
        bios_age_warning,
        enter_bios_key: enter_bios_key.into(),
        brand_family: brand_family.into(),
        steps,
    }
}
