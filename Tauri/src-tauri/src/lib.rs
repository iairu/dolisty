use global_hotkey::hotkey::{Code, Modifiers};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{Manager, WebviewWindow, Emitter};
use std::path::PathBuf;
use std::fs;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use uuid::Uuid;
use tauri_plugin_fs::FsExt;

static NOTIFICATION_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Deserialize)]
pub struct NotificationPayload {
    pub title: String,
    pub body: String,
    #[serde(default = "default_mode")]
    pub mode: String,
}

fn default_mode() -> String {
    "timeout".to_string()
}

#[derive(Debug, Serialize, Clone)]
pub struct NotificationData {
    pub id: String,
    pub title: String,
    pub body: String,
    pub timestamp: u64,
}

#[derive(Debug, Serialize)]
pub struct NotificationResult {
    pub success: bool,
    pub id: String,
}

#[tauri::command]
fn send_notification(app: tauri::AppHandle, payload: NotificationPayload) -> Result<NotificationResult, String> {
    let id = format!("notif_{}", NOTIFICATION_ID_COUNTER.fetch_add(1, Ordering::SeqCst));
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis() as u64;
    
    // Use mode from payload or default to timeout
    let notification_mode = if payload.mode.is_empty() { "timeout" } else { &payload.mode };
    
    // Encode notification data in URL
    let encoded_title = urlencoding::encode(&payload.title);
    let encoded_body = urlencoding::encode(&payload.body);
    let notification_url = format!(
        "notification.html?title={}&body={}&id={}&timestamp={}&mode={}",
        encoded_title, encoded_body, id, timestamp, notification_mode
    );
    
    // Get or create notification window with notification data in URL
    let notif_window = get_or_create_notification_window_with_url(&app, &notification_url)?;
    
    // Show the window
    let _ = notif_window.show();
    let _ = notif_window.set_focus();
    
    Ok(NotificationResult { success: true, id })
}

#[tauri::command]
fn log_notification_error(message: String) {
    eprintln!("[NotificationWindow Error] {}", message);
}

#[tauri::command]
fn hide_notification(app: tauri::AppHandle, id: String) -> Result<(), String> {
    println!("[Rust] hide_notification called for: {}", id);
    
    if let Some(window) = app.get_webview_window("notification") {
        window.emit("notification://hide", &id)
            .map_err(|e| format!("Failed to emit hide event: {}", e))?;
    }
    
    Ok(())
}

#[tauri::command]
fn snooze_notification(app: tauri::AppHandle, id: String, minutes: i32) -> Result<(), String> {
    println!("[Rust] snooze_notification called for: {} ({} minutes)", id, minutes);
    
    // Hide the notification
    if let Some(window) = app.get_webview_window("notification") {
        let _ = window.emit("notification://hide", &id);
    }
    
    // TODO: Implement snooze logic - reschedule notification
    // For now, just log it
    println!("[Rust] Snooze logic to be implemented - would reschedule task notification");
    
    Ok(())
}

fn get_or_create_notification_window_with_url(app: &tauri::AppHandle, url: &str) -> Result<WebviewWindow, String> {
    // Try to get existing window first
    if let Some(window) = app.get_webview_window("notification") {
        println!("[Rust] Using existing notification window, emitting event");
        // Just show and focus the existing window
        let _ = window.show();
        let _ = window.set_focus();
        // Emit notification event to the existing window
        let query = url.split('?').nth(1).unwrap_or("");
        let _ = window.emit("notification://navigate", &format!("notification.html?{}", query));
        return Ok(window);
    }
    
    // Create new notification window with URL
    println!("[Rust] Creating new notification window with URL: {}", url);
    
    let window = WebviewWindow::builder(app, "notification", tauri::WebviewUrl::App(url.into()))
        .title("Notification")
        .inner_size(380.0, 150.0)
        .position(100.0, 100.0)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .build()
        .map_err(|e| format!("Failed to create notification window: {}", e))?;
    
    // Position window at top-right of primary monitor
    if let Ok(monitor) = window.primary_monitor() {
        if let Some(monitor) = monitor {
            let scale_factor: f64 = monitor.scale_factor();
            let (x, y) = calculate_notification_position(&monitor, scale_factor);
            let _ = window.set_position(tauri::Position::Logical(tauri::LogicalPosition::new(x, y)));
        }
    }
    
    Ok(window)
}

