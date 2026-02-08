#[tauri::command]
pub fn save_annotations(slide_path: String, data: String) -> Result<(), String> {
    let anno_path = annotations_path(&slide_path);
    std::fs::write(&anno_path, data)
        .map_err(|e| format!("Failed to save annotations: {}", e))
}

#[tauri::command]
pub fn load_annotations(slide_path: String) -> Result<Option<String>, String> {
    let anno_path = annotations_path(&slide_path);
    match std::fs::read_to_string(&anno_path) {
        Ok(content) => Ok(Some(content)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Failed to load annotations: {}", e)),
    }
}

fn annotations_path(slide_path: &str) -> String {
    let base = slide_path
        .rsplit_once('.')
        .map(|(base, _)| base)
        .unwrap_or(slide_path);
    format!("{}.annotations.json", base)
}
