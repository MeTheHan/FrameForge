use crate::models::*;
use chrono::Utc;
use libloading::{Library, Symbol};
use std::ffi::CStr;
use std::os::raw::{c_char, c_int, c_uint, c_void};
use std::process::Command;
use sysinfo::{Disks, System};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[repr(C)]
#[derive(Default)]
struct NvmlUtilization {
    gpu: c_uint,
    memory: c_uint,
}

#[repr(C)]
#[derive(Default)]
struct NvmlMemory {
    total: u64,
    free: u64,
    used: u64,
}

#[derive(Debug, Clone, Default)]
pub struct NvmlMetrics {
    pub temperature_c: Option<u32>,
    pub utilization_pct: Option<u32>,
    pub clock_mhz: Option<u32>,
    pub power_draw_w: Option<f32>,
    pub power_limit_w: Option<f32>,
    pub fan_speed_pct: Option<u32>,
    pub driver_version: Option<String>,
}

/// Safely queries NVIDIA GPU telemetry via dynamically loaded `nvml.dll`.
/// Zero kernel driver, zero static dependency — gracefully returns None on AMD/Intel systems.
pub fn query_nvml_metrics() -> Option<NvmlMetrics> {
    let candidates = [
        "nvml.dll".to_string(),
        r"C:\Windows\System32\nvml.dll".to_string(),
        r"C:\Program Files\NVIDIA Corporation\NVSMI\nvml.dll".to_string(),
    ];

    let lib = candidates
        .iter()
        .find_map(|p| unsafe { Library::new(p).ok() })?;

    unsafe {
        let init: Symbol<unsafe extern "C" fn() -> c_int> = lib.get(b"nvmlInit_v2\0").ok()?;
        let shutdown: Symbol<unsafe extern "C" fn() -> c_int> = lib.get(b"nvmlShutdown\0").ok()?;
        if init() != 0 {
            return None;
        }

        let mut metrics = NvmlMetrics::default();

        if let Ok(get_drv) =
            lib.get::<unsafe extern "C" fn(*mut c_char, c_uint) -> c_int>(b"nvmlSystemGetDriverVersion\0")
        {
            let mut buf = [0i8; 80];
            if get_drv(buf.as_mut_ptr(), 80) == 0 {
                if let Ok(s) = CStr::from_ptr(buf.as_ptr()).to_str() {
                    metrics.driver_version = Some(s.to_string());
                }
            }
        }

        if let Ok(get_handle) =
            lib.get::<unsafe extern "C" fn(c_uint, *mut *mut c_void) -> c_int>(b"nvmlDeviceGetHandleByIndex_v2\0")
        {
            let mut dev: *mut c_void = std::ptr::null_mut();
            if get_handle(0, &mut dev) == 0 && !dev.is_null() {
                if let Ok(get_temp) = lib.get::<unsafe extern "C" fn(*mut c_void, c_uint, *mut c_uint) -> c_int>(
                    b"nvmlDeviceGetTemperature\0",
                ) {
                    let mut temp: c_uint = 0;
                    if get_temp(dev, 0, &mut temp) == 0 {
                        metrics.temperature_c = Some(temp);
                    }
                }

                if let Ok(get_util) =
                    lib.get::<unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> c_int>(
                        b"nvmlDeviceGetUtilizationRates\0",
                    )
                {
                    let mut util = NvmlUtilization::default();
                    if get_util(dev, &mut util) == 0 {
                        metrics.utilization_pct = Some(util.gpu);
                    }
                }

                if let Ok(get_clk) =
                    lib.get::<unsafe extern "C" fn(*mut c_void, c_uint, *mut c_uint) -> c_int>(
                        b"nvmlDeviceGetClockInfo\0",
                    )
                {
                    let mut clk: c_uint = 0;
                    if get_clk(dev, 0, &mut clk) == 0 {
                        metrics.clock_mhz = Some(clk);
                    }
                }

                if let Ok(get_pwr) =
                    lib.get::<unsafe extern "C" fn(*mut c_void, *mut c_uint) -> c_int>(b"nvmlDeviceGetPowerUsage\0")
                {
                    let mut mw: c_uint = 0;
                    if get_pwr(dev, &mut mw) == 0 {
                        metrics.power_draw_w = Some((mw as f32) / 1000.0);
                    }
                }

                if let Ok(get_lim) = lib.get::<unsafe extern "C" fn(*mut c_void, *mut c_uint) -> c_int>(
                    b"nvmlDeviceGetPowerManagementLimit\0",
                ) {
                    let mut mw: c_uint = 0;
                    if get_lim(dev, &mut mw) == 0 {
                        metrics.power_limit_w = Some((mw as f32) / 1000.0);
                    }
                }

                if let Ok(get_fan) =
                    lib.get::<unsafe extern "C" fn(*mut c_void, *mut c_uint) -> c_int>(b"nvmlDeviceGetFanSpeed\0")
                {
                    let mut fan: c_uint = 0;
                    if get_fan(dev, &mut fan) == 0 {
                        metrics.fan_speed_pct = Some(fan);
                    }
                }

                // Memory check just to validate device responsiveness
                if let Ok(get_mem) =
                    lib.get::<unsafe extern "C" fn(*mut c_void, *mut NvmlMemory) -> c_int>(b"nvmlDeviceGetMemoryInfo\0")
                {
                    let mut mem = NvmlMemory::default();
                    let _ = get_mem(dev, &mut mem);
                }
            }
        }

        let _ = shutdown();
        Some(metrics)
    }
}

