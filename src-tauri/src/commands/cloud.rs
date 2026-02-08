use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

use super::slides::SlideInfo;

// --- Types ---

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GdriveAuthState {
    pub authenticated: bool,
    pub user_email: Option<String>,
    pub access_token: Option<String>,
    #[serde(skip_serializing)]
    pub refresh_token: Option<String>,
}

impl Default for GdriveAuthState {
    fn default() -> Self {
        Self {
            authenticated: false,
            user_email: None,
            access_token: None,
            refresh_token: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GdriveFile {
    pub id: String,
    pub name: String,
    pub mime_type: String,
    pub is_folder: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GdriveDziInfo {
    pub dzi_file_id: String,
    pub cache_key: String,
    pub slide_info: SlideInfo,
}

/// Maps cache_key -> { "level/x_y.format" -> driveFileId }
pub struct GdriveTileMap {
    pub maps: Mutex<HashMap<String, HashMap<String, String>>>,
}

impl Default for GdriveTileMap {
    fn default() -> Self {
        Self {
            maps: Mutex::new(HashMap::new()),
        }
    }
}

/// Managed state holding auth tokens
pub struct GdriveAuthManaged {
    pub state: Mutex<GdriveAuthState>,
}

impl Default for GdriveAuthManaged {
    fn default() -> Self {
        // Try loading persisted tokens
        Self {
            state: Mutex::new(GdriveAuthState::default()),
        }
    }
}

// Google OAuth constants — supply via GOOGLE_CLIENT_ID / GOOGLE_CLIENT_SECRET env vars at build time
const GOOGLE_CLIENT_ID: &str = match option_env!("GOOGLE_CLIENT_ID") {
    Some(v) => v,
    None => "",
};
const GOOGLE_CLIENT_SECRET: &str = match option_env!("GOOGLE_CLIENT_SECRET") {
    Some(v) => v,
    None => "",
};
const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_USERINFO_URL: &str = "https://www.googleapis.com/oauth2/v2/userinfo";
const DRIVE_FILES_URL: &str = "https://www.googleapis.com/drive/v3/files";
const SCOPES: &str = "https://www.googleapis.com/auth/drive.readonly email";

// --- Persistence helpers ---

fn auth_file_path(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("gdrive-auth.json")
}

fn cache_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("cloud-cache")
}

fn save_auth(app: &AppHandle, state: &GdriveAuthState) {
    if let Ok(json) = serde_json::to_string(state) {
        let path = auth_file_path(app);
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        let _ = std::fs::write(path, json);
    }
}

pub fn load_persisted_auth(app: &AppHandle) -> Option<GdriveAuthState> {
    let path = auth_file_path(app);
    let content = std::fs::read_to_string(path).ok()?;
    let state: GdriveAuthState = serde_json::from_str(&content).ok()?;
    if state.refresh_token.is_some() {
        Some(state)
    } else {
        None
    }
}

// --- Commands ---

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthStartResult {
    auth_url: String,
}

#[tauri::command]
pub async fn gdrive_auth_start(app: AppHandle) -> Result<AuthStartResult, String> {
    if GOOGLE_CLIENT_ID.is_empty() || GOOGLE_CLIENT_SECRET.is_empty() {
        return Err("Google Drive not configured. Set GOOGLE_CLIENT_ID and GOOGLE_CLIENT_SECRET environment variables at build time.".to_string());
    }

    // Start a local HTTP server to receive the OAuth callback
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Failed to bind listener: {}", e))?;

    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to get port: {}", e))?
        .port();

    let redirect_uri = format!("http://localhost:{}", port);

    let auth_url = format!(
        "{}?client_id={}&redirect_uri={}&response_type=code&scope={}&access_type=offline&prompt=consent",
        GOOGLE_AUTH_URL,
        GOOGLE_CLIENT_ID,
        urlencoding(&redirect_uri),
        urlencoding(SCOPES),
    );

    // Spawn a task to listen for the callback
    let app_clone = app.clone();
    let redirect_uri_clone = redirect_uri.clone();
    tokio::spawn(async move {
        if let Ok((stream, _)) = tokio::time::timeout(
            std::time::Duration::from_secs(120),
            listener.accept(),
        )
        .await
        .unwrap_or(Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "timeout",
        )))
        {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};

            let mut stream = stream;
            let mut buf = vec![0u8; 4096];
            let n = stream.read(&mut buf).await.unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..n]).to_string();

            // Extract code from GET /?code=...
            let code = extract_query_param(&request, "code");

            if let Some(code) = code {
                // Exchange code for tokens
                match exchange_code(&code, &redirect_uri_clone).await {
                    Ok((access_token, refresh_token)) => {
                        // Get user email
                        let email = get_user_email(&access_token).await.ok();

                        let auth_state = GdriveAuthState {
                            authenticated: true,
                            user_email: email,
                            access_token: Some(access_token),
                            refresh_token: Some(refresh_token),
                        };

                        // Store in managed state
                        let managed = app_clone.state::<GdriveAuthManaged>();
                        *managed.state.lock().unwrap() = auth_state.clone();
                        save_auth(&app_clone, &auth_state);

                        let html = "<html><body><h2>Sign-in successful!</h2><p>You can close this tab.</p><script>window.close()</script></body></html>";
                        let response = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
                            html.len(),
                            html
                        );
                        let _ = stream.write_all(response.as_bytes()).await;
                    }
                    Err(e) => {
                        let html = format!("<html><body><h2>Error</h2><p>{}</p></body></html>", e);
                        let response = format!(
                            "HTTP/1.1 500 Internal Server Error\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
                            html.len(),
                            html
                        );
                        let _ = stream.write_all(response.as_bytes()).await;
                    }
                }
            } else {
                let html = "<html><body><h2>Error</h2><p>No authorization code received</p></body></html>";
                let response = format!(
                    "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
                    html.len(),
                    html
                );
                let _ = stream.write_all(response.as_bytes()).await;
            }
        }
    });

    Ok(AuthStartResult { auth_url })
}

