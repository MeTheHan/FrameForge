use crate::models::{ImportedShareProfile, SettingChange};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SharePayload {
    v: u8,
    g: String, // game_name
    p: String, // profile_key
    m: String, // target_mode
    gpu: String,
    s: HashMap<String, String>, // key -> recommended_value
}

const B64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn encode_base64url(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() * 4) / 3 + 4);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i];
        let b1 = if i + 1 < input.len() { input[i + 1] } else { 0 };
        let b2 = if i + 2 < input.len() { input[i + 2] } else { 0 };

        out.push(B64_ALPHABET[(b0 >> 2) as usize] as char);
        out.push(B64_ALPHABET[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < input.len() {
            out.push(B64_ALPHABET[(((b1 & 0x0F) << 2) | (b2 >> 6)) as usize] as char);
        }
        if i + 2 < input.len() {
            out.push(B64_ALPHABET[(b2 & 0x3F) as usize] as char);
        }
        i += 3;
    }
    out
}

fn decode_base64url(input: &str) -> Result<Vec<u8>, String> {
    let mut table = [255u8; 256];
    for (idx, &ch) in B64_ALPHABET.iter().enumerate() {
        table[ch as usize] = idx as u8;
    }
    table[b'+' as usize] = 62;
    table[b'/' as usize] = 63;

    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace() && *b != b'=')
        .collect();

    let mut out = Vec::with_capacity((clean.len() * 3) / 4);
    let mut buf = 0u32;
    let mut bits = 0u32;

    for b in clean {
        let val = table[b as usize];
        if val == 255 {
            return Err("Geçersiz paylaşım kodu karakteri.".into());
        }
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}

/// Exports a compact, portable `FF5-...` Share Code for Discord / Reddit / friends!
pub fn export_share_code(
    game_name: &str,
    profile_key: &str,
    target_mode: &str,
    gpu_hint: &str,
    changes: &[SettingChange],
) -> Result<String, String> {
    let mut settings = HashMap::new();
    for c in changes {
        settings.insert(c.key.clone(), c.recommended_value.clone());
    }
    let payload = SharePayload {
        v: 5,
        g: game_name.to_string(),
        p: profile_key.to_string(),
        m: target_mode.to_string(),
        gpu: gpu_hint.to_string(),
        s: settings,
    };
    let json = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;
    Ok(format!("FF5-{}", encode_base64url(&json)))
}

/// Decodes an imported `FF5-...` Share Code cleanly and safely.
pub fn import_share_code(code: &str) -> Result<ImportedShareProfile, String> {
    let trimmed = code.trim();
    let body = trimmed
        .strip_prefix("FF5-")
        .ok_or_else(|| "Kod 'FF5-' öneki ile başlamalıdır.".to_string())?;

    let raw = decode_base64url(body)?;
    let payload: SharePayload = serde_json::from_slice(&raw)
        .map_err(|_| "Paylaşım kodu bozuk veya eksik kopyalanmış.".to_string())?;

    if payload.s.is_empty() {
        return Err("Paylaşım kodunda geçerli ayar bulunamadı.".into());
    }

    Ok(ImportedShareProfile {
        game_name: payload.g,
        profile_key: payload.p,
        target_mode: payload.m,
        gpu_hint: payload.gpu,
        settings: payload.s,
    })
}
