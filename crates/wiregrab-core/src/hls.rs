use url::Url;

/// Result of parsing an HLS `.m3u8` playlist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HlsPlaylist {
    /// Master playlist containing quality variants; holds the highest-bandwidth variant URL.
    Master { best_variant_url: String },
    /// Media playlist containing ordered segment URLs.
    Media { segment_urls: Vec<String> },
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
        let mut best_bw: u64 = 0;
        let mut best_url: Option<String> = None;

        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            if line.starts_with("#EXT-X-STREAM-INF") {
                let bw = parse_bandwidth(line).unwrap_or(0);
                // Next non-comment line is the variant URI
                let mut j = i + 1;
                while j < lines.len() && lines[j].starts_with('#') {
                    j += 1;
                }
                if j < lines.len() {
                    if let Ok(resolved) = base.join(lines[j]) {
                        if best_url.is_none() || bw >= best_bw {
                            best_bw = bw;
                            best_url = Some(resolved.to_string());
                        }
                    }
                }
                i = j + 1;
            } else {
                i += 1;
            }
        }

        return best_url
            .map(|best_variant_url| HlsPlaylist::Master { best_variant_url })
            .ok_or_else(|| "Master playlist contained no valid variant streams".to_string());
    }

    // Media playlist: collect all non-comment lines as segment URLs
    let mut segments = Vec::new();
    for line in lines {
        if line.starts_with('#') {
            continue;
        }
        if let Ok(resolved) = base.join(line) {
            segments.push(resolved.to_string());
        }
    }

    if segments.is_empty() {
        return Err("Media playlist contained no segments".to_string());
    }

    Ok(HlsPlaylist::Media {
        segment_urls: segments,
    })
}

fn parse_bandwidth(ext_stream_inf: &str) -> Option<u64> {
    for part in ext_stream_inf.split(',') {
        let p = part.trim();
        if let Some(rest) = p.strip_prefix("BANDWIDTH=") {
            return rest.trim().parse::<u64>().ok();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_master_and_picks_highest_bandwidth() {
        let master = r#"#EXTM3U
#EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=640x360
low/index.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=3500000,RESOLUTION=1920x1080
high/index.m3u8
"#;
        let parsed = parse_m3u8("https://cdn.test/video/master.m3u8", master).unwrap();
        assert_eq!(
            parsed,
            HlsPlaylist::Master {
                best_variant_url: "https://cdn.test/video/high/index.m3u8".to_string()
            }
        );
    }

    #[test]
    fn parses_media_segments() {
        let media = r#"#EXTM3U
#EXT-X-TARGETDURATION:6
#EXTINF:6.0,
seg001.ts
#EXTINF:6.0,
seg002.ts
#EXT-X-ENDLIST
"#;
        let parsed = parse_m3u8("https://cdn.test/video/high/index.m3u8", media).unwrap();
        assert_eq!(
            parsed,
            HlsPlaylist::Media {
                segment_urls: vec![
                    "https://cdn.test/video/high/seg001.ts".to_string(),
                    "https://cdn.test/video/high/seg002.ts".to_string(),
                ]
            }
        );
    }
}