#[tauri::command]
pub fn gdrive_auth_status(app: AppHandle) -> GdriveAuthState {
    let managed = app.state::<GdriveAuthManaged>();
    let result = managed.state.lock().unwrap().clone();
    result
}

#[tauri::command]
pub fn gdrive_auth_logout(app: AppHandle) {
    let managed = app.state::<GdriveAuthManaged>();
    *managed.state.lock().unwrap() = GdriveAuthState::default();
    // Remove persisted auth
    let _ = std::fs::remove_file(auth_file_path(&app));
}

#[tauri::command]
pub async fn gdrive_list_folder(
    app: AppHandle,
    folder_id: Option<String>,
) -> Result<Vec<GdriveFile>, String> {
    let token = get_valid_token(&app).await?;

    let parent = folder_id.unwrap_or_else(|| "root".to_string());
    let query = format!("'{}' in parents and trashed = false", parent);

    let client = reqwest::Client::new();
    let resp = client
        .get(DRIVE_FILES_URL)
        .bearer_auth(&token)
        .query(&[
            ("q", query.as_str()),
            ("fields", "files(id,name,mimeType)"),
            ("pageSize", "200"),
            ("orderBy", "folder,name"),
        ])
        .send()
        .await
        .map_err(|e| format!("Drive API error: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Drive API returned {}", resp.status()));
    }

    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    let files = body["files"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|f| {
                    let mime = f["mimeType"].as_str().unwrap_or("").to_string();
                    GdriveFile {
                        id: f["id"].as_str().unwrap_or("").to_string(),
                        name: f["name"].as_str().unwrap_or("").to_string(),
                        is_folder: mime == "application/vnd.google-apps.folder",
                        mime_type: mime,
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(files)
}

#[tauri::command]
pub async fn gdrive_scan_dzi(
    app: AppHandle,
    folder_id: String,
) -> Result<GdriveDziInfo, String> {
    let token = get_valid_token(&app).await?;

    // Find the .dzi file in this folder
    let client = reqwest::Client::new();
    let query = format!(
        "'{}' in parents and trashed = false and name contains '.dzi'",
        folder_id
    );
    let resp = client
        .get(DRIVE_FILES_URL)
        .bearer_auth(&token)
        .query(&[("q", query.as_str()), ("fields", "files(id,name)")])
        .send()
        .await
        .map_err(|e| format!("Drive search error: {}", e))?;

    let body: serde_json::Value = resp.json().await.map_err(|e| format!("Parse error: {}", e))?;
    let dzi_files = body["files"].as_array().ok_or("No files array")?;
    let dzi_file = dzi_files.first().ok_or("No .dzi file found in this folder")?;
    let dzi_file_id = dzi_file["id"].as_str().ok_or("Missing file ID")?.to_string();
    let dzi_name = dzi_file["name"]
        .as_str()
        .unwrap_or("slide.dzi")
        .to_string();

    // Download and parse the DZI XML
    let dzi_url = format!(
        "https://www.googleapis.com/drive/v3/files/{}?alt=media",
        dzi_file_id
    );
    let dzi_resp = client
        .get(&dzi_url)
        .bearer_auth(&token)
        .send()
        .await
        .map_err(|e| format!("Failed to download DZI: {}", e))?;
    let dzi_xml = dzi_resp
        .text()
        .await
        .map_err(|e| format!("Failed to read DZI: {}", e))?;

    // Parse DZI attributes
    let tile_size: u32 = extract_xml_attr(&dzi_xml, "TileSize")?;
    let overlap: u32 = extract_xml_attr(&dzi_xml, "Overlap")?;
    let format = extract_xml_str_attr(&dzi_xml, "Format")?;
    let width: u32 = extract_xml_attr(&dzi_xml, "Width")?;
    let height: u32 = extract_xml_attr(&dzi_xml, "Height")?;
    let max_dim = width.max(height) as f64;
    let levels = (max_dim.log2().ceil() as u32) + 1;

    // Find the _files folder (same name as DZI but with _files suffix)
    let files_folder_name = dzi_name.replace(".dzi", "_files");
    let folder_query = format!(
        "'{}' in parents and trashed = false and name = '{}' and mimeType = 'application/vnd.google-apps.folder'",
        folder_id, files_folder_name
    );
    let folder_resp = client
        .get(DRIVE_FILES_URL)
        .bearer_auth(&token)
        .query(&[
            ("q", folder_query.as_str()),
            ("fields", "files(id,name)"),
        ])
        .send()
        .await
        .map_err(|e| format!("Folder search error: {}", e))?;
    let folder_body: serde_json::Value =
        folder_resp.json().await.map_err(|e| format!("Parse error: {}", e))?;
    let files_folder = folder_body["files"]
        .as_array()
        .and_then(|a| a.first())
        .ok_or(format!(
            "Could not find '{}' folder",
            files_folder_name
        ))?;
    let files_folder_id = files_folder["id"]
        .as_str()
        .ok_or("Missing folder ID")?
        .to_string();

    // Build tile map: scan level folders and their tile files
    let cache_key = format!("{}_{}", folder_id, simple_id());
    let mut tile_map: HashMap<String, String> = HashMap::new();

    // List level folders
    let levels_query = format!(
        "'{}' in parents and trashed = false and mimeType = 'application/vnd.google-apps.folder'",
        files_folder_id
    );
    let levels_resp = client
        .get(DRIVE_FILES_URL)
        .bearer_auth(&token)
        .query(&[
            ("q", levels_query.as_str()),
            ("fields", "files(id,name)"),
            ("pageSize", "100"),
        ])
        .send()
        .await
        .map_err(|e| format!("Level folder error: {}", e))?;
    let levels_body: serde_json::Value =
        levels_resp.json().await.map_err(|e| format!("Parse error: {}", e))?;

    if let Some(level_folders) = levels_body["files"].as_array() {
        for level_folder in level_folders {
            let level_name = level_folder["name"].as_str().unwrap_or("");
            let level_id = level_folder["id"].as_str().unwrap_or("");

            // List tiles in this level
            let mut page_token: Option<String> = None;
            loop {
                let tiles_query =
                    format!("'{}' in parents and trashed = false", level_id);
                let mut req = client
                    .get(DRIVE_FILES_URL)
                    .bearer_auth(&token)
                    .query(&[
                        ("q", tiles_query.as_str()),
                        ("fields", "nextPageToken,files(id,name)"),
                        ("pageSize", "1000"),
                    ]);
                if let Some(ref pt) = page_token {
                    req = req.query(&[("pageToken", pt.as_str())]);
                }

                let tiles_resp = req
                    .send()
                    .await
                    .map_err(|e| format!("Tile listing error: {}", e))?;
                let tiles_body: serde_json::Value =
                    tiles_resp.json().await.map_err(|e| format!("Parse error: {}", e))?;

                if let Some(tiles) = tiles_body["files"].as_array() {
                    for tile in tiles {
                        let tile_name = tile["name"].as_str().unwrap_or("");
                        let tile_id = tile["id"].as_str().unwrap_or("");
                        let key = format!("{}/{}", level_name, tile_name);
                        tile_map.insert(key, tile_id.to_string());
                    }
                }

                page_token = tiles_body["nextPageToken"]
                    .as_str()
                    .map(|s| s.to_string());
                if page_token.is_none() {
                    break;
                }
            }
        }
    }

    // Store tile map in managed state
    let tile_map_state = app.state::<GdriveTileMap>();
    tile_map_state
        .maps
        .lock()
        .unwrap()
        .insert(cache_key.clone(), tile_map);

    let slide_info = SlideInfo {
        id: simple_id(),
        name: dzi_name,
        path: String::new(),
        file_type: "dzi".to_string(),
        width,
        height,
        tile_size,
        tile_overlap: overlap,
        format,
        levels,
        source: "gdrive".to_string(),
        remote_url: None,
        gdrive_cache_key: Some(cache_key.clone()),
    };

    Ok(GdriveDziInfo {
        dzi_file_id,
        cache_key,
        slide_info,
    })
}

#[tauri::command]
pub fn gdrive_clear_cache(app: AppHandle) -> Result<(), String> {
    let dir = cache_dir(&app);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("Failed to clear cache: {}", e))?;
    }
    Ok(())
}

