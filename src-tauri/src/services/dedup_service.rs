use std::collections::{HashMap, HashSet};

use regex::Regex;
use serde_json::Value;
use unicode_normalization::UnicodeNormalization;

use crate::models::{DuplicateRecord, PlaylistAnalysis, TrackItem};

/// Motor de normalización y deduplicación inteligente de playlists en Rust.
/// Mantiene variantes reales (Remix, Live, Acoustic, Slowed, Cover) y nunca fusiona
/// canciones de artistas distintos con el mismo título.
pub struct DedupService {
    noise_brackets_re: Regex,
    noise_suffix_re: Regex,
    feat_re: Regex,
    topic_suffix_re: Regex,
    vevo_suffix_re: Regex,
    official_channel_re: Regex,
    variant_patterns: Vec<(&'static str, Regex)>,
}

impl Default for DedupService {
    fn default() -> Self {
        Self::new()
    }
}

impl DedupService {
    pub fn new() -> Self {
        Self {
            noise_brackets_re: Regex::new(
                r"(?i)[\(\[\{]\s*(?:official\s*(?:music\s*)?(?:video|audio|lyric(?:s)?(?:\s*video)?|visualizer|mv|hd|4k)|video\s*oficial|audio\s*oficial|letra(?:\s*oficial)?|con\s*letra|sub\.?\s*español|lyric(?:s)?(?:\s*video)?|visualizer|hd|hq|4k|uhd|1080p|720p|full\s*hd|remastered(?:\s*\d{4})?|explicit|clean|prod\.?\s*by[^)\]\}]*|explicit\s*version|album\s*version|single\s*version|radio\s*edit)\s*[\)\]\}]"
            ).expect("regex válido"),
            noise_suffix_re: Regex::new(
                r"(?i)(?:\s*[-|•/]\s*|\s+)(?:official\s*(?:music\s*)?(?:video|audio|lyric(?:s)?\s*video|visualizer|mv)|video\s*oficial|audio\s*oficial|con\s*letra|lyric(?:s)?\s*video|hd|hq|4k|1080p)\s*$"
            ).expect("regex válido"),
            feat_re: Regex::new(
                r"(?i)[\(\[]?\s*(?:feat\.?|ft\.?|featuring|with|con|x)\s+[^)\]\-]+[\)\]]?"
            ).expect("regex válido"),
            topic_suffix_re: Regex::new(r"(?i)\s*-\s*Topic$").expect("regex válido"),
            vevo_suffix_re: Regex::new(r"(?i)VEVO$").expect("regex válido"),
            official_channel_re: Regex::new(r"(?i)\s*(?:Official|Oficial|Music|Channel)\s*$")
                .expect("regex válido"),
            variant_patterns: vec![
                ("remix", Regex::new(r"(?i)\b(remix|rmx|bootleg|flip)\b").unwrap()),
                ("live", Regex::new(r"(?i)\b(live|en vivo|concierto|session|unplugged|tiny desk|mtv)\b").unwrap()),
                ("acoustic", Regex::new(r"(?i)\b(acoustic|acustico|acústico)\b").unwrap()),
                ("instrumental", Regex::new(r"(?i)\b(instrumental|karaoke|backing track)\b").unwrap()),
                ("slowed", Regex::new(r"(?i)\b(slowed|reverb|sped up|speed up|nightcore|8d)\b").unwrap()),
                ("cover", Regex::new(r"(?i)\b(cover|tribute|version|versión)\b").unwrap()),
            ],
        }
    }

    pub fn normalize_text(text: &str) -> String {
        let stripped: String = text
            .nfkd()
            .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
            .collect();
        let lower = stripped.to_lowercase().replace('&', " and ");
        let mut out = String::with_capacity(lower.len());
        let mut prev_space = true;
        for ch in lower.chars() {
            if ch.is_ascii_alphanumeric() {
                out.push(ch);
                prev_space = false;
            } else if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        }
        out.trim().to_string()
    }

    fn detect_variant(&self, raw_title: &str) -> String {
        let mut found: Vec<&str> = self
            .variant_patterns
            .iter()
            .filter(|(_, re)| re.is_match(raw_title))
            .map(|(name, _)| *name)
            .collect();
        if found.is_empty() {
            "original".to_string()
        } else {
            found.sort_unstable();
            found.join("+")
        }
    }

    fn clean_uploader(&self, uploader: &str) -> String {
        let mut s = self.topic_suffix_re.replace(uploader.trim(), "").trim().to_string();
        if self.vevo_suffix_re.is_match(&s) && s.len() > 4 {
            s = self.vevo_suffix_re.replace(&s, "").trim().to_string();
        }
        self.official_channel_re.replace(&s, "").trim().to_string()
    }