fn get_or_create_notification_window(app: &tauri::AppHandle) -> Result<WebviewWindow, String> {
    get_or_create_notification_window_with_url(app, "notification.html")
}

fn calculate_notification_position(monitor: &tauri::Monitor, scale_factor: f64) -> (f64, f64) {
    let size = monitor.size();
    let width = 350.0 / scale_factor;

    // Position at top-right corner with padding
    let x = (size.width as f64 / scale_factor) - width - 20.0;
    let y = 20.0;

    (x, y)
}

// Attachment file storage
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AttachmentInfo {
    pub id: String,
    pub name: String,
    pub mime_type: String,
    pub size: u64,
    pub path: String,
    pub created_at: u64,
}

#[derive(Debug, Deserialize)]
pub struct SaveAttachmentRequest {
    pub name: String,
    pub r#type: String,
    pub data: String, // Base64 encoded data (data URL or raw base64)
}

#[tauri::command]
fn save_attachment(app: tauri::AppHandle, request: SaveAttachmentRequest) -> Result<AttachmentInfo, String> {
    // Generate unique ID for the attachment
    let attachment_id = Uuid::new_v4().to_string();
    
    // Get the app data directory
    let app_data_dir = app.path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    // Create attachments directory
    let attachments_dir = app_data_dir.join("attachments");
    fs::create_dir_all(&attachments_dir)
        .map_err(|e| format!("Failed to create attachments dir: {}", e))?;
    
    // Parse the base64 data (handle data URL format)
    let base64_data = if request.data.starts_with("data:") {
        // Extract base64 part from data URL
        request.data.split(',').nth(1).unwrap_or(&request.data)
    } else {
        &request.data
    };
    
    // Decode base64
    let file_bytes = BASE64.decode(base64_data)
        .map_err(|e| format!("Failed to decode base64: {}", e))?;
    
    // Create file path with original extension
    let file_path = attachments_dir.join(format!("{}_{}", attachment_id, request.name));
    
    // Write file
    fs::write(&file_path, &file_bytes)
        .map_err(|e| format!("Failed to write file: {}", e))?;
    
    // Create attachment info
    let attachment_info = AttachmentInfo {
        id: attachment_id,
        name: request.name.clone(),
        mime_type: request.r#type.clone(),
        size: file_bytes.len() as u64,
        path: file_path.to_string_lossy().to_string(),
        created_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs(),
    };
    
    println!("[Attachment] Saved: {} ({})", attachment_info.name, attachment_info.path);
    Ok(attachment_info)
}

#[tauri::command]
fn get_attachment(app: tauri::AppHandle, id: String) -> Result<String, String> {
    // Get the app data directory
    let app_data_dir = app.path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    let attachments_dir = app_data_dir.join("attachments");
    
    // Find the file with matching ID
    let mut found_path: Option<PathBuf> = None;
    if let Ok(entries) = fs::read_dir(&attachments_dir) {
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().to_string();
            if file_name.starts_with(&format!("{}_", id)) {
                found_path = Some(entry.path());
                break;
            }
        }
    }
    
    let file_path = found_path.ok_or_else(|| format!("Attachment not found: {}", id))?;
    
    // Read file and encode as base64
    let file_bytes = fs::read(&file_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;
    
    let base64_data = BASE64.encode(&file_bytes);
    
    // Determine mime type from file extension
    let mime_type = guess_mime_type(&file_path);
    
    // Return as data URL
    Ok(format!("data:{};base64,{}", mime_type, base64_data))
}

