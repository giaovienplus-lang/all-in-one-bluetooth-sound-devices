mod am_luong;
mod bao_cao;
mod cap_nhat;
mod am_thanh;
mod chuyen;
mod ket_noi_am;
mod khay;
mod khoi_dong;
mod nhac;
mod tai_nghe;
mod thong_bao;

use tai_nghe::{Ben, Lenh, TaiNghe, TrangThai};
use tauri::{Manager, State, WindowEvent};

#[tauri::command]
fn lay_trang_thai(tn: State<TaiNghe>) -> TrangThai {
    tn.trang_thai.lock().unwrap().clone()
}

#[tauri::command]
fn dat_che_do(tn: State<TaiNghe>, khoa: String, bat: bool) -> Result<(), String> {
    tn.gui(Lenh::CheDo(khoa, bat))
}

#[tauri::command]
fn dat_phim(tn: State<TaiNghe>, cu_chi: u8, hanh_dong: u8) -> Result<(), String> {
    tn.gui(Lenh::Phim(cu_chi, hanh_dong))
}

#[tauri::command]
fn tim_tai_nghe(tn: State<TaiNghe>, ben: String, bat: bool) -> Result<(), String> {
    let ben = match ben.as_str() {
        "trai" => Ben::Trai,
        "phai" => Ben::Phai,
        "hai" => Ben::Hai,
        _ => return Err("Bên tai nghe không hợp lệ.".into()),
    };
    tn.gui(Lenh::Tim { ben, bat })
}

#[tauri::command]
fn dat_chong_on(tn: State<TaiNghe>, che_do: u8) -> Result<(), String> {
    tn.gui(Lenh::ChongOn(che_do))
}

#[tauri::command]
fn dat_muc_chong_on(tn: State<TaiNghe>, che_do: u8, muc: u8) -> Result<(), String> {
    tn.gui(Lenh::MucChongOn { che_do, muc })
}

#[tauri::command]
fn dat_eq_preset(tn: State<TaiNghe>, preset: u8) -> Result<(), String> {
    tn.gui(Lenh::EqPreset(preset))
}

#[tauri::command]
fn dat_eq_tuy_chinh(tn: State<TaiNghe>, preset: Option<String>, gains: Option<Vec<i8>>) -> Result<(), String> {
    tn.gui(Lenh::EqTuyChinh { preset, gains })
}

#[tauri::command]
fn dat_den_bat(tn: State<TaiNghe>, bat: bool) -> Result<(), String> {
    tn.gui(Lenh::DenBat(bat))
}

#[tauri::command]
fn dat_den_do_sang(tn: State<TaiNghe>, do_sang: u8) -> Result<(), String> {
    tn.gui(Lenh::DenDoSang(do_sang))
}

#[tauri::command]
fn dat_den_hieu_ung(tn: State<TaiNghe>, hieu_ung: u8) -> Result<(), String> {
    tn.gui(Lenh::DenHieuUng(hieu_ung))
}

/// Chuyển sang tai nghe/loa Bluetooth khác theo thứ tự an toàn (`chuyen`): dừng nhạc, ngắt thiết bị Bluetooth cũ,
/// đổi loa mặc định, chờ phát được, phát tiếp theo tùy chọn; rồi chuyển kênh điều khiển sang thiết bị đó.
#[tauri::command(async)]
fn chon_thiet_bi(tn: State<'_, TaiNghe>, dia_chi: String) -> Result<(), String> {
    chuyen::sang_bt(&tn, dia_chi, false)
}

/// Mở một địa chỉ (trang Cài đặt, trang web) bằng chương trình mặc định của Windows.
/// Dùng ShellExecute (không qua cmd) để ký tự như "&" trong đường link không thành lệnh.
fn mo_ngoai(dich: &str, loi: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::{HSTRING, PCWSTR, w};
        // SAFETY: các chuỗi sống tới hết lời gọi.
        let kq = unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(dich), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
        if kq.0 as isize > 32 { Ok(()) } else { Err(loi.to_string()) }
    }
    #[cfg(not(windows))]
    {
        let _ = (dich, loi);
        Err("Chỉ dùng được trên Windows.".to_string())
    }
}

/// Mở trang Bluetooth trong Cài đặt Windows.
#[tauri::command]
fn mo_cai_dat_bluetooth() -> Result<(), String> {
    mo_ngoai("ms-settings:bluetooth", "Không mở được Cài đặt Bluetooth. Mở Cài đặt Windows rồi vào Bluetooth.")
}

/// Ngắt hẳn thiết bị (như Cài đặt Bluetooth của Windows), kiểm lại là đã ngắt thật; nhạc đang ra thiết bị này thì dừng
/// trước, phát tiếp sau theo tùy chọn. App không tự nối lại thiết bị này.
#[tauri::command(async)]
fn ngat_thiet_bi(tn: State<'_, TaiNghe>, dia_chi: String) -> Result<(), String> {
    chuyen::ngat(&tn, dia_chi)
}