    pub fn clean_title_noise(&self, title: &str) -> String {
        let mut cleaned = title.trim().to_string();
        for _ in 0..3 {
            let prev = cleaned.clone();
            cleaned = self.noise_brackets_re.replace_all(&cleaned, "").trim().to_string();
            cleaned = self.noise_suffix_re.replace_all(&cleaned, "").trim().to_string();
            if cleaned == prev {
                break;
            }
        }
        cleaned
            .trim_matches(|c: char| matches!(c, ' ' | '-' | '|' | '•'))
            .to_string()
    }

    fn parse_artist_and_title(&self, entry: &Value) -> (String, String) {
        let raw_title = entry.get("title").and_then(|v| v.as_str()).unwrap_or("").trim();
        let uploader = entry
            .get("uploader")
            .or_else(|| entry.get("channel"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();

        let yt_track = entry.get("track").and_then(|v| v.as_str()).unwrap_or("").trim();
        let yt_artist = entry
            .get("artist")
            .or_else(|| entry.get("creator"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();

        if !yt_track.is_empty() && !yt_artist.is_empty() {
            let primary = yt_artist.split(',').next().unwrap_or(yt_artist).trim();
            return (self.clean_uploader(primary), self.clean_title_noise(yt_track));
        }

        let cleaned_title = self.clean_title_noise(raw_title);
        for sep in [" - ", " – ", " — ", " | ", " : "] {
            if let Some((left, right)) = cleaned_title.split_once(sep) {
                let l = left.trim();
                let r = right.trim();
                if !l.is_empty() && !r.is_empty() {
                    let up_clean = self.clean_uploader(uploader);
                    if !up_clean.is_empty() && Self::normalize_text(r) == Self::normalize_text(&up_clean) {
                        return (up_clean, self.clean_title_noise(l));
                    }
                    if l.len() <= 60 {
                        return (self.clean_uploader(l), self.clean_title_noise(r));
                    }
                }
            }
        }

        let artist = self.clean_uploader(uploader);
        (
            if artist.is_empty() { "Desconocido".to_string() } else { artist },
            cleaned_title,
        )
    }

    fn build_norm_key(&self, artist: &str, title: &str, variant: &str) -> String {
        let base_title = self.feat_re.replace_all(title, "");
        let base_artist = self.feat_re.replace_all(artist, "");
        format!(
            "{}::{}::{}",
            Self::normalize_text(&base_artist),
            Self::normalize_text(&base_title),
            variant
        )
    }

    fn score_entry(&self, entry: &Value, variant: &str) -> f64 {
        let mut score = 0.0;
        let uploader = entry
            .get("uploader")
            .or_else(|| entry.get("channel"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let raw_title = entry
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_lowercase();
        let duration = entry.get("duration").and_then(|v| v.as_f64());

        if self.topic_suffix_re.is_match(uploader) {
            score += 50.0;
        }
        if entry.get("track").is_some() && entry.get("artist").is_some() {
            score += 25.0;
        }
        if raw_title.contains("official audio") || raw_title.contains("audio oficial") {
            score += 20.0;
        } else if raw_title.contains("official music video")
            || raw_title.contains("official video")
            || raw_title.contains("video oficial")
        {
            score += 10.0;
        } else if raw_title.contains("lyric") || raw_title.contains("letra") {
            score += 5.0;
        }

        if self.vevo_suffix_re.is_match(uploader) {
            score += 12.0;
        }

        if let Some(d) = duration {
            if (60.0..=480.0).contains(&d) {
                score += 10.0;
            } else if d > 600.0 {
                score -= 20.0;
            } else if d < 30.0 {
                score -= 15.0;
            }
        }

        if variant == "original" {
            score += 2.0;
        }
        score
    }

    /// Similitud de Sørensen-Dice basada en bigramas para comparar títulos y artistas rápido en Rust.
    fn similarity(a: &str, b: &str) -> f64 {
        if a == b {
            return 1.0;
        }
        let ca: Vec<char> = a.chars().collect();
        let cb: Vec<char> = b.chars().collect();
        if ca.len() < 2 || cb.len() < 2 {
            return 0.0;
        }
        let mut bigrams_a: HashMap<(char, char), usize> = HashMap::new();
        for w in ca.windows(2) {
            *bigrams_a.entry((w[0], w[1])).or_insert(0) += 1;
        }
        let mut matches = 0usize;
        for w in cb.windows(2) {
            if let Some(cnt) = bigrams_a.get_mut(&(w[0], w[1])) {
                if *cnt > 0 {
                    *cnt -= 1;
                    matches += 1;
                }
            }
        }
        (2.0 * matches as f64) / ((ca.len() - 1 + cb.len() - 1) as f64)
    }

    fn is_duplicate(a: &TrackItem, b: &TrackItem) -> bool {
        if a.variant != b.variant {
            return false;
        }
        if a.norm_key == b.norm_key {
            return true;
        }

        let mut pa = a.norm_key.splitn(3, "::");
        let (a_artist, a_title) = (pa.next().unwrap_or(""), pa.next().unwrap_or(""));
        let mut pb = b.norm_key.splitn(3, "::");
        let (b_artist, b_title) = (pb.next().unwrap_or(""), pb.next().unwrap_or(""));

        if a_title.is_empty() || b_title.is_empty() {
            return false;
        }

        let a_art = a_artist.replace(' ', "");
        let b_art = b_artist.replace(' ', "");
        if a_art.is_empty() || b_art.is_empty() {
            return false;
        }

        let same_artist = a_art == b_art
            || (a_art.len() >= 4 && b_art.len() >= 4 && (a_art.contains(&b_art) || b_art.contains(&a_art)))
            || Self::similarity(&a_art, &b_art) >= 0.85;

        same_artist && Self::similarity(a_title, b_title) >= 0.88
    }

    pub fn analyze_entries(
        &self,
        playlist_title: String,
        playlist_url: String,
        entries: &[Value],
        skip_duplicates: bool,
        skip_long_mixes: bool,
    ) -> PlaylistAnalysis {
        let mut kept: Vec<TrackItem> = Vec::new();
        let mut duplicates: Vec<DuplicateRecord> = Vec::new();
        let mut unavailable_count = 0usize;
        let mut seen_ids: HashSet<String> = HashSet::new();
        let mut buckets: HashMap<String, Vec<usize>> = HashMap::new();

        for entry in entries {
            let video_id = entry
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let raw_title = entry
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();

            if video_id.is_empty()
                || matches!(
                    raw_title.as_str(),
                    "[Deleted video]" | "[Private video]" | "Deleted video" | "Private video"
                )
            {
                unavailable_count += 1;
                continue;
            }

            let duration_sec = entry.get("duration").and_then(|v| v.as_u64());
            if skip_long_mixes && duration_sec.unwrap_or(0) > 900 {
                duplicates.push(DuplicateRecord {
                    skipped_id: video_id,
                    skipped_title: raw_title,
                    kept_id: None,
                    kept_title: None,
                    reason: "Mix/video largo omitido (> 15 min)".to_string(),
                });
                continue;
            }

            if !seen_ids.insert(video_id.clone()) {
                duplicates.push(DuplicateRecord {
                    skipped_id: video_id,
                    skipped_title: raw_title,
                    kept_id: None,
                    kept_title: None,
                    reason: "Mismo ID de video repetido".to_string(),
                });
                continue;
            }

            let uploader = entry
                .get("uploader")
                .or_else(|| entry.get("channel"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let (artist, title) = self.parse_artist_and_title(entry);
            let variant = self.detect_variant(&raw_title);
            let norm_key = self.build_norm_key(&artist, &title, &variant);
            let score = self.score_entry(entry, &variant);
            let url = entry
                .get("webpage_url")
                .or_else(|| entry.get("url"))
                .and_then(|v| v.as_str())
                .filter(|u| u.starts_with("http"))
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={video_id}"));

            let item = TrackItem {
                video_id,
                url,
                raw_title,
                uploader,
                artist,
                title,
                duration_sec,
                variant: variant.clone(),
                norm_key: norm_key.clone(),
                score,
            };

            if !skip_duplicates {
                kept.push(item);
                continue;
            }

            let title_part = norm_key.split("::").nth(1).unwrap_or("");
            let first_word = title_part.split(' ').next().unwrap_or("");
            let bucket_key = format!("{variant}::{first_word}");
            let bucket = buckets.entry(bucket_key).or_default();

            let matched = bucket
                .iter()
                .copied()
                .find(|&idx| Self::is_duplicate(&kept[idx], &item));

            match matched {
                None => {
                    bucket.push(kept.len());
                    kept.push(item);
                }
                Some(idx) => {
                    if item.score > kept[idx].score {
                        let old = std::mem::replace(&mut kept[idx], item.clone());
                        duplicates.push(DuplicateRecord {
                            skipped_id: old.video_id,
                            skipped_title: old.raw_title,
                            kept_id: Some(item.video_id),
                            kept_title: Some(item.raw_title),
                            reason: "Reemplazada por versión de mejor calidad".to_string(),
                        });
                    } else {
                        duplicates.push(DuplicateRecord {
                            skipped_id: item.video_id,
                            skipped_title: item.raw_title,
                            kept_id: Some(kept[idx].video_id.clone()),
                            kept_title: Some(kept[idx].raw_title.clone()),
                            reason: "Canción duplicada".to_string(),
                        });
                    }
                }
            }
        }

        PlaylistAnalysis {
            playlist_title,
            playlist_url,
            total_found: entries.len(),
            unique_count: kept.len(),
            duplicates_skipped: duplicates.len(),
            unavailable_count,
            tracks: kept,
            duplicates_sample: duplicates.into_iter().take(40).collect(),
        }
    }
}
