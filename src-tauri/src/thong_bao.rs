//! Popup nhỏ ở góc phải dưới màn hình khi một tai nghe/loa Bluetooth vừa kết nối (giống AirPods trên iPhone).
//! Cửa sổ riêng "thong-bao" (không khung, nền trong suốt, luôn trên cùng, không chiếm bàn phím), tự đóng sau vài giây.

use crate::tai_nghe::{KetNoi, TrangThai};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder};

const NHAN: &str = "thong-bao";
const RONG: f64 = 360.0;
/// Cao tạm lúc mở; popup đo nội dung rồi gọi `dat_cao_thong_bao`.
const CAO: f64 = 300.0;
const LE: f64 = 8.0;

/// Không báo lại cùng một thiết bị trong khoảng này (Windows báo nối và kênh điều khiển mở lại gần như cùng lúc).
const CACH_BAO: Duration = Duration::from_secs(20);

/// Điều đã thấy ở lần xét trước.
struct Nho {
    dang_noi: HashSet<String>,
    /// Thiết bị đang mở được kênh điều khiển.
    dieu_khien: Option<String>,
    /// Thiết bị đã từng mở được kênh điều khiển từ lúc bật app.
    tung_mo: HashSet<String>,
    lan_bao: HashMap<String, Instant>,
}

/// `None` khi chưa có danh sách đầu tiên.
static NHO: Mutex<Option<Nho>> = Mutex::new(None);

/// Gọi mỗi lần trạng thái đổi. Hiện popup khi một thiết bị vừa chuyển sang "đang nối" theo Windows, hoặc khi kênh
/// điều khiển mở lại cho thiết bị đã từng điều khiển (tai nghe vào hộp rồi ra nhanh, Windows chưa kịp báo ngắt).
/// Danh sách đầu tiên và lần mở kênh đầu tiên lúc bật app chỉ ghi nhớ, không hiện.
pub fn xet(app: &AppHandle, tt: &TrangThai) {
    if tt.thiet_bi.is_empty() {
        return;
    }
    let moi: HashSet<String> = tt.thiet_bi.iter().filter(|t| t.dang_noi).map(|t| t.dia_chi.clone()).collect();
    let dk = if tt.ket_noi == KetNoi::DaKetNoi { tt.dia_chi.clone() } else { None };
    if let Some(dc) = can_bao(&mut NHO.lock().unwrap(), moi, dk, Instant::now()) {
        hien(app, &dc);
    }
}

fn can_bao(g: &mut Option<Nho>, moi: HashSet<String>, dk: Option<String>, bay_gio: Instant) -> Option<String> {
    let Some(n) = g.as_mut() else {
        *g = Some(Nho { dang_noi: moi, tung_mo: dk.iter().cloned().collect(), dieu_khien: dk, lan_bao: HashMap::new() });
        return None;
    };
    let vua_noi = moi.difference(&n.dang_noi).next().cloned();
    let mo_lai = dk.clone().filter(|d| n.dieu_khien.as_ref() != Some(d) && n.tung_mo.contains(d));
    if let Some(d) = &dk {
        n.tung_mo.insert(d.clone());
    }
    n.dang_noi = moi;
    n.dieu_khien = dk;
    let dc = vua_noi.or(mo_lai)?;
    if n.lan_bao.get(&dc).is_some_and(|t| bay_gio.duration_since(*t) < CACH_BAO) {
        return None;
    }
    n.lan_bao.insert(dc.clone(), bay_gio);
    Some(dc)
}

fn hien(app: &AppHandle, dia_chi: &str) {
    // đang xem cửa sổ chính thì màn chính đã cho thấy rồi
    if app.get_webview_window("main").is_some_and(|w| w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false)) {
        return;
    }
    mo(app, dia_chi);
}

/// Bản chạy thử: hiện popup cho một địa chỉ để chụp màn, không cần nối tai nghe thật
/// (`emit("thu-thong-bao", "<địa chỉ>")` từ cửa sổ chính).
#[cfg(debug_assertions)]
pub fn thu(app: &AppHandle, payload: &str) {
    if let Ok(dc) = serde_json::from_str::<String>(payload) {
        mo(app, &dc);
    }
}

