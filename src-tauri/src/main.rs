#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cpal::traits::{DeviceTrait, HostTrait};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Preset {
    id: String,
    name: String,
    mode: String,
    video_device_id: String,
    audio_input_id: String,
    audio_output_id: String,
    stream_url: String,
    resolution: String,
    fps: u32,
    volume: f32,
    start_fullscreen: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct AppConfig {
    theme: String,
    github_repo: String,
    default_preset_id: Option<String>,
    presets: Vec<Preset>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            github_repo: "".to_string(),
            default_preset_id: None,
            presets: vec![],
        }
    }
}

fn config_path() -> Result<PathBuf, String> {
    let dirs = ProjectDirs::from("com", "prismcast", "PrismCast")
        .ok_or_else(|| "ไม่พบโฟลเดอร์เก็บการตั้งค่าของระบบ".to_string())?;
    let dir = dirs.config_dir();
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    Ok(dir.join("config.json"))
}

#[tauri::command]
fn load_config() -> Result<AppConfig, String> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(AppConfig::default());
    }
    let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&data).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_config(config: AppConfig) -> Result<(), String> {
    let path = config_path()?;
    let json = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_system_audio_outputs() -> Vec<String> {
    let host = cpal::default_host();
    match host.output_devices() {
        Ok(devices) => devices.filter_map(|d| d.name().ok()).collect(),
        Err(_) => vec![],
    }
}

#[tauri::command]
fn toggle_fullscreen(window: tauri::Window) -> Result<bool, String> {
    let is_fs = window.is_fullscreen().map_err(|e| e.to_string())?;
    let next = !is_fs;
    window.set_fullscreen(next).map_err(|e| e.to_string())?;
    Ok(next)
}

#[tauri::command]
fn set_fullscreen(window: tauri::Window, enable: bool) -> Result<(), String> {
    window.set_fullscreen(enable).map_err(|e| e.to_string())
}

#[tauri::command]
fn download_and_install_update(download_url: String) -> Result<String, String> {
    if !download_url.starts_with("https://") {
        return Err("ลิงก์อัปเดตไม่ถูกต้อง".to_string());
    }
    let script = format!(
        "$out = Join-Path $env:TEMP 'PrismCast-Setup.exe'; Invoke-WebRequest -Uri '{}' -OutFile $out; Start-Process $out",
        download_url.replace("'", "''")
    );
    Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .spawn()
        .map_err(|e| format!("ไม่สามารถเริ่มตัวอัปเดตได้: {}", e))?;
    Ok("กำลังดาวน์โหลดและเปิดหน้าต่างอัปเดต...".to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            load_config,
            save_config,
            list_system_audio_outputs,
            toggle_fullscreen,
            set_fullscreen,
            download_and_install_update
        ])
        .run(tauri::generate_context!())
        .expect("error while running PrismCast");
}