#[tauri::command]
fn delete_attachment(app: tauri::AppHandle, id: String) -> Result<(), String> {
    // Get the app data directory
    let app_data_dir = app.path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    let attachments_dir = app_data_dir.join("attachments");
    
    // Find and delete the file with matching ID
    if let Ok(entries) = fs::read_dir(&attachments_dir) {
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().to_string();
            if file_name.starts_with(&format!("{}_", id)) {
                fs::remove_file(entry.path())
                    .map_err(|e| format!("Failed to delete file: {}", e))?;
                println!("[Attachment] Deleted: {}", id);
                return Ok(());
            }
        }
    }
    
    Err(format!("Attachment not found: {}", id))
}

#[tauri::command]
fn get_attachment_preview(id: String, app: tauri::AppHandle) -> Result<AttachmentInfo, String> {
    // Get the app data directory
    let app_data_dir = app.path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    let attachments_dir = app_data_dir.join("attachments");
    
    // Find the file with matching ID
    let mut found_path: Option<PathBuf> = None;
    if let Ok(entries) = fs::read_dir(&attachments_dir) {
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().to_string();
            if file_name.starts_with(&format!("{}_", id)) {
                found_path = Some(entry.path());
                break;
            }
        }
    }
    
    let file_path = found_path.ok_or_else(|| format!("Attachment not found: {}", id))?;
    
    // Get file metadata
    let metadata = fs::metadata(&file_path)
        .map_err(|e| format!("Failed to get file metadata: {}", e))?;
    
    let file_name = file_path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .trim_start_matches(&format!("{}_", id))
        .to_string();
    
    Ok(AttachmentInfo {
        id,
        name: file_name,
        mime_type: guess_mime_type(&file_path),
        size: metadata.len(),
        path: file_path.to_string_lossy().to_string(),
        created_at: metadata.modified()
            .map_err(|e| format!("Failed to get modified time: {}", e))?
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs(),
    })
}