// --- Open URL in default browser ---

#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    std::process::Command::new("open")
        .arg(&url)
        .spawn()
        .map_err(|e| format!("Failed to open URL: {}", e))?;
    Ok(())
}

// --- Remote DZI info (non-Drive, just HTTP fetch) ---

#[tauri::command]
pub async fn get_remote_dzi_info(url: String) -> Result<SlideInfo, String> {
    let client = reqwest::Client::new();
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch DZI: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }

    let xml = resp
        .text()
        .await
        .map_err(|e| format!("Failed to read response: {}", e))?;

    let tile_size: u32 = extract_xml_attr(&xml, "TileSize")?;
    let overlap: u32 = extract_xml_attr(&xml, "Overlap")?;
    let format = extract_xml_str_attr(&xml, "Format")?;
    let width: u32 = extract_xml_attr(&xml, "Width")?;
    let height: u32 = extract_xml_attr(&xml, "Height")?;
    let max_dim = width.max(height) as f64;
    let levels = (max_dim.log2().ceil() as u32) + 1;

    let name = url
        .rsplit('/')
        .next()
        .unwrap_or("remote.dzi")
        .to_string();

    Ok(SlideInfo {
        id: simple_id(),
        name,
        path: String::new(),
        file_type: "dzi".to_string(),
        width,
        height,
        tile_size,
        tile_overlap: overlap,
        format,
        levels,
        source: "url".to_string(),
        remote_url: Some(url),
        gdrive_cache_key: None,
    })
}

