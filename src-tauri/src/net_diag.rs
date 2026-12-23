use crate::models::{NetworkDiagReport, PingTargetResult};
use regex::Regex;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Detects active network adapter type (Wi-Fi vs Ethernet) and Default Gateway IP via Windows ipconfig.
fn detect_adapter_and_gateway() -> (String, String, Option<String>) {
    #[cfg(windows)]
    {
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "$r = Get-NetRoute -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue | Sort-Object RouteMetric | Select-Object -First 1; if ($r) { $a = Get-NetAdapter -InterfaceIndex $r.ifIndex -ErrorAction SilentlyContinue; Write-Output ($a.InterfaceDescription + '|' + $a.Name + '|' + $r.NextHop) }",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        if let Ok(o) = out {
            let text = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let parts: Vec<&str> = text.split('|').collect();
            if parts.len() >= 3 {
                let desc = parts[0].trim().to_string();
                let name = parts[1].trim().to_string();
                let gw = parts[2].trim().to_string();
                let combined = format!("{} {}", desc, name).to_uppercase();
                let conn_type = if combined.contains("WI-FI")
                    || combined.contains("WIFI")
                    || combined.contains("WIRELESS")
                    || combined.contains("WLAN")
                    || combined.contains("802.11")
                {
                    "Wi-Fi".to_string()
                } else if combined.contains("ETHERNET")
                    || combined.contains("GBE")
                    || combined.contains("REALTEK PCI")
                    || combined.contains("INTEL(R) ETHERNET")
                    || combined.contains("LAN")
                {
                    "Ethernet".to_string()
                } else {
                    "Ethernet / LAN".to_string()
                };
                let gw_opt = if !gw.is_empty() && gw != "0.0.0.0" {
                    Some(gw)
                } else {
                    None
                };
                return (
                    conn_type,
                    if desc.is_empty() { name } else { desc },
                    gw_opt,
                );
            }
        }
    }
    ("Unknown".into(), "Ağ Adaptörü".into(), None)
}

/// Runs native Windows `ping -n 4 -w 1000 <host>` and parses exact RTT samples, Jitter, and Packet Loss %.
fn ping_host(id: &str, label: &str, host: &str) -> PingTargetResult {
    let mut rtts: Vec<f32> = Vec::new();
    let count = 4usize;

    #[cfg(windows)]
    {
        if let Ok(out) = Command::new("ping")
            .args(["-n", "4", "-w", "1000", host])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            // Matches both English ("time=14ms", "time<1ms") and Turkish ("süre=14ms", "süre<1ms")
            if let Ok(re) = Regex::new(r"(?i)(?:time|s[uü]re)\s*([=<])\s*(\d+)\s*ms") {
                for cap in re.captures_iter(&text) {
                    let op = &cap[1];
                    let val: f32 = cap[2].parse().unwrap_or(1.0);
                    rtts.push(if op == "<" { 0.5 } else { val });
                }
            }
        }
    }

    let received = rtts.len();
    let loss_pct = (((count.saturating_sub(received)) as f32) / (count as f32)) * 100.0;

    if rtts.is_empty() {
        return PingTargetResult {
            id: id.into(),
            label: label.into(),
            host: host.into(),
            avg_ms: None,
            min_ms: None,
            max_ms: None,
            jitter_ms: None,
            packet_loss_pct: 100.0,
            status: "bad".into(),
        };
    }

    let sum: f32 = rtts.iter().sum();
    let avg = (sum / (rtts.len() as f32) * 10.0).round() / 10.0;
    let min = rtts.iter().cloned().fold(f32::INFINITY, f32::min);
    let max = rtts.iter().cloned().fold(0.0f32, f32::max);

    // Mean consecutive absolute difference = true network jitter (ms)
    let jitter = if rtts.len() >= 2 {
        let diffs: f32 = rtts.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
        ((diffs / ((rtts.len() - 1) as f32)) * 10.0).round() / 10.0
    } else {
        0.0
    };

    let status = if loss_pct >= 25.0 || avg >= 110.0 || jitter >= 25.0 {
        "bad"
    } else if loss_pct > 0.0 || avg >= 68.0 || jitter >= 12.0 {
        "warn"
    } else if avg <= 38.0 && jitter <= 5.0 {
        "excellent"
    } else {
        "good"
    };

    PingTargetResult {
        id: id.into(),
        label: label.into(),
        host: host.into(),
        avg_ms: Some(avg),
        min_ms: Some(min),
        max_ms: Some(max),
        jitter_ms: Some(jitter),
        packet_loss_pct: loss_pct.round(),
        status: status.into(),
    }
}