/// Queries live DXGI GPU list including OS-level VRAM Budget & Current Usage across NVIDIA, AMD, and Intel.
#[cfg(windows)]
pub fn query_dxgi_gpus() -> Vec<GpuInfo> {
    use windows::core::Interface;
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIAdapter3, IDXGIFactory4, DXGI_ADAPTER_FLAG_SOFTWARE,
        DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO,
    };

    let nvml = query_nvml_metrics();
    let mut gpus: Vec<GpuInfo> = Vec::new();

    unsafe {
        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory4>() {
            let mut idx = 0u32;
            while let Ok(adapter) = factory.EnumAdapters1(idx) {
                idx += 1;
                if let Ok(desc) = adapter.GetDesc1() {
                    let is_software = (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0;
                    if is_software {
                        continue;
                    }

                    let name_len = desc
                        .Description
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(desc.Description.len());
                    let name = String::from_utf16_lossy(&desc.Description[..name_len])
                        .trim()
                        .to_string();

                    let vendor_id = desc.VendorId;
                    let vendor = match vendor_id {
                        0x10DE => "NVIDIA",
                        0x1002 => "AMD",
                        0x8086 => "Intel",
                        _ => "Other",
                    }
                    .to_string();

                    let vram_total_mb = (desc.DedicatedVideoMemory as u64) / (1024 * 1024);
                    let shared_memory_mb = (desc.SharedSystemMemory as u64) / (1024 * 1024);

                    let mut vram_budget_mb = vram_total_mb;
                    let mut vram_used_mb = 0u64;

                    if let Ok(adapter3) = adapter.cast::<IDXGIAdapter3>() {
                        let mut mem_info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                        if adapter3
                            .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut mem_info)
                            .is_ok()
                        {
                            vram_budget_mb = mem_info.Budget / (1024 * 1024);
                            vram_used_mb = mem_info.CurrentUsage / (1024 * 1024);
                        }
                    }

                    let name_upper = name.to_uppercase();
                    let is_nvidia = vendor_id == 0x10DE;
                    let supports_dlss = is_nvidia && name_upper.contains("RTX");
                    let supports_fsr = true;
                    let supports_xess = true;
                    let tier_score = estimate_gpu_tier(&name, vram_total_mb, vendor_id);

                    let (driver_version, temp, util, clk, pwr, pwr_lim, fan) = if is_nvidia {
                        if let Some(ref m) = nvml {
                            (
                                m.driver_version.clone(),
                                m.temperature_c,
                                m.utilization_pct,
                                m.clock_mhz,
                                m.power_draw_w,
                                m.power_limit_w,
                                m.fan_speed_pct,
                            )
                        } else {
                            (None, None, None, None, None, None, None)
                        }
                    } else {
                        (None, None, None, None, None, None, None)
                    };

                    gpus.push(GpuInfo {
                        name,
                        vendor,
                        vendor_id,
                        vram_total_mb,
                        vram_budget_mb,
                        vram_used_mb,
                        shared_memory_mb,
                        driver_version,
                        temperature_c: temp,
                        utilization_pct: util,
                        clock_mhz: clk,
                        power_draw_w: pwr,
                        power_limit_w: pwr_lim,
                        fan_speed_pct: fan,
                        tier_score,
                        is_primary: false,
                        supports_dlss,
                        supports_fsr,
                        supports_xess,
                    });
                }
            }
        }
    }

    // Mark the strongest discrete GPU as primary
    if let Some((best_idx, _)) = gpus
        .iter()
        .enumerate()
        .max_by_key(|(_, g)| (g.tier_score, g.vram_total_mb))
    {
        gpus[best_idx].is_primary = true;
    }

    gpus
}

