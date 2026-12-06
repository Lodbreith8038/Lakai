use std::fs;
use std::io::Cursor;
use std::path::Path;

use image::imageops::FilterType;
use image::ImageFormat;
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::probe::Probe;
use lofty::tag::{Accessor, ItemKey, Tag, TagType};
use serde_json::Value;

use crate::errors::LakaiError;
use crate::models::{DownloadOptions, TrackItem};
use crate::services::DedupService;

#[derive(Debug, Clone)]
pub struct EnrichedMetadata {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub genre: String,
    pub year: Option<u32>,
    pub track_number: Option<u32>,
    pub cover_url: String,
    pub plain_lyrics: String,
    pub synced_lyrics: String,
}

#[derive(Clone)]
pub struct MetadataService {
    http: reqwest::Client,
}

impl Default for MetadataService {
    fn default() -> Self {
        Self::new()
    }
}

impl MetadataService {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .user_agent("lakai/0.1.0 (https://github.com/lakai)")
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self { http }
    }

    pub async fn enrich_track(
        &self,
        track: &TrackItem,
        yt_info: &Value,
        options: &DownloadOptions,
    ) -> EnrichedMetadata {
        let yt_album = yt_info
            .get("album")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let yt_year = yt_info
            .get("release_year")
            .and_then(|v| v.as_u64())
            .map(|y| y as u32)
            .or_else(|| {
                yt_info
                    .get("upload_date")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.get(0..4))
                    .and_then(|y| y.parse::<u32>().ok())
            });
        let yt_thumb = yt_info
            .get("thumbnail")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let mut meta = EnrichedMetadata {
            title: track.title.clone(),
            artist: track.artist.clone(),
            album: yt_album,
            album_artist: track.artist.clone(),
            genre: String::new(),
            year: yt_year,
            track_number: None,
            cover_url: yt_thumb.clone(),
            plain_lyrics: String::new(),
            synced_lyrics: String::new(),
        };

        if options.include_metadata || options.include_cover {
            if let Some(hit) = self
                .lookup_itunes(&meta.artist, &meta.title, track.duration_sec)
                .await
            {
                if options.include_metadata {
                    if let Some(t) = hit.get("trackName").and_then(|v| v.as_str()) {
                        meta.title = t.trim().to_string();
                    }
                    if let Some(a) = hit.get("artistName").and_then(|v| v.as_str()) {
                        meta.artist = a.trim().to_string();
                        meta.album_artist = a.trim().to_string();
                    }
                    if let Some(alb) = hit.get("collectionName").and_then(|v| v.as_str()) {
                        meta.album = alb.trim().to_string();
                    }
                    if let Some(g) = hit.get("primaryGenreName").and_then(|v| v.as_str()) {
                        meta.genre = g.trim().to_string();
                    }
                    if let Some(y) = hit
                        .get("releaseDate")
                        .and_then(|v| v.as_str())
                        .and_then(|s| s.get(0..4))
                        .and_then(|s| s.parse::<u32>().ok())
                    {
                        meta.year = Some(y);
                    }
                    if let Some(tn) = hit.get("trackNumber").and_then(|v| v.as_u64()) {
                        meta.track_number = Some(tn as u32);
                    }
                }
                if options.include_cover {
                    if let Some(art) = hit.get("artworkUrl100").and_then(|v| v.as_str()) {
                        meta.cover_url = art.replace("100x100bb", "1000x1000bb");
                    }
                }
            }
        }

        if options.include_lyrics {
            let (plain, synced) = self
                .lookup_lrclib(&meta.artist, &meta.title, &meta.album, track.duration_sec)
                .await;
            meta.plain_lyrics = plain;
            meta.synced_lyrics = synced;
        }

        meta
    }

    async fn lookup_itunes(
        &self,
        artist: &str,
        title: &str,
        duration_sec: Option<u64>,
    ) -> Option<Value> {
        let query = if artist.is_empty() || artist.eq_ignore_ascii_case("desconocido") {
            title.to_string()
        } else {
            format!("{artist} {title}")
        };
        if query.trim().is_empty() {
            return None;
        }

        let resp = self
            .http
            .get("https://itunes.apple.com/search")
            .query(&[
                ("term", query.as_str()),
                ("media", "music"),
                ("entity", "song"),
                ("limit", "6"),
            ])
            .send()
            .await
            .ok()?;

        let json: Value = resp.json().await.ok()?;
        let results = json.get("results")?.as_array()?;
        let n_title = DedupService::normalize_text(title);
        let n_artist = DedupService::normalize_text(artist);

        for item in results {
            let cand_title = DedupService::normalize_text(
                item.get("trackName").and_then(|v| v.as_str()).unwrap_or(""),
            );
            let cand_artist = DedupService::normalize_text(
                item.get("artistName").and_then(|v| v.as_str()).unwrap_or(""),
            );
            if cand_title.is_empty() {
                continue;
            }
            let title_match = cand_title.contains(&n_title) || n_title.contains(&cand_title);
            let artist_match =
                n_artist.is_empty() || cand_artist.contains(&n_artist) || n_artist.contains(&cand_artist);

            if title_match && artist_match {
                if let (Some(target_d), Some(ms)) = (
                    duration_sec,
                    item.get("trackTimeMillis").and_then(|v| v.as_u64()),
                ) {
                    let cand_d = ms / 1000;
                    if target_d.abs_diff(cand_d) > 45 {
                        continue;
                    }
                }
                return Some(item.clone());
            }
        }
        None
    }

    async fn lookup_lrclib(
        &self,
        artist: &str,
        title: &str,
        album: &str,
        duration_sec: Option<u64>,
    ) -> (String, String) {
        if !artist.is_empty() && !title.is_empty() {
            let mut params = vec![
                ("artist_name", artist.to_string()),
                ("track_name", title.to_string()),
            ];
            if !album.is_empty() {
                params.push(("album_name", album.to_string()));
            }
            if let Some(d) = duration_sec {
                params.push(("duration", d.to_string()));
            }
            if let Ok(resp) = self
                .http
                .get("https://lrclib.net/api/get")
                .query(&params)
                .send()
                .await
            {
                if resp.status().is_success() {
                    if let Ok(item) = resp.json::<Value>().await {
                        let synced = item
                            .get("syncedLyrics")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .trim()
                            .to_string();
                        let plain = item
                            .get("plainLyrics")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .trim()
                            .to_string();
                        if !synced.is_empty() || !plain.is_empty() {
                            return (plain, synced);
                        }
                    }
                }
            }
        }

        let query = format!("{artist} {title}").trim().to_string();
        if let Ok(resp) = self
            .http
            .get("https://lrclib.net/api/search")
            .query(&[("q", query)])
            .send()
            .await
        {
            if let Ok(Value::Array(items)) = resp.json::<Value>().await {
                if let Some(best) = items.into_iter().find(|r| {
                    r.get("syncedLyrics")
                        .and_then(|v| v.as_str())
                        .map(|s| !s.trim().is_empty())
                        .unwrap_or(false)
                        || r.get("plainLyrics")
                            .and_then(|v| v.as_str())
                            .map(|s| !s.trim().is_empty())
                            .unwrap_or(false)
                }) {
                    let synced = best
                        .get("syncedLyrics")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    let plain = best
                        .get("plainLyrics")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    return (plain, synced);
                }
            }
        }

        (String::new(), String::new())
    }

    pub async fn fetch_square_cover_jpeg(
        &self,
        primary_url: &str,
        fallback_url: &str,
    ) -> Option<Vec<u8>> {
        for url in [primary_url, fallback_url] {
            if url.trim().is_empty() {
                continue;
            }
            let Ok(resp) = self.http.get(url).send().await else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            let Ok(raw) = resp.bytes().await else {
                continue;
            };
            let Ok(img) = image::load_from_memory(&raw) else {
                continue;
            };

            let (w, h) = (img.width(), img.height());
            let squared = if w != h {
                let side = w.min(h);
                let x = (w - side) / 2;
                let y = (h - side) / 2;
                img.crop_imm(x, y, side, side)
            } else {
                img
            };

            let resized = if squared.width() > 1000 {
                squared.resize(1000, 1000, FilterType::Lanczos3)
            } else {
                squared
            };

            let mut out = Cursor::new(Vec::new());
            if resized.write_to(&mut out, ImageFormat::Jpeg).is_ok() {
                return Some(out.into_inner());
            }
        }
        None
    }

    /// Incrusta metadatos, portada cuadrada JPEG y letras en el archivo MP3 usando `lofty`.
    pub fn embed_into_mp3(
        &self,
        mp3_path: &Path,
        meta: &EnrichedMetadata,
        cover_jpeg: Option<&[u8]>,
        options: &DownloadOptions,
    ) -> Result<(), LakaiError> {
        let mut tagged_file = Probe::open(mp3_path)
            .map_err(|e| LakaiError::CorruptedFile(format!("MP3 ilegible: {e}")))?
            .read()
            .map_err(|e| LakaiError::CorruptedFile(format!("Error leyendo cabecera MP3: {e}")))?;

        let tag = match tagged_file.primary_tag_mut() {
            Some(t) => t,
            None => {
                tagged_file.insert_tag(Tag::new(TagType::Id3v2));
                tagged_file.primary_tag_mut().ok_or_else(|| {
                    LakaiError::Unhandled("No se pudo inicializar etiqueta ID3v2".to_string())
                })?
            }
        };

        tag.set_title(meta.title.clone());
        tag.set_artist(meta.artist.clone());

        if options.include_metadata {
            if !meta.album.is_empty() {
                tag.set_album(meta.album.clone());
            }
            if !meta.album_artist.is_empty() {
                tag.insert_text(ItemKey::AlbumArtist, meta.album_artist.clone());
            }
            if !meta.genre.is_empty() {
                tag.set_genre(meta.genre.clone());
            }
            if let Some(y) = meta.year {
                tag.set_year(y);
            }
            if let Some(tn) = meta.track_number {
                tag.set_track(tn);
            }
        }

        if options.include_cover {
            if let Some(bytes) = cover_jpeg {
                tag.remove_picture_type(PictureType::CoverFront);
                let pic = Picture::new_unchecked(
                    PictureType::CoverFront,
                    Some(MimeType::Jpeg),
                    Some("Cover".to_string()),
                    bytes.to_vec(),
                );
                tag.push_picture(pic);
            }
        }

        if options.include_lyrics {
            let lyrics_text = if !meta.plain_lyrics.is_empty() {
                &meta.plain_lyrics
            } else {
                &meta.synced_lyrics
            };
            if !lyrics_text.is_empty() {
                tag.insert_text(ItemKey::Lyrics, lyrics_text.clone());
            }
            if !meta.synced_lyrics.is_empty() {
                let lrc_path = mp3_path.with_extension("lrc");
                let _ = fs::write(lrc_path, &meta.synced_lyrics);
            }
        }

        tagged_file
            .save_to_path(mp3_path, WriteOptions::default())
            .map_err(|e| LakaiError::Unhandled(format!("Error guardando etiquetas MP3: {e}")))?;

        Ok(())
    }
}
