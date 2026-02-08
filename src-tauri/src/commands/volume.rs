use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VolumeInfo {
    pub folder_path: String,
    pub slice_count: usize,
    pub width: u32,
    pub height: u32,
    pub file_names: Vec<String>,
}

#[tauri::command]
pub fn scan_volume_folder(folder_path: String) -> Result<VolumeInfo, String> {
    let dir = Path::new(&folder_path);
    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", folder_path));
    }

    let mut files: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| format!("Failed to read directory: {}", e))?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let ext = path.extension()?.to_str()?.to_lowercase();
            match ext.as_str() {
                "png" | "jpg" | "jpeg" | "tif" | "tiff" | "bmp" => {
                    Some(entry.file_name().to_string_lossy().to_string())
                }
                _ => None,
            }
        })
        .collect();

    if files.is_empty() {
        return Err("No image files found in folder".to_string());
    }

    // Natural sort so slice_001, slice_002, ... slice_010 are in correct order
    files.sort_by(|a, b| natord::compare(a, b));

    // Read dimensions from the first slice to validate
    let first_path = dir.join(&files[0]);
    let first_img = image::open(&first_path)
        .map_err(|e| format!("Failed to read first slice '{}': {}", files[0], e))?;
    let width = first_img.width();
    let height = first_img.height();

    Ok(VolumeInfo {
        folder_path,
        slice_count: files.len(),
        width,
        height,
        file_names: files,
    })
}

#[tauri::command]
pub fn read_volume_slices(
    folder_path: String,
    file_names: Vec<String>,
) -> Result<Vec<u8>, String> {
    let dir = Path::new(&folder_path);
    let mut rgba_data: Vec<u8> = Vec::new();

    for name in &file_names {
        let path = dir.join(name);
        let img = image::open(&path)
            .map_err(|e| format!("Failed to decode '{}': {}", name, e))?;
        let rgba = img.to_rgba8();
        rgba_data.extend_from_slice(rgba.as_raw());
    }

    Ok(rgba_data)
}