#[cfg(not(windows))]
pub fn query_dxgi_gpus() -> Vec<GpuInfo> {
    Vec::new()
}

/// Fast live VRAM snapshot via DXGI without full hardware scan
#[cfg(windows)]
pub fn query_primary_vram_live() -> (u64, u64) {
    let gpus = query_dxgi_gpus();
    if let Some(primary) = gpus.iter().find(|g| g.is_primary).or_else(|| gpus.first()) {
        (primary.vram_used_mb, primary.vram_budget_mb.max(primary.vram_total_mb).max(1))
    } else {
        (0, 1)
    }
}

/// Enumerates all active Windows monitors, their current resolution & Hz, AND their max supported Hz.
#[cfg(windows)]
pub fn query_displays() -> Vec<DisplayInfo> {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayDevicesW, EnumDisplaySettingsW, DEVMODEW, DISPLAY_DEVICEW,
        DISPLAY_DEVICE_ACTIVE, DISPLAY_DEVICE_PRIMARY_DEVICE, ENUM_CURRENT_SETTINGS,
    };

    let mut displays = Vec::new();
    let mut dev_idx = 0u32;

    unsafe {
        loop {
            let mut dd = DISPLAY_DEVICEW::default();
            dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            if !EnumDisplayDevicesW(PCWSTR::null(), dev_idx, &mut dd, 0).as_bool() {
                break;
            }
            dev_idx += 1;

            if (dd.StateFlags & DISPLAY_DEVICE_ACTIVE) == 0 {
                continue;
            }

            let is_primary = (dd.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE) != 0;
            let dev_name_ptr = PCWSTR(dd.DeviceName.as_ptr());

            let mut cur_mode = DEVMODEW::default();
            cur_mode.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            if !EnumDisplaySettingsW(dev_name_ptr, ENUM_CURRENT_SETTINGS, &mut cur_mode).as_bool() {
                continue;
            }

            let width = cur_mode.dmPelsWidth;
            let height = cur_mode.dmPelsHeight;
            let current_hz = cur_mode.dmDisplayFrequency;
            let mut max_hz = current_hz;

            // Enumerate all modes matching current resolution to discover true monitor max Hz
            let mut mode_idx = 0u32;
            loop {
                let mut mode = DEVMODEW::default();
                mode.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
                if !EnumDisplaySettingsW(dev_name_ptr, windows::Win32::Graphics::Gdi::ENUM_DISPLAY_SETTINGS_MODE(mode_idx), &mut mode).as_bool() {
                    break;
                }
                mode_idx += 1;
                if mode.dmPelsWidth == width && mode.dmPelsHeight == height {
                    if mode.dmDisplayFrequency > max_hz && mode.dmDisplayFrequency <= 540 {
                        max_hz = mode.dmDisplayFrequency;
                    }
                }
            }

            // Try to fetch monitor friendly name
            let mut mon_dd = DISPLAY_DEVICEW::default();
            mon_dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            let friendly = if EnumDisplayDevicesW(dev_name_ptr, 0, &mut mon_dd, 0).as_bool() {
                let len = mon_dd
                    .DeviceString
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(mon_dd.DeviceString.len());
                String::from_utf16_lossy(&mon_dd.DeviceString[..len]).trim().to_string()
            } else {
                format!("Display {}", displays.len() + 1)
            };

            displays.push(DisplayInfo {
                name: if friendly.is_empty() {
                    format!("Display {}", displays.len() + 1)
                } else {
                    friendly
                },
                width,
                height,
                current_hz,
                max_hz,
                is_primary,
            });
        }
    }

    displays.sort_by_key(|d| !d.is_primary);
    displays
}

