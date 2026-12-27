use quick_xml::events::Event;
use quick_xml::Reader;
use url::Url;

/// A single DASH representation's downloadable segment plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DashTrackPlan {
    pub id: String,
    pub mime_type: String,
    pub bandwidth: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub init_url: Option<String>,
    pub segment_urls: Vec<String>,
}

/// Parsed DASH `.mpd` download plan (best video + optional best audio track).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DashPlan {
    pub video: Option<DashTrackPlan>,
    pub audio: Option<DashTrackPlan>,
}

#[derive(Debug, Clone, Default)]
struct SegmentTemplateInfo {
    initialization: Option<String>,
    media: Option<String>,
    start_number: u64,
    timescale: u64,
    duration: Option<u64>,
    timeline: Vec<(Option<u64>, u64, i64)>, // (t, d, r)
}

#[derive(Debug, Clone, Default)]
struct AdaptationContext {
    mime_type: String,
    content_type: String,
    base_url: Option<String>,
    template: Option<SegmentTemplateInfo>,
}

#[derive(Debug, Clone, Default)]
struct RepresentationBuilder {
    id: String,
    mime_type: String,
    bandwidth: u64,
    width: Option<u32>,
    height: Option<u32>,
    base_url: Option<String>,
    template: Option<SegmentTemplateInfo>,
    list_init: Option<String>,
    list_segments: Vec<String>,
}