// Helper function to guess MIME type from file extension
fn guess_mime_type(path: &PathBuf) -> String {
    let extension = path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    
    match extension.as_str() {
        "pdf" => "application/pdf".to_string(),
        "jpg" | "jpeg" => "image/jpeg".to_string(),
        "png" => "image/png".to_string(),
        "gif" => "image/gif".to_string(),
        "webp" => "image/webp".to_string(),
        "svg" => "image/svg+xml".to_string(),
        "mp3" | "wav" | "ogg" => "audio/mpeg".to_string(),
        "mp4" | "webm" | "avi" => "video/mp4".to_string(),
        "txt" => "text/plain".to_string(),
        "md" => "text/markdown".to_string(),
        "html" | "htm" => "text/html".to_string(),
        "json" => "application/json".to_string(),
        "xml" => "application/xml".to_string(),
        "zip" | "rar" | "7z" | "tar" | "gz" => "application/zip".to_string(),
        "doc" | "docx" => "application/msword".to_string(),
        "xls" | "xlsx" => "application/vnd.ms-excel".to_string(),
        "ppt" | "pptx" => "application/vnd.ms-powerpoint".to_string(),
        _ => "application/octet-stream".to_string(),
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_log::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            send_notification, 
            hide_notification, 
            snooze_notification, 
            log_notification_error,
            save_attachment,
            get_attachment,
            delete_attachment,
            get_attachment_preview
        ])
        .setup(|app| {
            // Configure FS scope for attachments
            let fs_scope = app.fs_scope();
            if let Ok(app_data_dir) = app.path().app_data_dir() {
                let attachments_dir = app_data_dir.join("attachments");
                
                // Allow access to app data directory for attachments
                let _: Result<(), _> = fs_scope.allow_directory(&app_data_dir, true);
                let _: Result<(), _> = fs_scope.allow_directory(&attachments_dir, true);
                
                // Also allow downloads and temp directories
                if let Ok(download_dir) = app.path().download_dir() {
                    let _: Result<(), _> = fs_scope.allow_directory(&download_dir, true);
                }
                if let Ok(temp_dir) = app.path().temp_dir() {
                    let _: Result<(), _> = fs_scope.allow_directory(&temp_dir, true);
                }
            }

            // Register global shortcut for Cmd+Q to quit the app (works even when web app has focus)
            let shortcut = Shortcut::new(Some(Modifiers::META), Code::KeyQ);
            app.handle().plugin(
                tauri_plugin_global_shortcut::Builder::new()
                    .with_handler(move |_app, _shortcut, _event| {
                        std::process::exit(0);
                    })
                    .build(),
            )?;
            app.global_shortcut().register(shortcut)?;

            // Create custom menu without undo/redo accelerators to avoid conflicts with web app shortcuts
            let window_menu = Menu::new(app.handle())?;

            // App menu (macOS only)
            #[cfg(target_os = "macos")]
            {
                use tauri::menu::Submenu;
                let app_name = app.package_info().name.clone();
                let app_menu = Submenu::new(app.handle(), &app_name, true)?;

                // Add Quit menu item with Cmd+Q accelerator
                let quit = PredefinedMenuItem::quit(app.handle(), Some("Quit"))?;
                app_menu.append(&quit)?;

                window_menu.append(&app_menu)?;
            }

            // File menu
            let file_menu = MenuItem::with_id(app.handle(), "file", "File", true, None::<&str>)?;
            window_menu.append(&file_menu)?;

            // Edit menu without keyboard shortcuts
            let edit_menu = MenuItem::with_id(app.handle(), "edit", "Edit", true, None::<&str>)?;
            window_menu.append(&edit_menu)?;

            // View menu
            let view_menu = MenuItem::with_id(app.handle(), "view", "View", true, None::<&str>)?;
            window_menu.append(&view_menu)?;

            // Window menu
            let window_menu_item =
                MenuItem::with_id(app.handle(), "window", "Window", true, None::<&str>)?;
            window_menu.append(&window_menu_item)?;

            // Help menu with test notification item
            #[cfg(target_os = "macos")]
            {
                use tauri::menu::Submenu;
                let help_submenu = Submenu::new(app.handle(), "Help", true)?;
                
                // Add test notification menu item for debugging
                let test_notification = MenuItem::with_id(
                    app.handle(),
                    "test_notification",
                    "Send Test Notification",
                    true,
                    None::<&str>,
                )?;
                help_submenu.append(&test_notification)?;
                
                window_menu.append(&help_submenu)?;
            }
            
            #[cfg(not(target_os = "macos"))]
            {
                let help_menu = MenuItem::with_id(app.handle(), "help", "Help", true, None::<&str>)?;
                window_menu.append(&help_menu)?;
            }

            app.set_menu(window_menu)?;

            // Set up menu event handler for test notification
            app.on_menu_event(move |app, event| {
                if event.id == "test_notification" {
                    println!("[Rust Menu] Test notification menu item clicked!");
                    
                    let timestamp = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_err(|e| e.to_string())
                        .unwrap()
                        .as_millis() as u64;
                    
                    let id = format!("notif_menu_{}", NOTIFICATION_ID_COUNTER.fetch_add(1, Ordering::SeqCst));
                    
                    let notification_data = NotificationData {
                        id,
                        title: "Test from Menu".to_string(),
                        body: "This is a test notification sent from the Rust backend menu!".to_string(),
                        timestamp,
                    };
                    
                    // Get or create notification window and emit event
                    match get_or_create_notification_window(app) {
                        Ok(window) => {
                            let emit_result: Result<(), tauri::Error> = window.emit("notification://show", &notification_data);
                            match emit_result {
                                Ok(_) => println!("[Rust Menu] Notification event emitted successfully!"),
                                Err(e) => println!("[Rust Menu] Failed to emit notification event: {:?}", e),
                            }
                        }
                        Err(e) => println!("[Rust Menu] Failed to get notification window: {:?}", e),
                    }
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