#[cfg(not(windows))]
pub fn query_displays() -> Vec<DisplayInfo> {
    Vec::new()
}

#[cfg(windows)]
fn query_battery_status() -> (bool, bool) {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    unsafe {
        let mut status = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut status).is_ok() {
            // BatteryFlag == 128 means no system battery (desktop)
            let is_laptop = status.BatteryFlag != 128 && status.BatteryFlag != 255;
            let on_battery = is_laptop && status.ACLineStatus == 0;
            return (is_laptop, on_battery);
        }
    }
    (false, false)
}

#[cfg(windows)]
fn query_windows_gaming_registry() -> (Option<bool>, Option<bool>) {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;

    let hags = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers")
        .ok()
        .and_then(|k| k.get_value::<u32, _>("HwSchMode").ok())
        .map(|v| v == 2);

    let game_mode = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\GameBar")
        .ok()
        .and_then(|k| k.get_value::<u32, _>("AutoGameModeEnabled").ok())
        .map(|v| v == 1)
        .or(Some(true)); // Windows 10/11 defaults Game Mode ON when key is absent

    (hags, game_mode)
}

fn query_power_plan_and_ram() -> (String, Option<u32>, Option<u32>) {
    let mut power_plan = "Bilinmiyor".to_string();
    let mut ram_speed: Option<u32> = None;
    let mut stick_count: Option<u32> = None;

    #[cfg(windows)]
    {
        if let Ok(out) = Command::new("powercfg")
            .args(["/getactivescheme"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(start) = text.find('(') {
                if let Some(end) = text.rfind(')') {
                    if end > start + 1 {
                        power_plan = text[start + 1..end].trim().to_string();
                    }
                }
            }
        }

        // Fast single CIM call for RAM speed and module count
        let ps_cmd = "$m = Get-CimInstance Win32_PhysicalMemory -ErrorAction SilentlyContinue; if ($m) { $s = ($m | Select-Object -First 1).ConfiguredClockSpeed; if (-not $s) { $s = ($m | Select-Object -First 1).Speed }; Write-Output \"$($m.Count)|$s\" }";
        if let Ok(out) = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", ps_cmd])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let parts: Vec<&str> = text.split('|').collect();
            if parts.len() == 2 {
                stick_count = parts[0].trim().parse::<u32>().ok();
                ram_speed = parts[1].trim().parse::<u32>().ok();
            }
        }
    }

    (power_plan, ram_speed, stick_count)
}