/// Parses a DASH `.mpd` XML manifest relative to `manifest_url`.
pub fn parse_mpd(manifest_url: &str, xml_body: &str) -> Result<DashPlan, String> {
    let manifest_base =
        Url::parse(manifest_url).map_err(|e| format!("Invalid MPD URL: {e}"))?;

    let mut reader = Reader::from_str(xml_body);
    reader.config_mut().trim_text(true);

    let mut mpd_duration_sec: Option<f64> = None;
    let mut mpd_base_url: Option<String> = None;
    let mut period_base_url: Option<String> = None;

    let mut in_adaptation = false;
    let mut in_representation = false;
    let mut in_segment_template = false;
    let mut in_segment_list = false;
    let mut in_base_url = false;
    let mut base_url_scope: u8 = 0; // 1=mpd, 2=period, 3=adaptation, 4=rep

    let mut cur_adapt = AdaptationContext::default();
    let mut cur_rep = RepresentationBuilder::default();
    let mut cur_template = SegmentTemplateInfo {
        start_number: 1,
        timescale: 1,
        ..Default::default()
    };

    let mut video_tracks: Vec<DashTrackPlan> = Vec::new();
    let mut audio_tracks: Vec<DashTrackPlan> = Vec::new();

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = local_name(e.name().as_ref());
                match name.as_str() {
                    "MPD" => {
                        if let Some(dur) = get_attr(&e, "mediaPresentationDuration") {
                            mpd_duration_sec = parse_iso8601_duration(&dur);
                        }
                    }
                    "BaseURL" => {
                        in_base_url = true;
                        base_url_scope = if in_representation {
                            4
                        } else if in_adaptation {
                            3
                        } else if period_base_url.is_some() {
                            2
                        } else {
                            1
                        };
                    }
                    "AdaptationSet" => {
                        in_adaptation = true;
                        cur_adapt = AdaptationContext {
                            mime_type: get_attr(&e, "mimeType").unwrap_or_default(),
                            content_type: get_attr(&e, "contentType").unwrap_or_default(),
                            base_url: None,
                            template: None,
                        };
                    }
                    "Representation" => {
                        in_representation = true;
                        cur_rep = RepresentationBuilder {
                            id: get_attr(&e, "id").unwrap_or_default(),
                            mime_type: get_attr(&e, "mimeType")
                                .unwrap_or_else(|| cur_adapt.mime_type.clone()),
                            bandwidth: get_attr(&e, "bandwidth")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(0),
                            width: get_attr(&e, "width").and_then(|v| v.parse().ok()),
                            height: get_attr(&e, "height").and_then(|v| v.parse().ok()),
                            base_url: None,
                            template: None,
                            list_init: None,
                            list_segments: Vec::new(),
                        };
                    }
                    "SegmentTemplate" => {
                        in_segment_template = true;
                        cur_template = parse_template_attrs(&e);
                    }
                    "SegmentList" => {
                        in_segment_list = true;
                    }
                    "Initialization" if in_segment_list => {
                        if let Some(src) = get_attr(&e, "sourceURL") {
                            cur_rep.list_init = Some(src);
                        }
                    }
                    "SegmentURL" if in_segment_list => {
                        if let Some(media) = get_attr(&e, "media") {
                            cur_rep.list_segments.push(media);
                        }
                    }
                    "S" if in_segment_template => {
                        push_timeline_entry(&e, &mut cur_template);
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(e)) => {
                let name = local_name(e.name().as_ref());
                match name.as_str() {
                    "Representation" => {
                        let rep = RepresentationBuilder {
                            id: get_attr(&e, "id").unwrap_or_default(),
                            mime_type: get_attr(&e, "mimeType")
                                .unwrap_or_else(|| cur_adapt.mime_type.clone()),
                            bandwidth: get_attr(&e, "bandwidth")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(0),
                            width: get_attr(&e, "width").and_then(|v| v.parse().ok()),
                            height: get_attr(&e, "height").and_then(|v| v.parse().ok()),
                            base_url: None,
                            template: None,
                            list_init: None,
                            list_segments: Vec::new(),
                        };
                        let effective_base = resolve_chain(
                            &manifest_base,
                            &[
                                mpd_base_url.as_deref(),
                                period_base_url.as_deref(),
                                cur_adapt.base_url.as_deref(),
                            ],
                        );
                        if let Some(plan) = build_track_plan(
                            &rep,
                            &cur_adapt,
                            &effective_base,
                            mpd_duration_sec,
                        ) {
                            let is_audio = plan.mime_type.starts_with("audio/")
                                || cur_adapt.content_type.eq_ignore_ascii_case("audio");
                            let is_video = plan.mime_type.starts_with("video/")
                                || cur_adapt.content_type.eq_ignore_ascii_case("video");
                            if is_video {
                                video_tracks.push(plan);
                            } else if is_audio {
                                audio_tracks.push(plan);
                            }
                        }
                    }
                    "SegmentTemplate" => {
                        let tmpl = parse_template_attrs(&e);
                        if in_representation {
                            cur_rep.template = Some(tmpl);
                        } else if in_adaptation {
                            cur_adapt.template = Some(tmpl);
                        }
                    }
                    "S" if in_segment_template => {
                        push_timeline_entry(&e, &mut cur_template);
                    }
                    "Initialization" if in_segment_list => {
                        if let Some(src) = get_attr(&e, "sourceURL") {
                            cur_rep.list_init = Some(src);
                        }
                    }
                    "SegmentURL" if in_segment_list => {
                        if let Some(media) = get_attr(&e, "media") {
                            cur_rep.list_segments.push(media);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(t)) if in_base_url => {
                if let Ok(text) = t.unescape() {
                    let s = text.trim().to_string();
                    if !s.is_empty() {
                        match base_url_scope {
                            4 => cur_rep.base_url = Some(s),
                            3 => cur_adapt.base_url = Some(s),
                            2 => period_base_url = Some(s),
                            _ => mpd_base_url = Some(s),
                        }
                    }
                }
            }
            Ok(Event::End(e)) => {
                let name = local_name(e.name().as_ref());
                match name.as_str() {
                    "BaseURL" => {
                        in_base_url = false;
                    }
                    "SegmentTemplate" => {
                        in_segment_template = false;
                        if in_representation {
                            cur_rep.template = Some(cur_template.clone());
                        } else if in_adaptation {
                            cur_adapt.template = Some(cur_template.clone());
                        }
                    }
                    "SegmentList" => {
                        in_segment_list = false;
                    }
                    "Representation" => {
                        in_representation = false;
                        let effective_base = resolve_chain(
                            &manifest_base,
                            &[
                                mpd_base_url.as_deref(),
                                period_base_url.as_deref(),
                                cur_adapt.base_url.as_deref(),
                                cur_rep.base_url.as_deref(),
                            ],
                        );
                        if let Some(plan) = build_track_plan(
                            &cur_rep,
                            &cur_adapt,
                            &effective_base,
                            mpd_duration_sec,
                        ) {
                            let is_audio = plan.mime_type.starts_with("audio/")
                                || cur_adapt.content_type.eq_ignore_ascii_case("audio");
                            let is_video = plan.mime_type.starts_with("video/")
                                || cur_adapt.content_type.eq_ignore_ascii_case("video");
                            if is_video {
                                video_tracks.push(plan);
                            } else if is_audio {
                                audio_tracks.push(plan);
                            }
                        }
                    }
                    "AdaptationSet" => {
                        in_adaptation = false;
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(format!("MPD XML parse error: {err}")),
            _ => {}
        }
        buf.clear();
    }

    video_tracks.sort_by(|a, b| b.bandwidth.cmp(&a.bandwidth));
    audio_tracks.sort_by(|a, b| b.bandwidth.cmp(&a.bandwidth));

    if video_tracks.is_empty() && audio_tracks.is_empty() {
        return Err("MPD manifest contained no downloadable video or audio representations".into());
    }

    Ok(DashPlan {
        video: video_tracks.into_iter().next(),
        audio: audio_tracks.into_iter().next(),
    })
}

fn build_track_plan(
    rep: &RepresentationBuilder,
    adapt: &AdaptationContext,
    base: &Url,
    mpd_duration_sec: Option<f64>,
) -> Option<DashTrackPlan> {
    let mut init_url: Option<String> = None;
    let mut segment_urls: Vec<String> = Vec::new();

    if !rep.list_segments.is_empty() {
        if let Some(init) = &rep.list_init {
            init_url = base.join(init).ok().map(|u| u.to_string());
        }
        for seg in &rep.list_segments {
            if let Ok(u) = base.join(seg) {
                segment_urls.push(u.to_string());
            }
        }
    } else if let Some(tmpl) = rep.template.as_ref().or(adapt.template.as_ref()) {
        if let Some(init_tpl) = &tmpl.initialization {
            let rendered = render_template(init_tpl, &rep.id, rep.bandwidth, None, None);
            init_url = base.join(&rendered).ok().map(|u| u.to_string());
        }

        if let Some(media_tpl) = &tmpl.media {
            if !tmpl.timeline.is_empty() {
                let mut cur_time: u64 = 0;
                let mut number = tmpl.start_number;
                for &(t_opt, d, r) in &tmpl.timeline {
                    if let Some(t) = t_opt {
                        cur_time = t;
                    }
                    let repeat = if r < 0 { 0 } else { r as u64 };
                    for _ in 0..=repeat {
                        let rendered = render_template(
                            media_tpl,
                            &rep.id,
                            rep.bandwidth,
                            Some(number),
                            Some(cur_time),
                        );
                        if let Ok(u) = base.join(&rendered) {
                            segment_urls.push(u.to_string());
                        }
                        cur_time = cur_time.saturating_add(d);
                        number += 1;
                    }
                }
            } else if let (Some(seg_dur), Some(total_sec)) = (tmpl.duration, mpd_duration_sec) {
                let ts = tmpl.timescale.max(1) as f64;
                let seg_sec = seg_dur as f64 / ts;
                if seg_sec > 0.0 {
                    let count = (total_sec / seg_sec).ceil().clamp(1.0, 5000.0) as u64;
                    for i in 0..count {
                        let num = tmpl.start_number + i;
                        let rendered = render_template(
                            media_tpl,
                            &rep.id,
                            rep.bandwidth,
                            Some(num),
                            Some(i * seg_dur),
                        );
                        if let Ok(u) = base.join(&rendered) {
                            segment_urls.push(u.to_string());
                        }
                    }
                }
            }
        }
    } else if rep.base_url.is_some() {
        // Single-file progressive DASH representation (BaseURL points directly to the MP4/WebM)
        segment_urls.push(base.to_string());
    }

    if segment_urls.is_empty() {
        return None;
    }

    Some(DashTrackPlan {
        id: rep.id.clone(),
        mime_type: rep.mime_type.clone(),
        bandwidth: rep.bandwidth,
        width: rep.width,
        height: rep.height,
        init_url,
        segment_urls,
    })
}

fn render_template(
    tpl: &str,
    rep_id: &str,
    bandwidth: u64,
    number: Option<u64>,
    time: Option<u64>,
) -> String {
    let mut out = tpl
        .replace("$RepresentationID$", rep_id)
        .replace("$Bandwidth$", &bandwidth.to_string());
    if let Some(n) = number {
        out = out.replace("$Number$", &n.to_string());
    }
    if let Some(t) = time {
        out = out.replace("$Time$", &t.to_string());
    }
    out
}

fn parse_template_attrs(e: &quick_xml::events::BytesStart<'_>) -> SegmentTemplateInfo {
    SegmentTemplateInfo {
        initialization: get_attr(e, "initialization"),
        media: get_attr(e, "media"),
        start_number: get_attr(e, "startNumber")
            .and_then(|v| v.parse().ok())
            .unwrap_or(1),
        timescale: get_attr(e, "timescale")
            .and_then(|v| v.parse().ok())
            .unwrap_or(1),
        duration: get_attr(e, "duration").and_then(|v| v.parse().ok()),
        timeline: Vec::new(),
    }
}

fn push_timeline_entry(e: &quick_xml::events::BytesStart<'_>, tmpl: &mut SegmentTemplateInfo) {
    let t = get_attr(e, "t").and_then(|v| v.parse::<u64>().ok());
    let d = get_attr(e, "d").and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
    let r = get_attr(e, "r").and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    if d > 0 {
        tmpl.timeline.push((t, d, r));
    }
}

fn resolve_chain(root: &Url, parts: &[Option<&str>]) -> Url {
    let mut current = root.clone();
    for p in parts.iter().flatten() {
        if let Ok(next) = current.join(p) {
            current = next;
        }
    }
    current
}

fn local_name(raw: &[u8]) -> String {
    let s = std::str::from_utf8(raw).unwrap_or("");
    s.rsplit(':').next().unwrap_or(s).to_string()
}

fn get_attr(e: &quick_xml::events::BytesStart<'_>, name: &str) -> Option<String> {
    for attr in e.attributes().flatten() {
        if attr.key.as_ref() == name.as_bytes() {
            return attr.unescape_value().ok().map(|v| v.to_string());
        }
    }
    None
}

/// Parses ISO 8601 duration strings like `PT1H2M30.5S` into seconds.
pub fn parse_iso8601_duration(s: &str) -> Option<f64> {
    let rest = s.trim().strip_prefix("PT")?;
    let mut total = 0.0;
    let mut num_buf = String::new();
    for ch in rest.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            num_buf.push(ch);
        } else {
            let val: f64 = num_buf.parse().ok()?;
            num_buf.clear();
            match ch {
                'H' | 'h' => total += val * 3600.0,
                'M' | 'm' => total += val * 60.0,
                'S' | 's' => total += val,
                _ => return None,
            }
        }
    }
    if total > 0.0 {
        Some(total)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_segment_template_mpd() {
        let mpd = r#"<?xml version="1.0" encoding="UTF-8"?>
<MPD mediaPresentationDuration="PT12S">
  <Period>
    <AdaptationSet mimeType="video/mp4">
      <SegmentTemplate timescale="1000" duration="4000" startNumber="1" initialization="init-$RepresentationID$.m4s" media="chunk-$RepresentationID$-$Number$.m4s" />
      <Representation id="v720" bandwidth="1500000" width="1280" height="720" />
      <Representation id="v1080" bandwidth="4000000" width="1920" height="1080" />
    </AdaptationSet>
    <AdaptationSet mimeType="audio/mp4">
      <SegmentTemplate timescale="1000" duration="4000" startNumber="1" initialization="init-$RepresentationID$.m4s" media="chunk-$RepresentationID$-$Number$.m4s" />
      <Representation id="a128" bandwidth="128000" />
    </AdaptationSet>
  </Period>
</MPD>"#;
        let plan = parse_mpd("https://cdn.test/dash/manifest.mpd", mpd).unwrap();
        let vid = plan.video.unwrap();
        assert_eq!(vid.id, "v1080");
        assert_eq!(
            vid.init_url.as_deref(),
            Some("https://cdn.test/dash/init-v1080.m4s")
        );
        assert_eq!(vid.segment_urls.len(), 3);
        assert_eq!(
            vid.segment_urls[0],
            "https://cdn.test/dash/chunk-v1080-1.m4s"
        );
        let aud = plan.audio.unwrap();
        assert_eq!(aud.id, "a128");
        assert_eq!(aud.segment_urls.len(), 3);
    }
}
