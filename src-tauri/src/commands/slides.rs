use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SlideInfo {
    pub id: String,
    pub name: String,
    pub path: String,
    pub file_type: String,
    pub width: u32,
    pub height: u32,
    pub tile_size: u32,
    pub tile_overlap: u32,
    pub format: String,
    pub levels: u32,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gdrive_cache_key: Option<String>,
}

#[tauri::command]
pub fn get_slide_info(path: String) -> Result<SlideInfo, String> {
    let p = Path::new(&path);
    let name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "dzi" => parse_dzi(&path, &name),
        "jpg" | "jpeg" | "png" | "tif" | "tiff" => Ok(SlideInfo {
            id: simple_id(),
            name,
            path,
            file_type: "image".to_string(),
            width: 0,
            height: 0,
            tile_size: 256,
            tile_overlap: 0,
            format: ext,
            levels: 1,
            source: "local".to_string(),
            remote_url: None,
            gdrive_cache_key: None,
        }),
        _ => Err(format!("Unsupported file type: {}", ext)),
    }
}

fn parse_dzi(path: &str, name: &str) -> Result<SlideInfo, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read DZI file: {}", e))?;

    let tile_size: u32 = extract_attr(&content, "TileSize")?;
    let overlap: u32 = extract_attr(&content, "Overlap")?;
    let format = extract_str_attr(&content, "Format")?;
    let width: u32 = extract_attr(&content, "Width")?;
    let height: u32 = extract_attr(&content, "Height")?;

    let max_dim = width.max(height) as f64;
    let levels = (max_dim.log2().ceil() as u32) + 1;

    Ok(SlideInfo {
        id: simple_id(),
        name: name.to_string(),
        path: path.to_string(),
        file_type: "dzi".to_string(),
        width,
        height,
        tile_size,
        tile_overlap: overlap,
        format,
        levels,
        source: "local".to_string(),
        remote_url: None,
        gdrive_cache_key: None,
    })
}

fn extract_attr<T: std::str::FromStr>(xml: &str, name: &str) -> Result<T, String>
where
    T::Err: std::fmt::Display,
{
    let val = extract_str_attr(xml, name)?;
    val.parse::<T>()
        .map_err(|e| format!("Failed to parse {}: {}", name, e))
}

fn extract_str_attr(xml: &str, name: &str) -> Result<String, String> {
    let pattern = format!("{}=\"", name);
    let start = xml
        .find(&pattern)
        .ok_or_else(|| format!("Missing attribute: {}", name))?
        + pattern.len();
    let end = start
        + xml[start..]
            .find('"')
            .ok_or_else(|| format!("Malformed attribute: {}", name))?;
    Ok(xml[start..end].to_string())
}

fn simple_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{:x}", t)
}