pub fn estimate_gpu_tier(name: &str, vram_mb: u64, vendor_id: u32) -> u32 {
    let n = name.to_uppercase();
    // Flagship / Enthusiast (85-100)
    if n.contains("5090") || n.contains("4090") || n.contains("5080") {
        return 98;
    }
    if n.contains("4080") || n.contains("7900 XTX") || n.contains("5070 TI") || n.contains("9070 XT") {
        return 92;
    }
    if n.contains("4070 TI") || n.contains("3090") || n.contains("7900 XT") || n.contains("5070") || n.contains("9070") {
        return 86;
    }
    // Upper Mid-Range (70-84)
    if n.contains("4070") || n.contains("3080") || n.contains("7800 XT") || n.contains("6950") || n.contains("6900") {
        return 78;
    }
    if n.contains("4060 TI") || n.contains("3070") || n.contains("7700 XT") || n.contains("6800") || n.contains("5060 TI") {
        return 70;
    }
    // Mainstream Mid-Range (52-69)
    if n.contains("4060") || n.contains("3060 TI") || n.contains("6750") || n.contains("6700") || n.contains("B580") || n.contains("5060") {
        return 62;
    }
    if n.contains("3060") || n.contains("2080") || n.contains("2070") || n.contains("6650") || n.contains("6600 XT") || n.contains("A770") || n.contains("7600") {
        return 55;
    }
    // Entry Discrete (35-51)
    if n.contains("4050") || n.contains("3050") || n.contains("2060") || n.contains("1660") || n.contains("6600") || n.contains("A750") || n.contains("A580") {
        return 45;
    }
    if n.contains("1650") || n.contains("1060") || n.contains("1070") || n.contains("1080") || n.contains("580") || n.contains("570") || n.contains("6500") {
        return 38;
    }
    // Integrated / Low-end fallback based on VRAM & vendor
    if vendor_id == 0x8086 && !n.contains("ARC") {
        return 18;
    }
    if n.contains("RADEON(TM) GRAPHICS") || n.contains("VEGA") || n.contains("UHD") || n.contains("IRIS") {
        return 22;
    }
    if vram_mb >= 16000 {
        80
    } else if vram_mb >= 11000 {
        68
    } else if vram_mb >= 7500 {
        54
    } else if vram_mb >= 5500 {
        42
    } else if vram_mb >= 3500 {
        32
    } else {
        20
    }
}

pub fn estimate_cpu_tier(name: &str, physical_cores: usize, base_mhz: u64) -> u32 {
    let n = name.to_uppercase();
    let mut score: i32 = match physical_cores {
        16.. => 88,
        12..=15 => 82,
        8..=11 => 74,
        6..=7 => 62,
        4..=5 => 45,
        _ => 28,
    };
    if n.contains("X3D") {
        score += 14;
    }
    if n.contains("I9") || n.contains("RYZEN 9") || n.contains("ULTRA 9") {
        score += 8;
    } else if n.contains("I7") || n.contains("RYZEN 7") || n.contains("ULTRA 7") {
        score += 5;
    }
    if base_mhz >= 4000 {
        score += 5;
    } else if base_mhz > 0 && base_mhz < 2400 {
        score -= 6;
    }
    score.clamp(15, 100) as u32
}