/// Kết nối lại thiết bị đã ghép (như nút Kết nối trong Cài đặt Windows) theo thứ tự an toàn, ưu tiên điều khiển
/// thiết bị đó; có âm thanh rồi thì cho Windows phát ra đó và phát tiếp nhạc theo tùy chọn.
#[tauri::command(async)]
fn noi_thiet_bi(tn: State<'_, TaiNghe>, dia_chi: String) -> Result<(), String> {
    chuyen::sang_bt(&tn, dia_chi, true)
}

#[tauri::command]
fn lay_tuy_chon_nhac() -> nhac::TuyChon {
    nhac::tuy_chon()
}

#[tauri::command(async)]
fn dat_tuy_chon_nhac(tuy_chon: nhac::TuyChon) -> Result<(), String> {
    nhac::dat_tuy_chon(tuy_chon)
}

/// Thu báo cáo thiết bị (khoảng 10 giây vì có nghe kênh điều khiển). Chỉ đọc, không gửi lệnh tới thiết bị.
#[tauri::command]
async fn thu_bao_cao(app: tauri::AppHandle, tn: State<'_, TaiNghe>, dia_chi: String) -> Result<bao_cao::BaoCao, String> {
    let (dang_dk, firmware) = {
        let t = tn.trang_thai.lock().unwrap();
        let dk = t.ket_noi == tai_nghe::KetNoi::DaKetNoi && t.dia_chi.as_deref() == Some(dia_chi.as_str());
        (dk, if dk { t.firmware.clone() } else { None })
    };
    let phien_ban = app.package_info().version.to_string();
    tauri::async_runtime::spawn_blocking(move || bao_cao::thu(&dia_chi, dang_dk, firmware, &phien_ban))
        .await
        .map_err(|_| "Lỗi khi thu thông tin thiết bị.".to_string())?
}

/// Mở trang tạo báo cáo mới trên GitHub, điền sẵn nội dung người dùng đã xem.
#[tauri::command]
fn gui_bao_cao_github(tieu_de: String, noi_dung: String) -> Result<(), String> {
    mo_ngoai(&bao_cao::duong_dan_github(&tieu_de, &noi_dung), "Không mở được trình duyệt. Bấm Sao chép rồi gửi theo cách khác.")
}

/// Âm lượng mọi đầu ra đang bật và các app trên từng đầu ra.
#[tauri::command(async)]
fn lay_am_luong() -> Result<Vec<am_luong::LoaAm>, String> {
    am_luong::lay()
}

/// Cho Windows phát ra đầu ra `id` (loa máy tính, jack, USB), không đổi tai nghe đang điều khiển; giữ nhạc theo tùy chọn.
#[tauri::command(async)]
fn dat_loa_mac_dinh(tn: State<'_, TaiNghe>, id: String) -> Result<(), String> {
    chuyen::sang_loa(&tn, id)
}

#[tauri::command(async)]
fn chinh_am_luong_loa(id: String, muc: Option<u8>, tat_tieng: Option<bool>) -> Result<(), String> {
    am_luong::chinh_loa(id, muc, tat_tieng)
}

#[tauri::command(async)]
fn chinh_am_luong_app(id_loa: String, khoa: String, muc: Option<u8>, tat_tieng: Option<bool>) -> Result<(), String> {
    am_luong::chinh_app(id_loa, khoa, muc, tat_tieng)
}

/// Bấm vào popup kết nối: mở cửa sổ chính.
#[tauri::command]
fn mo_cua_so_chinh(app: tauri::AppHandle) {
    khay::hien_cua_so(&app);
}

/// Mở trang web, kênh của tác giả trong trình duyệt. Chỉ nhận tên trong danh sách, không nhận địa chỉ tùy ý từ giao diện.
#[tauri::command]
fn mo_kenh(kenh: String) -> Result<(), String> {
    let dia_chi = match kenh.as_str() {
        "youtube" => "https://youtube.com/@thuanthanthien",
        "tiktok" => "https://tiktok.com/@thuanthanthien98",
        "web" => "https://thuanthanthien.pages.dev",
        _ => return Err("Không rõ kênh cần mở.".into()),
    };
    mo_ngoai(dia_chi, "Không mở được trình duyệt.")
}

#[tauri::command]
fn lay_cap_nhat(app: tauri::AppHandle) -> cap_nhat::TrangThaiCapNhat {
    cap_nhat::trang_thai(&app)
}

#[tauri::command]
fn kiem_cap_nhat(app: tauri::AppHandle) {
    cap_nhat::kiem(&app);
}

#[tauri::command]
fn cap_nhat_ngay(app: tauri::AppHandle) -> Result<(), String> {
    cap_nhat::ap_dung(&app)
}

