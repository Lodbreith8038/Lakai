use std::path::{Path, PathBuf};

use sysinfo::Disks;

use crate::errors::LakaiError;
use crate::models::{DiskSpaceReport, DownloadOptions};

/// Margen mínimo reservado en el disco (100 MB) para evitar llenarlo por completo.
pub const SAFETY_MARGIN_BYTES: u64 = 100 * 1024 * 1024;

#[derive(Clone, Default)]
pub struct StorageService;

impl StorageService {
    pub fn new() -> Self {
        Self
    }

    pub fn estimate_bytes_per_track(options: &DownloadOptions) -> u64 {
        let mut per_track = options.bitrate.avg_bytes_per_track();
        if options.include_cover {
            per_track += 220_000;
        }
        if options.include_lyrics {
            per_track += 4_000;
        }
        per_track
    }

    pub fn resolve_free_space(path: &Path) -> Result<(String, u64), LakaiError> {
        let probe = Self::existing_ancestor(path);
        let canonical = probe.canonicalize().unwrap_or(probe);

        let disks = Disks::new_with_refreshed_list();
        let mut best_match: Option<(usize, String, u64)> = None;

        for disk in disks.list() {
            let mount = disk.mount_point();
            if canonical.starts_with(mount) {
                let depth = mount.as_os_str().len();
                let replace = match &best_match {
                    None => true,
                    Some((best_len, _, _)) => depth > *best_len,
                };
                if replace {
                    let label = mount.display().to_string();
                    best_match = Some((depth, label, disk.available_space()));
                }
            }
        }

        best_match
            .map(|(_, label, free)| (label, free))
            .ok_or_else(|| {
                LakaiError::DiskSpace(format!(
                    "No se pudo consultar el espacio libre para la ruta {}",
                    path.display()
                ))
            })
    }

    fn existing_ancestor(path: &Path) -> PathBuf {
        let mut cur = path.to_path_buf();
        while !cur.exists() {
            if let Some(parent) = cur.parent() {
                cur = parent.to_path_buf();
            } else {
                break;
            }
        }
        cur
    }

    pub fn inspect_disk_space(
        &self,
        total_tracks: usize,
        options: &DownloadOptions,
    ) -> Result<DiskSpaceReport, LakaiError> {
        let dest = Path::new(&options.destination_dir);
        let (drive_label, free_bytes) = Self::resolve_free_space(dest)?;
        let usable_bytes = free_bytes.saturating_sub(SAFETY_MARGIN_BYTES);
        let per_track = Self::estimate_bytes_per_track(options).max(1);
        let estimated_required_bytes = (total_tracks as u64).saturating_mul(per_track);
        let fits_completely = usable_bytes >= estimated_required_bytes;
        let estimated_fitting_tracks = ((usable_bytes / per_track) as usize).min(total_tracks);

        Ok(DiskSpaceReport {
            drive_label,
            free_bytes,
            reserved_margin_bytes: SAFETY_MARGIN_BYTES,
            usable_bytes,
            estimated_required_bytes,
            fits_completely,
            estimated_fitting_tracks,
            total_tracks,
        })
    }

    /// Verifica en tiempo real antes de descargar la siguiente pista que quede el margen de 100 MB.
    pub fn has_space_for_next_track(
        &self,
        destination_dir: &Path,
        estimated_track_bytes: u64,
    ) -> Result<(bool, u64), LakaiError> {
        let (_, free_bytes) = Self::resolve_free_space(destination_dir)?;
        let can_fit = free_bytes.saturating_sub(estimated_track_bytes) >= SAFETY_MARGIN_BYTES;
        Ok((can_fit, free_bytes))
    }
}