/// Runs a complete gaming network latency, jitter & Wi-Fi vs ISP root-cause diagnostic!
pub fn run_network_diagnostics() -> NetworkDiagReport {
    let (connection_type, adapter_name, gateway_ip) = detect_adapter_and_gateway();

    let mut targets = Vec::new();
    if let Some(gw) = gateway_ip.as_ref() {
        targets.push(ping_host("gateway", "Ev Modemi / Router (Yerel Ağ)", gw));
    }
    targets.push(ping_host("cloudflare", "Cloudflare DNS (ISS Çıkışı)", "1.1.1.1"));
    targets.push(ping_host("google", "Google DNS (Omurga)", "8.8.8.8"));
    targets.push(ping_host("eu_frankfurt", "Avrupa Oyun Sunucusu (EU-Central)", "dynamodb.eu-central-1.amazonaws.com"));

    let gw_res = targets.iter().find(|t| t.id == "gateway");
    let isp_res = targets.iter().find(|t| t.id == "cloudflare");
    let eu_res = targets.iter().find(|t| t.id == "eu_frankfurt");

    let gw_avg = gw_res.and_then(|t| t.avg_ms).unwrap_or(1.0);
    let gw_jitter = gw_res.and_then(|t| t.jitter_ms).unwrap_or(0.0);
    let gw_loss = gw_res.map(|t| t.packet_loss_pct).unwrap_or(0.0);

    let isp_avg = isp_res.and_then(|t| t.avg_ms);
    let isp_jitter = isp_res.and_then(|t| t.jitter_ms).unwrap_or(0.0);
    let isp_loss = isp_res.map(|t| t.packet_loss_pct).unwrap_or(100.0);

    let eu_avg = eu_res.and_then(|t| t.avg_ms);

    let (verdict, diagnosis_title, diagnosis_detail, recommendation) = if isp_avg.is_none() {
        (
            "offline",
            "İnternet Çıkışı Ölçülemedi".to_string(),
            "Modem veya dış sunucular ICMP ping paketlerine yanıt vermedi.".to_string(),
            "İnternet bağlantını ve Windows Güvenlik Duvarı kurallarını kontrol et.".to_string(),
        )
    } else if gw_avg >= 8.0 || gw_jitter >= 6.0 || gw_loss > 0.0 {
        (
            "wifi_issue",
            format!("Sorun Ev İçi Bağlantıda ({} Kaynaklı Lag!)", connection_type),
            format!(
                "Modemine giderken bile {:.1} ms ping ve {:.1} ms jitter (dalgalanma) oluşuyor. Oyun içi ani ışınlanma/takılma internet sağlayıcından değil ev içi ağdan kaynaklanıyor.",
                gw_avg, gw_jitter
            ),
            "Kesin çözüm: Mümkünse CAT6 Ethernet kablosuna geç; Wi-Fi zorunluysa 2.4 GHz yerine 5 GHz bandına bağlan ve modeme yaklaş.".to_string(),
        )
    } else if isp_loss > 0.0 || isp_jitter >= 12.0 || isp_avg.unwrap_or(0.0) >= 45.0 {
        (
            "isp_issue",
            "Ev Ağın Temiz — Dalgalanma İnternet Sağlayıcı (ISS) Hattında".to_string(),
            format!(
                "Modemin çok sağlıklı ({:.1} ms), fakat dış hatta {:.1} ms ping / {:.1} ms jitter (paket kaybı: %{:.0}) ölçüldü.",
                gw_avg,
                isp_avg.unwrap_or(0.0),
                isp_jitter,
                isp_loss
            ),
            "Evde arka planda upload/indirme (OneDrive, torrent, yayın) yapan cihaz yoksa ISS'inle hat gürültüsü/bufferbloat görüşmesi yap veya modem QoS aç.".to_string(),
        )
    } else {
        (
            "excellent",
            format!("E-Spor Seviyesi Temiz Bağlantı ({})", connection_type),
            format!(
                "Yerel modem {:.1} ms · ISS çıkışı {:.1} ms (Jitter {:.1} ms){}. Oyunlarda ağ kaynaklı takılma riski çok düşük.",
                gw_avg,
                isp_avg.unwrap_or(0.0),
                isp_jitter,
                eu_avg.map(|e| format!(" · Avrupa Oyun Sunucusu {:.0} ms", e)).unwrap_or_default()
            ),
            if connection_type == "Wi-Fi" {
                "Wi-Fi şu an gayet stabil; rekabetçi maçlarda sıfır jitter için yine de Ethernet kablosu altın standarttır.".to_string()
            } else {
                "Kablolu bağlantın ve ping kararlılığın mükemmel durumda — hiçbir ağ ayarıyla oynamana gerek yok!".to_string()
            },
        )
    };

    NetworkDiagReport {
        connection_type,
        adapter_name,
        gateway_ip,
        diagnosis_title,
        diagnosis_detail,
        recommendation,
        verdict: verdict.into(),
        targets,
    }
}
