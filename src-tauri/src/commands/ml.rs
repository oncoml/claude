use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

/// Managed state for tracking the running ML subprocess PID.
pub struct MlProcessState {
    pub child_pid: Mutex<Option<u32>>,
}

impl Default for MlProcessState {
    fn default() -> Self {
        Self {
            child_pid: Mutex::new(None),
        }
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PythonEnvStatus {
    pub venv_exists: bool,
    pub packages_installed: bool,
    pub python_path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InferenceRequest {
    pub model_path: String,
    pub mode: String, // "single" | "batch"
    pub slide_path: Option<String>,
    pub batch_folder: Option<String>,
    pub patch_size: Option<u32>,
    pub model_type: Option<String>,
    pub labels: Option<Vec<String>>,
    pub confidence_threshold: Option<f64>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MlProgressEvent {
    pub current: u64,
    pub total: u64,
    pub message: String,
    pub phase: String,
}

fn python_venv_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("ml-venv")
}

fn ml_package_dir() -> PathBuf {
    // The ml/ package lives in the project root, which is the parent of src-tauri/
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    Path::new(manifest_dir).parent().unwrap().join("ml")
}

fn venv_python(venv_dir: &Path) -> PathBuf {
    if cfg!(target_os = "windows") {
        venv_dir.join("Scripts").join("python.exe")
    } else {
        venv_dir.join("bin").join("python")
    }
}

#[tauri::command]
pub fn check_python_env(app: AppHandle) -> Result<PythonEnvStatus, String> {
    let venv = python_venv_dir(&app);
    let python = venv_python(&venv);
    let venv_exists = python.exists();

    let mut packages_installed = false;
    if venv_exists {
        // Check if onnxruntime is importable
        let output = Command::new(&python)
            .args(["-c", "import onnxruntime; print('ok')"])
            .output();
        if let Ok(out) = output {
            packages_installed = out.status.success();
        }
    }

    Ok(PythonEnvStatus {
        venv_exists,
        packages_installed,
        python_path: python.to_string_lossy().to_string(),
    })
}

#[tauri::command]
pub async fn setup_python_env(app: AppHandle) -> Result<PythonEnvStatus, String> {
    let venv = python_venv_dir(&app);
    let python = venv_python(&venv);

    // Create venv if it doesn't exist
    if !python.exists() {
        let status = Command::new("python3")
            .args(["-m", "venv", &venv.to_string_lossy()])
            .status()
            .map_err(|e| format!("Failed to create venv: {}", e))?;
        if !status.success() {
            return Err("Failed to create Python virtual environment".to_string());
        }
    }

    // Install requirements
    let req_file = ml_package_dir().join("requirements.txt");
    if !req_file.exists() {
        return Err(format!(
            "requirements.txt not found at {}",
            req_file.display()
        ));
    }

    let status = Command::new(&python)
        .args([
            "-m",
            "pip",
            "install",
            "-r",
            &req_file.to_string_lossy(),
            "--quiet",
        ])
        .status()
        .map_err(|e| format!("pip install failed: {}", e))?;

    if !status.success() {
        return Err("pip install returned non-zero exit code".to_string());
    }

    // Verify
    check_python_env(app)
}

#[tauri::command]
pub async fn load_model_metadata(
    app: AppHandle,
    model_path: String,
) -> Result<serde_json::Value, String> {
    let venv = python_venv_dir(&app);
    let python = venv_python(&venv);
    let ml_dir = ml_package_dir();
    let project_root = ml_dir.parent().unwrap();

    let output = Command::new(&python)
        .args([
            "-m",
            "ml.inference",
            "--model",
            &model_path,
            "--mode",
            "metadata",
        ])
        .current_dir(project_root)
        .output()
        .map_err(|e| format!("Failed to run metadata command: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Metadata extraction failed: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&stdout).map_err(|e| format!("Failed to parse metadata JSON: {}", e))
}

#[tauri::command]
pub async fn run_inference(
    app: AppHandle,
    request: InferenceRequest,
) -> Result<serde_json::Value, String> {
    let venv = python_venv_dir(&app);
    let python = venv_python(&venv);
    let ml_dir = ml_package_dir();
    let project_root = ml_dir.parent().unwrap();

    let mut cmd_args = vec![
        "-m".to_string(),
        "ml.inference".to_string(),
        "--model".to_string(),
        request.model_path.clone(),
        "--mode".to_string(),
        request.mode.clone(),
    ];

    if let Some(ref slide) = request.slide_path {
        cmd_args.push("--slide".to_string());
        cmd_args.push(slide.clone());
    }

    if let Some(ref folder) = request.batch_folder {
        cmd_args.push("--batch-folder".to_string());
        cmd_args.push(folder.clone());
    }

    if let Some(ps) = request.patch_size {
        cmd_args.push("--patch-size".to_string());
        cmd_args.push(ps.to_string());
    }

    if let Some(ref mt) = request.model_type {
        cmd_args.push("--model-type".to_string());
        cmd_args.push(mt.clone());
    }

    if let Some(ref labels) = request.labels {
        cmd_args.push("--labels".to_string());
        cmd_args.push(serde_json::to_string(labels).unwrap_or_default());
    }

    if let Some(ct) = request.confidence_threshold {
        cmd_args.push("--confidence-threshold".to_string());
        cmd_args.push(ct.to_string());
    }

    let arg_refs: Vec<&str> = cmd_args.iter().map(|s| s.as_str()).collect();

    let mut child = Command::new(&python)
        .args(&arg_refs)
        .current_dir(project_root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn inference process: {}", e))?;

    // Store PID for cancellation
    let pid = child.id();
    {
        let state = app.state::<MlProcessState>();
        let mut lock = state.child_pid.lock().unwrap();
        *lock = Some(pid);
    }

    // Take ownership of both pipes before spawning threads
    let stderr = child.stderr.take();
    let stdout = child.stdout.take();

    // Read stdout in a background thread
    let stdout_handle = std::thread::spawn(move || {
        let mut result = String::new();
        if let Some(stdout) = stdout {
            let reader = BufReader::new(stdout);
            for line in reader.lines().flatten() {
                result.push_str(&line);
                result.push('\n');
            }
        }
        result
    });

    // Read stderr in a background thread to forward progress events
    let app_clone = app.clone();
    let stderr_handle = std::thread::spawn(move || {
        let mut error_lines = Vec::new();
        if let Some(stderr) = stderr {
            let reader = BufReader::new(stderr);
            for line in reader.lines().flatten() {
                // Try to parse as progress JSON
                if let Ok(event) = serde_json::from_str::<serde_json::Value>(&line) {
                    if event.get("type").and_then(|t| t.as_str()) == Some("progress") {
                        let progress = MlProgressEvent {
                            current: event
                                .get("current")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0),
                            total: event
                                .get("total")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0),
                            message: event
                                .get("message")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            phase: event
                                .get("phase")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                        };
                        let _ = app_clone.emit("ml:progress", progress);
                        continue;
                    }
                }
                // Non-progress lines are errors/warnings
                error_lines.push(line);
            }
        }
        error_lines
    });

    // Wait for process to finish
    let status = child
        .wait()
        .map_err(|e| format!("Failed to wait for inference process: {}", e))?;

    // Clear PID
    {
        let state = app.state::<MlProcessState>();
        let mut lock = state.child_pid.lock().unwrap();
        *lock = None;
    }

    // Collect results from both threads
    let stdout_str = stdout_handle.join().unwrap_or_default();
    let error_lines = stderr_handle.join().unwrap_or_default();

    if !status.success() && stdout_str.trim().is_empty() {
        let err_msg = if error_lines.is_empty() {
            "Inference process failed".to_string()
        } else {
            error_lines.join("\n")
        };
        return Err(err_msg);
    }

    serde_json::from_str(&stdout_str)
        .map_err(|e| format!("Failed to parse inference result: {} | stdout: {}", e, stdout_str))
}

#[tauri::command]
pub fn cancel_inference(app: AppHandle) -> Result<(), String> {
    let state = app.state::<MlProcessState>();
    let mut lock = state.child_pid.lock().unwrap();
    if let Some(pid) = lock.take() {
        #[cfg(unix)]
        {
            unsafe {
                libc::kill(pid as i32, libc::SIGTERM);
            }
        }
        #[cfg(windows)]
        {
            let _ = Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/F"])
                .status();
        }
        Ok(())
    } else {
        Err("No inference process running".to_string())
    }
}

#[tauri::command]
pub fn export_json(path: String, data: String) -> Result<(), String> {
    std::fs::write(&path, &data).map_err(|e| format!("Failed to write file: {}", e))
}
