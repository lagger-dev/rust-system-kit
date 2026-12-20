use std::path::Path;

use walkdir::WalkDir;

use crate::report::{DiskEntry, DiskReport};

pub fn collect(path: &Path, top: usize, min_size_mb: u64) -> DiskReport {
    let minimum = min_size_mb.saturating_mul(1024 * 1024);
    let mut files = Vec::new();

    for entry in WalkDir::new(path).follow_links(false) {
        let Ok(entry) = entry else { continue };
        if !entry.file_type().is_file() {
            continue;
        }

        if let Ok(metadata) = entry.metadata() {
            let size = metadata.len();
            if size >= minimum {
                files.push((size, entry.path().to_path_buf()));
            }
        }
    }

    let matched_size = files.iter().map(|(size, _)| size).sum();
    let matched_files = files.len();
    files.sort_by(|a, b| b.0.cmp(&a.0));

    let largest_files = files
        .into_iter()
        .take(top)
        .map(|(size, path)| DiskEntry {
            size,
            path: path.display().to_string(),
        })
        .collect();

    DiskReport {
        scanned_path: path.display().to_string(),
        matched_files,
        matched_size,
        largest_files,
    }
}
