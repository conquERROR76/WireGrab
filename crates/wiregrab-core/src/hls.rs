use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use url::Url;

use crate::models::{HlsAudioTrack, HlsVariant};

type Aes128CbcDec = cbc::Decryptor<aes::Aes128>;

/// Encryption parameters parsed from `#EXT-X-KEY`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HlsKeyInfo {
    pub method: String,
    pub uri: String,
    pub iv: Option<[u8; 16]>,
}

/// A single HLS media segment with its sequence index and optional encryption key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HlsSegment {
    pub url: String,
    pub sequence: u64,
    pub key: Option<HlsKeyInfo>,
}

/// Detailed result of parsing an HLS `.m3u8` playlist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HlsPlaylist {
    /// Master playlist containing quality variants and optional audio tracks.
    Master {
        best_variant_url: String,
        variants: Vec<HlsVariant>,
        audio_tracks: Vec<HlsAudioTrack>,
    },
    /// Media playlist containing ordered segment entries and optional init map.
    Media {
        init_map_url: Option<String>,
        segments: Vec<HlsSegment>,
        is_encrypted: bool,
    },
}

/// Parses an HLS `.m3u8` playlist text relative to `base_url`.
pub fn parse_m3u8(base_url: &str, body: &str) -> Result<HlsPlaylist, String> {
    let base = Url::parse(base_url).map_err(|e| format!("Invalid playlist URL: {e}"))?;

    let lines: Vec<&str> = body
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();

    if lines.iter().any(|l| l.starts_with("#EXT-X-STREAM-INF")) {
        let mut variants: Vec<HlsVariant> = Vec::new();
        let mut audio_tracks: Vec<HlsAudioTrack> = Vec::new();

        for line in &lines {
            if let Some(rest) = line.strip_prefix("#EXT-X-MEDIA:") {
                let attrs = parse_attributes(rest);
                if attrs.get("TYPE").map(|s| s.as_str()) == Some("AUDIO") {
                    if let Some(uri) = attrs.get("URI") {
                        if let Ok(resolved) = base.join(uri) {
                            let group_id = attrs.get("GROUP-ID").cloned().unwrap_or_default();
                            let name = attrs
                                .get("NAME")
                                .cloned()
                                .unwrap_or_else(|| "Audio".to_string());
                            let language = attrs.get("LANGUAGE").cloned();
                            let is_default = attrs
                                .get("DEFAULT")
                                .map(|v| v.eq_ignore_ascii_case("YES"))
                                .unwrap_or(false);
                            audio_tracks.push(HlsAudioTrack {
                                group_id,
                                name,
                                language,
                                url: resolved.to_string(),
                                is_default,
                            });
                        }
                    }
                }
            }
        }

        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            if let Some(rest) = line.strip_prefix("#EXT-X-STREAM-INF:") {
                let attrs = parse_attributes(rest);
                let bw = attrs
                    .get("BANDWIDTH")
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(0);
                let resolution = attrs.get("RESOLUTION").cloned();
                let codecs = attrs.get("CODECS").cloned();
                let audio_group = attrs.get("AUDIO").cloned();

                let mut j = i + 1;
                while j < lines.len() && lines[j].starts_with('#') {
                    j += 1;
                }
                if j < lines.len() {
                    if let Ok(resolved) = base.join(lines[j]) {
                        let label = build_variant_label(resolution.as_deref(), bw);
                        variants.push(HlsVariant {
                            url: resolved.to_string(),
                            bandwidth: bw,
                            resolution,
                            codecs,
                            audio_group,
                            label,
                        });
                    }
                }
                i = j + 1;
            } else {
                i += 1;
            }
        }

        if variants.is_empty() {
            return Err("Master playlist contained no valid variant streams".to_string());
        }

        // Sort highest quality first
        variants.sort_by(|a, b| b.bandwidth.cmp(&a.bandwidth));
        let best_variant_url = variants[0].url.clone();

        return Ok(HlsPlaylist::Master {
            best_variant_url,
            variants,
            audio_tracks,
        });
    }

    // Media playlist
    let mut media_seq: u64 = 0;
    let mut current_key: Option<HlsKeyInfo> = None;
    let mut init_map_url: Option<String> = None;
    let mut is_encrypted = false;
    let mut segments = Vec::new();

    for line in lines {
        if let Some(rest) = line.strip_prefix("#EXT-X-MEDIA-SEQUENCE:") {
            if let Ok(seq) = rest.trim().parse::<u64>() {
                media_seq = seq;
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXT-X-MAP:") {
            let attrs = parse_attributes(rest);
            if let Some(uri) = attrs.get("URI") {
                if let Ok(resolved) = base.join(uri) {
                    init_map_url = Some(resolved.to_string());
                }
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXT-X-KEY:") {
            let attrs = parse_attributes(rest);
            let method = attrs
                .get("METHOD")
                .map(|m| m.to_ascii_uppercase())
                .unwrap_or_else(|| "NONE".to_string());
            if method == "NONE" {
                current_key = None;
            } else if method == "AES-128" {
                if let Some(uri) = attrs.get("URI") {
                    if let Ok(resolved) = base.join(uri) {
                        let iv = attrs.get("IV").and_then(|s| parse_hex_iv(s));
                        current_key = Some(HlsKeyInfo {
                            method,
                            uri: resolved.to_string(),
                            iv,
                        });
                        is_encrypted = true;
                    }
                }
            } else {
                is_encrypted = true;
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if let Ok(resolved) = base.join(line) {
            segments.push(HlsSegment {
                url: resolved.to_string(),
                sequence: media_seq,
                key: current_key.clone(),
            });
            media_seq += 1;
        }
    }

    if segments.is_empty() {
        return Err("Media playlist contained no segments".to_string());
    }

    Ok(HlsPlaylist::Media {
        init_map_url,
        segments,
        is_encrypted,
    })
}

/// Decrypts an AES-128-CBC encrypted HLS segment with PKCS7 padding.
pub fn decrypt_aes128_cbc(
    ciphertext: &[u8],
    key: &[u8],
    iv: [u8; 16],
) -> Result<Vec<u8>, String> {
    if key.len() != 16 {
        return Err(format!("Invalid AES-128 key length: {}", key.len()));
    }
    let key_arr: [u8; 16] = key.try_into().map_err(|_| "Invalid key slice")?;
    let mut buf = ciphertext.to_vec();
    let decryptor = Aes128CbcDec::new(&key_arr.into(), &iv.into());
    let plain = decryptor
        .decrypt_padded_mut::<Pkcs7>(&mut buf)
        .map_err(|e| format!("AES-128 decryption failed: {e}"))?;
    Ok(plain.to_vec())
}

/// Derives the default HLS IV from a media sequence number (big-endian u128).
pub fn sequence_to_iv(sequence: u64) -> [u8; 16] {
    (sequence as u128).to_be_bytes()
}

fn build_variant_label(resolution: Option<&str>, bandwidth: u64) -> String {
    let bw_str = if bandwidth >= 1_000_000 {
        format!("{:.1} Mbps", bandwidth as f64 / 1_000_000.0)
    } else if bandwidth >= 1_000 {
        format!("{} kbps", bandwidth / 1_000)
    } else if bandwidth > 0 {
        format!("{bandwidth} bps")
    } else {
        String::new()
    };

    match (resolution, bw_str.is_empty()) {
        (Some(res), false) => {
            let tier = resolution_tier(res);
            if tier.is_empty() {
                format!("{res} • {bw_str}")
            } else {
                format!("{tier} ({res}) • {bw_str}")
            }
        }
        (Some(res), true) => res.to_string(),
        (None, false) => bw_str,
        (None, true) => "Auto".to_string(),
    }
}

fn resolution_tier(res: &str) -> &'static str {
    let mut parts = res.split(['x', 'X']);
    let w = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let h = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let min_dim = w.min(h);
    if min_dim >= 2160 {
        "4K"
    } else if min_dim >= 1440 {
        "1440p"
    } else if min_dim >= 1080 {
        "1080p"
    } else if min_dim >= 720 {
        "720p"
    } else if min_dim >= 480 {
        "480p"
    } else if min_dim >= 360 {
        "360p"
    } else {
        ""
    }
}

fn parse_hex_iv(raw: &str) -> Option<[u8; 16]> {
    let hex = raw
        .trim()
        .strip_prefix("0x")
        .or_else(|| raw.trim().strip_prefix("0X"))
        .unwrap_or(raw.trim());
    let padded = if hex.len() < 32 {
        format!("{:0>32}", hex)
    } else if hex.len() == 32 {
        hex.to_string()
    } else {
        return None;
    };
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = u8::from_str_radix(&padded[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

/// Parses HLS attribute lists like `BANDWIDTH=3500000,RESOLUTION=1920x1080,CODECS="avc1.640028,mp4a.40.2"`.
fn parse_attributes(input: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        while i < len && (bytes[i] == b',' || bytes[i] == b' ' || bytes[i] == b'\t') {
            i += 1;
        }
        let key_start = i;
        while i < len && bytes[i] != b'=' && bytes[i] != b',' {
            i += 1;
        }
        if i >= len || bytes[i] != b'=' {
            break;
        }
        let key = input[key_start..i].trim().to_ascii_uppercase();
        i += 1; // skip '='

        let val = if i < len && bytes[i] == b'"' {
            i += 1;
            let val_start = i;
            while i < len && bytes[i] != b'"' {
                i += 1;
            }
            let s = input[val_start..i].to_string();
            if i < len && bytes[i] == b'"' {
                i += 1;
            }
            s
        } else {
            let val_start = i;
            while i < len && bytes[i] != b',' {
                i += 1;
            }
            input[val_start..i].trim().to_string()
        };

        if !key.is_empty() {
            map.insert(key, val);
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_master_and_lists_all_variants_sorted() {
        let master = r#"#EXTM3U
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="aud",NAME="Turkish",LANGUAGE="tr",DEFAULT=YES,URI="audio/tr.m3u8"
#EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=640x360,AUDIO="aud"
low/index.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=3500000,RESOLUTION=1920x1080,AUDIO="aud"
high/index.m3u8
"#;
        let parsed = parse_m3u8("https://cdn.test/video/master.m3u8", master).unwrap();
        match parsed {
            HlsPlaylist::Master {
                best_variant_url,
                variants,
                audio_tracks,
            } => {
                assert_eq!(best_variant_url, "https://cdn.test/video/high/index.m3u8");
                assert_eq!(variants.len(), 2);
                assert_eq!(variants[0].resolution.as_deref(), Some("1920x1080"));
                assert_eq!(audio_tracks.len(), 1);
                assert_eq!(audio_tracks[0].url, "https://cdn.test/video/audio/tr.m3u8");
            }
            _ => panic!("Expected master playlist"),
        }
    }

    #[test]
    fn parses_encrypted_media_segments() {
        let media = r#"#EXTM3U
#EXT-X-MEDIA-SEQUENCE:10
#EXT-X-KEY:METHOD=AES-128,URI="key.bin",IV=0x0000000000000000000000000000000a
#EXTINF:6.0,
seg001.ts
#EXTINF:6.0,
seg002.ts
#EXT-X-ENDLIST
"#;
        let parsed = parse_m3u8("https://cdn.test/video/high/index.m3u8", media).unwrap();
        match parsed {
            HlsPlaylist::Media {
                segments,
                is_encrypted,
                ..
            } => {
                assert!(is_encrypted);
                assert_eq!(segments.len(), 2);
                assert_eq!(segments[0].sequence, 10);
                assert_eq!(segments[1].sequence, 11);
                assert_eq!(
                    segments[0].key.as_ref().unwrap().uri,
                    "https://cdn.test/video/high/key.bin"
                );
            }
            _ => panic!("Expected media playlist"),
        }
    }
}
