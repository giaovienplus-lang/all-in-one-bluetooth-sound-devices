//! Biểu tượng ở khay hệ thống.

use crate::tai_nghe::TrangThai;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

const MA: &str = "khay";

pub fn hien_cua_so(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        crate::dat_hien(&w, true);
    }
}

pub fn khoi_tao(app: &AppHandle) -> tauri::Result<()> {
    let mo = MenuItem::with_id(app, "mo", "Mở cửa sổ", true, None::<&str>)?;
    let thoat = MenuItem::with_id(app, "thoat", "Thoát", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&mo, &thoat])?;
    let mut b = TrayIconBuilder::with_id(MA)
        .tooltip(TrangThai::default().goi_y())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "mo" => hien_cua_so(app),
            "thoat" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                hien_cua_so(tray.app_handle());
            }
        });
    if let Some(i) = app.default_window_icon() {
        b = b.icon(i.clone());
    }
    b.build(app)?;
    Ok(())
}

pub fn cap_nhat(app: &AppHandle, tt: &TrangThai) {
    if let Some(t) = app.tray_by_id(MA) {
        let _ = t.set_tooltip(Some(tt.goi_y()));
    }
}
