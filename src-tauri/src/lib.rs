use std::path::Path;

mod commands;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(commands::ml::MlProcessState::default())
        .register_uri_scheme_protocol("slide", |_app, request| {
            let uri = request.uri().to_string();
            let path = uri
                .strip_prefix("slide://localhost")
                .unwrap_or("")
                .to_string();
            let path = decode_percent(&path);

            let bytes = std::fs::read(&path).unwrap_or_default();
            let status = if bytes.is_empty() { 404 } else { 200 };

            let content_type = match Path::new(&path)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
            {
                "dzi" | "xml" => "application/xml",
                "jpg" | "jpeg" => "image/jpeg",
                "png" => "image/png",
                "tif" | "tiff" => "image/tiff",
                _ => "application/octet-stream",
            };

            tauri::http::Response::builder()
                .status(status)
                .header("Content-Type", content_type)
                .header("Access-Control-Allow-Origin", "*")
                .body(bytes)
                .unwrap()
        })
        .invoke_handler(tauri::generate_handler![
            commands::slides::get_slide_info,
            commands::annotations::save_annotations,
            commands::annotations::load_annotations,
            commands::volume::scan_volume_folder,
            commands::volume::read_volume_slices,
            commands::ml::check_python_env,
            commands::ml::setup_python_env,
            commands::ml::load_model_metadata,
            commands::ml::run_inference,
            commands::ml::cancel_inference,
            commands::ml::export_json,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn decode_percent(input: &str) -> String {
    let mut result = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""),
                16,
            ) {
                result.push(byte);
                i += 3;
                continue;
            }
        }
        result.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&result).to_string()
}