fn mo(app: &AppHandle, dia_chi: &str) {
    if app.get_webview_window(NHAN).is_some() {
        let _ = app.emit_to(NHAN, "thong-bao-moi", dia_chi);
        return;
    }
    let Some((x, y)) = vi_tri(app, CAO) else { return };
    let url = WebviewUrl::App(format!("index.html#{NHAN}/{dia_chi}").into());
    let _ = WebviewWindowBuilder::new(app, NHAN, url)
        .title("Đã kết nối")
        .inner_size(RONG, CAO)
        .position(x, y)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .focused(false)
        .build();
}

/// Góc phải dưới vùng làm việc của màn hình chính (trên thanh tác vụ), theo đơn vị logic.
fn vi_tri(app: &AppHandle, cao: f64) -> Option<(f64, f64)> {
    let mh = app.primary_monitor().ok()??;
    let k = mh.scale_factor();
    let vung = mh.work_area();
    let x = (vung.position.x as f64 + vung.size.width as f64) / k - RONG - LE;
    let y = (vung.position.y as f64 + vung.size.height as f64) / k - cao - LE;
    Some((x, y))
}

/// Popup đo chiều cao nội dung rồi gọi: đổi cỡ cửa sổ cho vừa, giữ đáy sát thanh tác vụ.
#[tauri::command]
pub fn dat_cao_thong_bao(app: AppHandle, cao: f64) {
    let cao = cao.clamp(120.0, 600.0);
    if let (Some(w), Some((x, y))) = (app.get_webview_window(NHAN), vi_tri(&app, cao)) {
        let _ = w.set_size(LogicalSize::new(RONG, cao));
        let _ = w.set_position(LogicalPosition::new(x, y));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ds(v: &[&str]) -> HashSet<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn lan_dau_chi_nho_roi_bao_thiet_bi_vua_noi() {
        let t0 = Instant::now();
        let mut g = None;
        assert_eq!(can_bao(&mut g, ds(&["A"]), None, t0), None);
        assert_eq!(can_bao(&mut g, ds(&["A"]), Some("A".into()), t0), None);
        // loa B vừa nối
        assert_eq!(can_bao(&mut g, ds(&["A", "B"]), Some("A".into()), t0), Some("B".into()));
        assert_eq!(can_bao(&mut g, ds(&["A", "B"]), Some("A".into()), t0), None);
    }

    #[test]
    fn tai_nghe_vao_hop_ra_nhanh_van_bao() {
        let t0 = Instant::now();
        let mut g = None;
        can_bao(&mut g, ds(&["A"]), None, t0);
        can_bao(&mut g, ds(&["A"]), Some("A".into()), t0);
        // kênh đóng nhưng Windows vẫn báo đang nối, rồi kênh mở lại
        assert_eq!(can_bao(&mut g, ds(&["A"]), None, t0), None);
        let t1 = t0 + Duration::from_secs(30);
        assert_eq!(can_bao(&mut g, ds(&["A"]), Some("A".into()), t1), Some("A".into()));
    }

    #[test]
    fn windows_bao_noi_roi_kenh_mo_chi_bao_mot_lan() {
        let t0 = Instant::now();
        let mut g = None;
        can_bao(&mut g, ds(&["A"]), Some("A".into()), t0);
        can_bao(&mut g, ds(&[]), None, t0);
        let t1 = t0 + Duration::from_secs(60);
        assert_eq!(can_bao(&mut g, ds(&["A"]), None, t1), Some("A".into()));
        assert_eq!(can_bao(&mut g, ds(&["A"]), Some("A".into()), t1 + Duration::from_secs(4)), None);
    }

    #[test]
    fn lan_mo_kenh_dau_tien_khong_bao() {
        let t0 = Instant::now();
        let mut g = None;
        can_bao(&mut g, ds(&["A"]), None, t0);
        // lần đầu mở được kênh cho A (lúc bật app): không báo
        assert_eq!(can_bao(&mut g, ds(&["A"]), Some("A".into()), t0), None);
    }
}
