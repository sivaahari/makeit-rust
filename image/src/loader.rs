use image::DynamicImage;
use std::fs;
use std::path::{Path, PathBuf};

pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "gif", "bmp", "ico", "tif", "tiff", "tga", "qoi", "pnm", "ppm",
    "pgm", "pbm",
];

pub struct LoadedImage {
    pub path: PathBuf,
    pub dynamic: DynamicImage,
    pub width: u32,
    pub height: u32,
    pub file_size: u64,
    pub format_label: String,
    pub modified: bool,
}

impl LoadedImage {
    pub fn load(path: &Path) -> Result<Self, String> {
        let meta = fs::metadata(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
        let file_size = meta.len();
        let reader = image::ImageReader::open(path)
            .map_err(|e| format!("Open failed: {e}"))?
            .with_guessed_format()
            .map_err(|e| format!("Format detection failed: {e}"))?;

        let format_label = reader
            .format()
            .map(|f| format!("{f:?}").to_uppercase())
            .unwrap_or_else(|| {
                path.extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("IMG")
                    .to_ascii_uppercase()
            });

        let dynamic = reader
            .decode()
            .map_err(|e| format!("Decode failed: {e}"))?;
        let width = dynamic.width();
        let height = dynamic.height();

        Ok(Self {
            path: path.to_path_buf(),
            dynamic,
            width,
            height,
            file_size,
            format_label,
            modified: false,
        })
    }

    pub fn rotate_cw(&mut self) {
        self.dynamic = self.dynamic.rotate90();
        self.width = self.dynamic.width();
        self.height = self.dynamic.height();
        self.modified = true;
    }

    pub fn rotate_ccw(&mut self) {
        self.dynamic = self.dynamic.rotate270();
        self.width = self.dynamic.width();
        self.height = self.dynamic.height();
        self.modified = true;
    }

    pub fn flip_horizontal(&mut self) {
        self.dynamic = self.dynamic.fliph();
        self.modified = true;
    }

    pub fn flip_vertical(&mut self) {
        self.dynamic = self.dynamic.flipv();
        self.modified = true;
    }

    pub fn save_to(&mut self, path: &Path) -> Result<(), String> {
        self.dynamic
            .save(path)
            .map_err(|e| format!("Save failed: {e}"))?;
        self.path = path.to_path_buf();
        self.file_size = fs::metadata(path).map(|m| m.len()).unwrap_or(self.file_size);
        self.modified = false;
        Ok(())
    }

    pub fn rgba8(&self) -> (Vec<u8>, u32, u32) {
        let rgba = self.dynamic.to_rgba8();
        let (w, h) = rgba.dimensions();
        (rgba.into_raw(), w, h)
    }
}

pub fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| {
            let low = s.to_ascii_lowercase();
            SUPPORTED_EXTENSIONS.contains(&low.as_str())
        })
        .unwrap_or(false)
}

pub fn scan_folder_siblings(file_path: &Path) -> (Vec<PathBuf>, usize) {
    let Some(dir) = file_path.parent() else {
        return (vec![file_path.to_path_buf()], 0);
    };
    let mut list: Vec<PathBuf> = fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_supported_image(p))
        .collect();

    list.sort_by(|a, b| {
        a.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_lowercase()
            .cmp(
                &b.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_lowercase(),
            )
    });

    let idx = list
        .iter()
        .position(|p| p == file_path)
        .unwrap_or(0);
    if list.is_empty() {
        (vec![file_path.to_path_buf()], 0)
    } else {
        (list, idx)
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_extensions_check() {
        assert!(is_supported_image(Path::new("photo.PNG")));
        assert!(is_supported_image(Path::new("pic.webp")));
        assert!(!is_supported_image(Path::new("notes.txt")));
    }

    #[test]
    fn byte_formatting() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(2 * 1024 * 1024), "2.00 MB");
    }
}
