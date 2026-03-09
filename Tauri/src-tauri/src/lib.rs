use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
use global_hotkey::hotkey::{Code, Modifiers};

pub fn run() {
  tauri::Builder::default()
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
          .build()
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
      let window_menu_item = MenuItem::with_id(app.handle(), "window", "Window", true, None::<&str>)?;
      window_menu.append(&window_menu_item)?;
      
      // Help menu
      let help_menu = MenuItem::with_id(app.handle(), "help", "Help", true, None::<&str>)?;
      window_menu.append(&help_menu)?;
      
      app.set_menu(window_menu)?;
      
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