pub fn collect_hardware_profile() -> HardwareProfile {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    std::thread::sleep(std::time::Duration::from_millis(160));
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let cpus = sys.cpus();
    let cpu_name = cpus
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_else(|| "Bilinmeyen İşlemci".to_string());
    let base_clock_mhz = cpus.first().map(|c| c.frequency()).unwrap_or(0);
    let logical_cores = cpus.len();
    let physical_cores = sys.physical_core_count().unwrap_or(logical_cores.max(1));
    let usage_pct = sys.global_cpu_usage();
    let peak_core_pct = cpus
        .iter()
        .map(|c| c.cpu_usage())
        .fold(0.0f32, f32::max);
    let cpu_tier = estimate_cpu_tier(&cpu_name, physical_cores, base_clock_mhz);

    let cpu = CpuInfo {
        name: cpu_name,
        physical_cores,
        logical_cores,
        base_clock_mhz,
        usage_pct,
        peak_core_pct,
        tier_score: cpu_tier,
    };

    let (power_plan, ram_speed, stick_count) = query_power_plan_and_ram();
    let channel_mode = match stick_count {
        Some(1) => "Single-Channel (Tek Kanal — Darboğaz Riski!)".to_string(),
        Some(2) => "Dual-Channel (Çift Kanal)".to_string(),
        Some(4) => "Dual / Quad-Channel (4 Modül)".to_string(),
        Some(n) => format!("{} Modül", n),
        None => "Bilinmiyor".to_string(),
    };

    let total_gb = (sys.total_memory() as f64) / (1024.0 * 1024.0 * 1024.0);
    let used_gb = (sys.used_memory() as f64) / (1024.0 * 1024.0 * 1024.0);
    let available_gb = (sys.available_memory() as f64) / (1024.0 * 1024.0 * 1024.0);

    let ram = RamInfo {
        total_gb: (total_gb * 10.0).round() / 10.0,
        used_gb: (used_gb * 10.0).round() / 10.0,
        available_gb: (available_gb * 10.0).round() / 10.0,
        speed_mhz: ram_speed,
        stick_count,
        channel_mode,
    };

    let gpus = query_dxgi_gpus();
    let primary_gpu = gpus.iter().find(|g| g.is_primary).cloned().or_else(|| gpus.first().cloned());
    let displays = query_displays();

    let disks_raw = Disks::new_with_refreshed_list();
    let disks: Vec<DiskInfo> = disks_raw
        .list()
        .iter()
        .map(|d| {
            let total = (d.total_space() as f64) / (1024.0 * 1024.0 * 1024.0);
            let free = (d.available_space() as f64) / (1024.0 * 1024.0 * 1024.0);
            let free_pct = if total > 0.0 { (free / total) * 100.0 } else { 0.0 };
            DiskInfo {
                mount_point: d.mount_point().to_string_lossy().to_string(),
                name: d.name().to_string_lossy().to_string(),
                file_system: d.file_system().to_string_lossy().to_string(),
                kind: format!("{:?}", d.kind()),
                total_gb: (total * 10.0).round() / 10.0,
                free_gb: (free * 10.0).round() / 10.0,
                free_pct: (free_pct * 10.0).round() / 10.0,
            }
        })
        .collect();

    #[cfg(windows)]
    let (hags_enabled, game_mode_enabled) = query_windows_gaming_registry();
    #[cfg(not(windows))]
    let (hags_enabled, game_mode_enabled) = (None, None);

    #[cfg(windows)]
    let (is_laptop, on_battery) = query_battery_status();
    #[cfg(not(windows))]
    let (is_laptop, on_battery) = (false, false);

    let os = OsEnvironmentInfo {
        os_name: System::name().unwrap_or_else(|| "Windows".to_string()),
        os_version: System::long_os_version().unwrap_or_else(|| "Windows".to_string()),
        hags_enabled,
        game_mode_enabled,
        power_plan,
        is_laptop,
        on_battery,
    };

    let gpu_score = primary_gpu.as_ref().map(|g| g.tier_score).unwrap_or(20);
    let combined = (gpu_score as f32 * 0.65 + cpu.tier_score as f32 * 0.35) as u32;
    let overall_gaming_tier = match combined {
        85..=100 => "S-Tier (4K / Ultra Enthusiast)",
        70..=84 => "A-Tier (1440p High-Refresh)",
        55..=69 => "B-Tier (1080p/1440p Sweet Spot)",
        40..=54 => "C-Tier (1080p Dengeli)",
        _ => "D-Tier (Verimlilik / Esports Odaklı)",
    }
    .to_string();

    HardwareProfile {
        gpus,
        primary_gpu,
        cpu,
        ram,
        displays,
        disks,
        os,
        overall_gaming_tier,
        scanned_at: Utc::now().to_rfc3339(),
    }
}
