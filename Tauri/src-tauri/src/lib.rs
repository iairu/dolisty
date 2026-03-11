use global_hotkey::hotkey::{Code, Modifiers};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{Manager, WebviewWindow, Emitter};

static NOTIFICATION_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Deserialize)]
pub struct NotificationPayload {
    pub title: String,
    pub body: String,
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
    println!("[Rust] send_notification called with title: {}, body: {}", payload.title, payload.body);
    
    let id = format!("notif_{}", NOTIFICATION_ID_COUNTER.fetch_add(1, Ordering::SeqCst));
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis() as u64;
    
    let notification_data = NotificationData {
        id: id.clone(),
        title: payload.title,
        body: payload.body,
        timestamp,
    };
    
    println!("[Rust] Emitting notification event to notification window: {}", id);
    
    // Get or create notification window
    let notif_window = get_or_create_notification_window(&app)?;
    
    // Emit event to notification window
    notif_window.emit("notification://show", &notification_data)
        .map_err(|e| format!("Failed to emit notification event: {}", e))?;
    
    println!("[Rust] Notification event emitted successfully to window");
    
    Ok(NotificationResult { success: true, id })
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

fn get_or_create_notification_window(app: &tauri::AppHandle) -> Result<WebviewWindow, String> {
    // Try to get existing window
    if let Some(window) = app.get_webview_window("notification") {
        println!("[Rust] Using existing notification window");
        return Ok(window);
    }
    
    // Create new notification window
    println!("[Rust] Creating new notification window");
    
    let window = WebviewWindow::builder(app, "notification", tauri::WebviewUrl::App("notification.html".into()))
        .title("Notification")
        .inner_size(420.0, 180.0)
        .position(100.0, 100.0)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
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

fn calculate_notification_position(monitor: &tauri::Monitor, scale_factor: f64) -> (f64, f64) {
    let size = monitor.size();
    let width = 420.0 / scale_factor;
    
    // Position at top-right corner with padding
    let x = (size.width as f64 / scale_factor) - width - 20.0;
    let y = 20.0;
    
    (x, y)
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![send_notification, hide_notification, snooze_notification])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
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
                            match window.emit("notification://show", &notification_data) {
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
