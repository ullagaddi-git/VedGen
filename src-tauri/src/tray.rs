use anyhow::{anyhow, Result};
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{App, Emitter, Manager};

const SETTINGS_WINDOW_LABEL: &str = "main";

pub fn build(app: &App) -> Result<()> {
    let open_settings = MenuItemBuilder::with_id("open_settings", "Open Settings").build(app)?;
    let toggle_loupe = MenuItemBuilder::with_id("toggle_loupe", "Toggle Loupe").build(app)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let exit_item = MenuItemBuilder::with_id("exit", "Exit").build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[&open_settings, &toggle_loupe, &separator, &exit_item])
        .build()?;

    let icon = app
        .default_window_icon()
        .ok_or_else(|| anyhow!("no default window icon configured"))?
        .clone();

    let _tray = TrayIconBuilder::with_id("loupex-tray")
        .icon(icon)
        .tooltip("LoupeX")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app_handle, event| match event.id().as_ref() {
            "open_settings" => show_settings(app_handle),
            "toggle_loupe" => {
                let _ = app_handle.emit("toggle-loupe", ());
            }
            "exit" => app_handle.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = event
            {
                let _ = tray.app_handle().emit("toggle-loupe", ());
            }
        })
        .build(app)?;

    Ok(())
}

fn show_settings<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    if let Some(window) = app.get_webview_window(SETTINGS_WINDOW_LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