#[tauri::command]
fn lay_khoi_dong() -> bool {
    khoi_dong::dang_bat()
}

#[tauri::command]
fn dat_khoi_dong(bat: bool) -> Result<(), String> {
    khoi_dong::dat(bat)
}

#[tauri::command]
fn ket_noi_lai(tn: State<TaiNghe>) -> Result<(), String> {
    tn.gui(Lenh::KetNoiLai)
}

/// Cửa sổ bỏ khung Windows: xin DWM bo tròn góc (Windows 11; Windows 10 tự bỏ qua).
fn bo_goc(w: &tauri::WebviewWindow) {
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};
    if let Ok(h) = w.hwnd() {
        let kieu = DWMWCP_ROUND;
        unsafe {
            DwmSetWindowAttribute(
                h.0 as _,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                &kieu as *const _ as *const _,
                size_of_val(&kieu) as u32,
            );
        }
    }
}

fn bao_webview(w: &tauri::WebviewWindow, hien: bool) {
    let _ = w.with_webview(move |wv| unsafe {
        let _ = wv.controller().SetIsVisible(hien);
    });
}

/// Hiện/ẩn cửa sổ chính, báo cả WebView2: tauri chỉ ẩn khung cửa sổ, trang vẫn tưởng đang hiện
/// (`document.hidden` = false) nên vòng đọc âm lượng cứ chạy. Báo ẩn thì trang dừng các vòng đọc và WebView2 bớt tốn máy.
pub fn dat_hien(w: &tauri::WebviewWindow, hien: bool) {
    if hien {
        let _ = w.unminimize();
        let _ = w.show();
    }
    bao_webview(w, hien);
    if hien {
        let _ = w.set_focus();
    } else {
        let _ = w.hide();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    cap_nhat::sau_khi_mo();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| khay::hien_cua_so(app)))
        .setup(|app| {
            cap_nhat::khoi_tao(app.handle());
            khoi_dong::lam_moi_duong_dan();
            khoi_dong::bat_lan_dau(app.path().app_data_dir().ok().map(|d| d.join("da-bat-khoi-dong")));
            khay::khoi_tao(app.handle())?;
            if let Some(w) = app.get_webview_window("main") {
                bo_goc(&w);
                // mở cùng Windows thì chạy ẩn ở khay; cửa sổ tạo ẩn sẵn (tauri.conf "visible": false)
                dat_hien(&w, !std::env::args().any(|a| a == khoi_dong::CO_AN));
            }
            #[cfg(debug_assertions)]
            {
                use tauri::Listener;
                let h = app.handle().clone();
                app.listen_any("thu-thong-bao", move |e| thong_bao::thu(&h, e.payload()));
            }
            nhac::khoi_tao(app.path().app_data_dir().ok().map(|d| d.join("nhac.json")));
            let tn = tai_nghe::khoi_dong(app.handle().clone());
            #[cfg(windows)]
            {
                let tt = tn.trang_thai.clone();
                nhac::theo_doi(move || tt.lock().unwrap().thiet_bi.iter().map(|t| t.ten.clone()).collect());
                chuyen::theo_doi(app.handle().clone(), tn.clone());
            }
            app.manage(tn);
            Ok(())
        })
        .on_window_event(|w, e| {
            // nút đóng chỉ ẩn xuống khay; thoát hẳn bằng menu khay
            let Some(ww) = w.get_webview_window(w.label()).filter(|_| w.label() == "main") else { return };
            match e {
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    dat_hien(&ww, false);
                }
                // thu nhỏ xuống thanh tác vụ cũng báo WebView2 là đang ẩn
                WindowEvent::Resized(_) if ww.is_visible().unwrap_or(false) => {
                    bao_webview(&ww, !ww.is_minimized().unwrap_or(false));
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            mo_cua_so_chinh,
            thong_bao::dat_cao_thong_bao,
            lay_trang_thai,
            lay_tuy_chon_nhac,
            dat_tuy_chon_nhac,
            dat_che_do,
            dat_phim,
            tim_tai_nghe,
            dat_chong_on,
            dat_muc_chong_on,
            dat_eq_preset,
            dat_eq_tuy_chinh,
            dat_den_bat,
            dat_den_do_sang,
            dat_den_hieu_ung,
            chon_thiet_bi,
            mo_cai_dat_bluetooth,
            mo_kenh,
            lay_am_luong,
            thu_bao_cao,
            gui_bao_cao_github,
            ngat_thiet_bi,
            noi_thiet_bi,
            dat_loa_mac_dinh,
            chinh_am_luong_loa,
            chinh_am_luong_app,
            lay_cap_nhat,
            kiem_cap_nhat,
            cap_nhat_ngay,
            lay_khoi_dong,
            dat_khoi_dong,
            ket_noi_lai
        ])
        .run(tauri::generate_context!())
        .expect("không chạy được All In One Bluetooth Sound Devices");
}