// --- Tile fetching for the slide:// protocol ---

pub async fn fetch_gdrive_tile(
    app: &AppHandle,
    cache_key: &str,
    tile_path: &str, // e.g. "12/3_4.jpeg"
) -> Result<Vec<u8>, String> {
    // Check disk cache first
    let cache_file = cache_dir(app).join(cache_key).join(tile_path);
    if cache_file.exists() {
        return std::fs::read(&cache_file).map_err(|e| format!("Cache read error: {}", e));
    }

    // Look up file ID from tile map
    let tile_map_state = app.state::<GdriveTileMap>();
    let file_id = {
        let maps = tile_map_state.maps.lock().unwrap();
        let map = maps.get(cache_key).ok_or("No tile map for this cache key")?;
        map.get(tile_path)
            .ok_or(format!("Tile not found in map: {}", tile_path))?
            .clone()
    };

    // Get access token
    let token = get_valid_token(app).await?;

    // Fetch from Drive
    let download_url = format!(
        "https://www.googleapis.com/drive/v3/files/{}?alt=media",
        file_id
    );
    let client = reqwest::Client::new();
    let resp = client
        .get(&download_url)
        .bearer_auth(&token)
        .send()
        .await
        .map_err(|e| format!("Drive fetch error: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Drive API returned {}", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed to read bytes: {}", e))?
        .to_vec();

    // Write to disk cache
    if let Some(parent) = cache_file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&cache_file, &bytes);

    Ok(bytes)
}

// --- Helpers ---

async fn exchange_code(
    code: &str,
    redirect_uri: &str,
) -> Result<(String, String), String> {
    let client = reqwest::Client::new();
    let resp = client
        .post(GOOGLE_TOKEN_URL)
        .form(&[
            ("code", code),
            ("client_id", GOOGLE_CLIENT_ID),
            ("client_secret", GOOGLE_CLIENT_SECRET),
            ("redirect_uri", redirect_uri),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| format!("Token exchange error: {}", e))?;

    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Token parse error: {}", e))?;

    let access_token = body["access_token"]
        .as_str()
        .ok_or("No access_token in response")?
        .to_string();
    let refresh_token = body["refresh_token"]
        .as_str()
        .unwrap_or("")
        .to_string();

    Ok((access_token, refresh_token))
}

async fn refresh_access_token(refresh_token: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    let resp = client
        .post(GOOGLE_TOKEN_URL)
        .form(&[
            ("refresh_token", refresh_token),
            ("client_id", GOOGLE_CLIENT_ID),
            ("client_secret", GOOGLE_CLIENT_SECRET),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(|e| format!("Token refresh error: {}", e))?;

    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Token parse error: {}", e))?;

    body["access_token"]
        .as_str()
        .ok_or_else(|| "No access_token in refresh response".to_string())
        .map(|s| s.to_string())
}

async fn get_user_email(token: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    let resp = client
        .get(GOOGLE_USERINFO_URL)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| format!("Userinfo error: {}", e))?;

    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Userinfo parse error: {}", e))?;

    Ok(body["email"].as_str().unwrap_or("unknown").to_string())
}

async fn get_valid_token(app: &AppHandle) -> Result<String, String> {
    let managed = app.state::<GdriveAuthManaged>();
    let state = managed.state.lock().unwrap().clone();

    if !state.authenticated {
        return Err("Not authenticated with Google Drive".to_string());
    }

    // Try the current access token first
    if let Some(ref token) = state.access_token {
        // Quick validation: try a simple API call
        let client = reqwest::Client::new();
        let resp = client
            .get("https://www.googleapis.com/drive/v3/about")
            .bearer_auth(token)
            .query(&[("fields", "user")])
            .send()
            .await;

        if let Ok(r) = resp {
            if r.status().is_success() {
                return Ok(token.clone());
            }
        }
    }

    // Token expired — refresh
    if let Some(ref refresh) = state.refresh_token {
        let new_token = refresh_access_token(refresh).await?;
        let mut s = managed.state.lock().unwrap();
        s.access_token = Some(new_token.clone());
        save_auth(app, &s);
        return Ok(new_token);
    }

    Err("No valid token available. Please sign in again.".to_string())
}

fn extract_query_param(request: &str, name: &str) -> Option<String> {
    let first_line = request.lines().next()?;
    let path = first_line.split_whitespace().nth(1)?;
    let query = path.split('?').nth(1)?;
    for pair in query.split('&') {
        let mut kv = pair.splitn(2, '=');
        if kv.next()? == name {
            return kv.next().map(|v| urlencoding_decode(v));
        }
    }
    None
}

fn urlencoding(s: &str) -> String {
    let mut result = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                result.push(b as char)
            }
            _ => result.push_str(&format!("%{:02X}", b)),
        }
    }
    result
}

fn urlencoding_decode(s: &str) -> String {
    let mut result = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(byte) =
                u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""), 16)
            {
                result.push(byte);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            result.push(b' ');
            i += 1;
            continue;
        }
        result.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&result).to_string()
}

fn extract_xml_attr<T: std::str::FromStr>(xml: &str, name: &str) -> Result<T, String>
where
    T::Err: std::fmt::Display,
{
    let val = extract_xml_str_attr(xml, name)?;
    val.parse::<T>()
        .map_err(|e| format!("Failed to parse {}: {}", name, e))
}

fn extract_xml_str_attr(xml: &str, name: &str) -> Result<String, String> {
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
