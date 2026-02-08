use std::path::Path;
use tauri::Manager;

mod commands;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(commands::ml::MlProcessState::default())
        .manage(commands::cloud::GdriveAuthManaged::default())
        .manage(commands::cloud::GdriveTileMap::default())
        .setup(|app| {
            // Restore persisted Google Drive auth
            if let Some(auth) = commands::cloud::load_persisted_auth(&app.handle()) {
                let managed = app.state::<commands::cloud::GdriveAuthManaged>();
                *managed.state.lock().unwrap() = auth;
            }
            Ok(())
        })
        .register_uri_scheme_protocol("slide", |ctx, request| {
            let uri = request.uri().to_string();
            let path = uri
                .strip_prefix("slide://localhost")
                .unwrap_or("")
                .to_string();
            let path = decode_percent(&path);

            // Google Drive tiles: /gdrive/{cacheKey}/{level}/{x_y.format}
            if path.starts_with("/gdrive/") {
                let gdrive_path = &path["/gdrive/".len()..];
                // Split into cache_key and tile_path
                if let Some(slash_pos) = gdrive_path.find('/') {
                    let cache_key = &gdrive_path[..slash_pos];
                    let tile_path = &gdrive_path[slash_pos + 1..];

                    // Use a blocking runtime to fetch the tile
                    let app_handle = ctx.app_handle().clone();
                    let cache_key = cache_key.to_string();
                    let tile_path = tile_path.to_string();
                    let tile_path_for_mime = tile_path.clone();

                    let result = std::thread::spawn(move || {
                        let rt = tokio::runtime::Runtime::new().unwrap();
                        rt.block_on(commands::cloud::fetch_gdrive_tile(
                            &app_handle,
                            &cache_key,
                            &tile_path,
                        ))
                    })
                    .join()
                    .unwrap_or_else(|_| Err("Thread panic".to_string()));

                    match result {
                        Ok(bytes) => {
                            let content_type = match Path::new(&tile_path_for_mime)
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("")
                            {
                                "jpg" | "jpeg" => "image/jpeg",
                                "png" => "image/png",
                                _ => "application/octet-stream",
                            };
                            return tauri::http::Response::builder()
                                .status(200)
                                .header("Content-Type", content_type)
                                .header("Access-Control-Allow-Origin", "*")
                                .body(bytes)
                                .unwrap();
                        }
                        Err(_) => {
                            return tauri::http::Response::builder()
                                .status(404)
                                .header("Access-Control-Allow-Origin", "*")
                                .body(Vec::new())
                                .unwrap();
                        }
                    }
                }

                return tauri::http::Response::builder()
                    .status(400)
                    .header("Access-Control-Allow-Origin", "*")
                    .body(Vec::new())
                    .unwrap();
            }

            // Local file serving (existing behavior)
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
            commands::cloud::gdrive_auth_start,
            commands::cloud::gdrive_auth_status,
            commands::cloud::gdrive_auth_logout,
            commands::cloud::gdrive_list_folder,
            commands::cloud::gdrive_scan_dzi,
            commands::cloud::gdrive_clear_cache,
            commands::cloud::get_remote_dzi_info,
            commands::cloud::open_url,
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
