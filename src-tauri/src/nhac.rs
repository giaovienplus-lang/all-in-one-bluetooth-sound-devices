//! Nhạc khi đổi thiết bị (theo tùy chọn người dùng): giữ nhạc khi chuyển thiết bị, tự phát khi kết nối,
//! tự dừng khi ngắt hoặc tai nghe rời máy (để nhạc không phát ra loa máy tính).
//! Điều khiển trình phát qua Windows.Media.Control: mọi app có nút phát/dừng của Windows (trình duyệt, Spotify...).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct TuyChon {
    /// Đang phát mà chuyển thiết bị thì phát tiếp ở thiết bị mới.
    pub giu_khi_chuyen: bool,
    /// Kết nối tai nghe/loa Bluetooth thì phát tiếp nhạc đang dừng.
    pub phat_khi_noi: bool,
    /// Ngắt thiết bị đang phát (hoặc tai nghe rời máy) thì dừng nhạc.
    pub dung_khi_ngat: bool,
}

impl Default for TuyChon {
    fn default() -> Self {
        TuyChon { giu_khi_chuyen: true, phat_khi_noi: true, dung_khi_ngat: true }
    }
}

static TEP: Mutex<Option<PathBuf>> = Mutex::new(None);
static TUY_CHON: Mutex<Option<TuyChon>> = Mutex::new(None);
/// App đang đổi, ngắt, nối thiết bị (số việc đang chạy, lúc việc cuối xong): các vòng theo dõi để việc đó tự lo nhạc.
static DANG_CHUYEN: Mutex<(u32, Option<Instant>)> = Mutex::new((0, None));
/// Sau khi đổi xong, Windows và trình phát còn báo đổi thêm một lúc: vòng theo dõi bỏ qua thêm chừng này.
const BO_QUA_SAU_CHUYEN: Duration = Duration::from_secs(3);

pub fn khoi_tao(tep: Option<PathBuf>) {
    let t = tep.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    *TUY_CHON.lock().unwrap() = Some(t);
    *TEP.lock().unwrap() = tep;
}

pub fn tuy_chon() -> TuyChon {
    TUY_CHON.lock().unwrap().unwrap_or_default()
}

pub fn dat_tuy_chon(t: TuyChon) -> Result<(), String> {
    if let Some(tep) = TEP.lock().unwrap().as_ref() {
        if let Some(cha) = tep.parent() {
            std::fs::create_dir_all(cha).map_err(|e| format!("Không lưu được tùy chọn: {e}"))?;
        }
        let tam = tep.with_extension("json.tmp");
        std::fs::write(&tam, serde_json::to_string_pretty(&t).map_err(|e| e.to_string())?).map_err(|e| format!("Không lưu được tùy chọn: {e}"))?;
        std::fs::rename(&tam, tep).map_err(|e| format!("Không lưu được tùy chọn: {e}"))?;
    }
    *TUY_CHON.lock().unwrap() = Some(t);
    Ok(())
}

/// Giữ trong suốt lúc app đổi/ngắt/nối thiết bị; bỏ đi (hết hàm) là xong.
pub struct DangChuyen(());

impl Drop for DangChuyen {
    fn drop(&mut self) {
        let mut g = DANG_CHUYEN.lock().unwrap_or_else(|e| e.into_inner());
        g.0 = g.0.saturating_sub(1);
        g.1 = Some(Instant::now());
    }
}

pub fn bat_dau_chuyen() -> DangChuyen {
    DANG_CHUYEN.lock().unwrap_or_else(|e| e.into_inner()).0 += 1;
    DangChuyen(())
}

pub fn dang_chuyen() -> bool {
    let g = DANG_CHUYEN.lock().unwrap_or_else(|e| e.into_inner());
    g.0 > 0 || g.1.is_some_and(|t| t.elapsed() < BO_QUA_SAU_CHUYEN)
}

#[cfg(windows)]
mod win {
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession as Phien, GlobalSystemMediaTransportControlsSessionManager as QuanLy,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as TrangThaiPhat,
    };

    fn quan_ly() -> Option<QuanLy> {
        QuanLy::RequestAsync().and_then(|a| a.join()).ok()
    }

    fn cac_phien(ql: &QuanLy) -> Vec<Phien> {
        let Ok(ds) = ql.GetSessions() else { return Vec::new() };
        (0..ds.Size().unwrap_or(0)).filter_map(|i| ds.GetAt(i).ok()).collect()
    }

    fn trang_thai(p: &Phien) -> Option<TrangThaiPhat> {
        p.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).ok()
    }

    pub fn dang_phat() -> bool {
        quan_ly().is_some_and(|ql| cac_phien(&ql).iter().any(|p| trang_thai(p) == Some(TrangThaiPhat::Playing)))
    }

    /// Dừng mọi trình đang phát; true nếu có dừng được ít nhất một.
    pub fn tam_dung() -> bool {
        let Some(ql) = quan_ly() else { return false };
        let mut co = false;
        for p in cac_phien(&ql).iter().filter(|p| trang_thai(p) == Some(TrangThaiPhat::Playing)) {
            co |= p.TryPauseAsync().and_then(|a| a.join()).unwrap_or(false);
        }
        co
    }

    /// Phát tiếp trình Windows đang chọn (trình dùng gần nhất) nếu nó đang dừng.
    pub fn phat_tiep() -> bool {
        let Some(p) = quan_ly().and_then(|ql| ql.GetCurrentSession().ok()) else { return false };
        trang_thai(&p) == Some(TrangThaiPhat::Paused) && p.TryPlayAsync().and_then(|a| a.join()).unwrap_or(false)
    }
}

#[cfg(windows)]
pub fn dang_phat() -> bool {
    crate::am_thanh::trong_com(win::dang_phat).unwrap_or(false)
}

#[cfg(windows)]
pub fn tam_dung() -> bool {
    crate::am_thanh::trong_com(win::tam_dung).unwrap_or(false)
}

#[cfg(windows)]
pub fn phat_tiep() -> bool {
    crate::am_thanh::trong_com(win::phat_tiep).unwrap_or(false)
}

#[cfg(not(windows))]
pub fn dang_phat() -> bool {
    false
}

#[cfg(not(windows))]
pub fn tam_dung() -> bool {
    false
}

#[cfg(not(windows))]
pub fn phat_tiep() -> bool {
    false
}

/// Loa Windows đang phát ra ở một lần xem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoaHienTai {
    pub id: String,
    /// Loa này là tai nghe/loa Bluetooth.
    pub bluetooth: bool,
    pub dang_bat: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ViecNhac {
    Khong,
    TamDung,
    PhatTiep,
}

/// Quyết định khi loa đổi mà không do người dùng bấm trong app (`cu_con_bat`: loa cũ giờ còn bật không):
/// loa Bluetooth đang phát bị rời (vào hộp, tắt, xa máy) → dừng nhạc; đổi tay trong Windows (loa cũ vẫn bật) thì thôi;
/// Windows tự chuyển sang tai nghe/loa Bluetooth vừa nối → phát tiếp.
pub fn xet_doi_loa(truoc: &LoaHienTai, nay: Option<&LoaHienTai>, cu_con_bat: bool, vua_noi: bool, t: TuyChon) -> ViecNhac {
    if truoc.bluetooth && truoc.dang_bat && !cu_con_bat {
        return if t.dung_khi_ngat { ViecNhac::TamDung } else { ViecNhac::Khong };
    }
    match nay {
        Some(n) if n.id != truoc.id && n.bluetooth && n.dang_bat && vua_noi && t.phat_khi_noi => ViecNhac::PhatTiep,
        _ => ViecNhac::Khong,
    }
}

/// Vòng nền: mỗi 300 ms xem loa mặc định của Windows để dừng/phát nhạc khi tai nghe tự rời hoặc tự nối.
#[cfg(windows)]
pub fn theo_doi(ten_bluetooth: impl Fn() -> Vec<String> + Send + 'static) {
    std::thread::spawn(move || {
        // SAFETY: luồng này giữ COM tới hết đời app.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let mut truoc: Option<LoaHienTai> = None;
        let mut bat_luc: std::collections::HashMap<String, Instant> = std::collections::HashMap::new();
        loop {
            std::thread::sleep(Duration::from_millis(300));
            let bt = ten_bluetooth();
            let nay = crate::am_thanh::loa_mac_dinh().map(|(id, ten, dang_bat)| LoaHienTai { id, bluetooth: bt.contains(&ten), dang_bat });
            if let Some(n) = nay.as_ref().filter(|n| n.dang_bat) {
                bat_luc.entry(n.id.clone()).or_insert_with(Instant::now);
            }
            if let Some(cu) = &truoc {
                if !dang_chuyen() && Some(cu) != nay.as_ref() {
                    // loa mới bật trong 20 giây gần đây: coi là vừa nối
                    let vua_noi = nay.as_ref().and_then(|n| bat_luc.get(&n.id)).is_some_and(|t| t.elapsed() < Duration::from_secs(20));
                    let cu_con_bat = crate::am_thanh::dang_bat_id(&cu.id);
                    match xet_doi_loa(cu, nay.as_ref(), cu_con_bat, vua_noi, tuy_chon()) {
                        ViecNhac::TamDung => {
                            win::tam_dung();
                        }
                        ViecNhac::PhatTiep => {
                            // để trình phát kịp mở luồng vào loa mới
                            std::thread::sleep(Duration::from_millis(800));
                            win::phat_tiep();
                        }
                        ViecNhac::Khong => {}
                    }
                }
                // loa không còn bật thì lần sau bật lại được tính là vừa nối
                if !cu.dang_bat || nay.as_ref().is_some_and(|n| n.id != cu.id) {
                    bat_luc.remove(&cu.id);
                }
            }
            truoc = nay;
        }
    });
}

#[cfg(windows)]
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

#[cfg(test)]
mod tests {
    use super::*;

    fn loa(id: &str, bluetooth: bool, dang_bat: bool) -> LoaHienTai {
        LoaHienTai { id: id.into(), bluetooth, dang_bat }
    }

    #[test]
    fn tai_nghe_roi_may_thi_dung_nhac() {
        let t = TuyChon::default();
        // tai nghe vào hộp: Windows chuyển sang loa máy tính
        assert_eq!(xet_doi_loa(&loa("bt", true, true), Some(&loa("loa", false, true)), false, false, t), ViecNhac::TamDung);
        // tai nghe còn là mặc định nhưng không còn bật
        assert_eq!(xet_doi_loa(&loa("bt", true, true), Some(&loa("bt", true, false)), false, false, t), ViecNhac::TamDung);
        assert_eq!(xet_doi_loa(&loa("bt", true, true), None, false, false, t), ViecNhac::TamDung);
        // đổi tay sang loa máy tính trong Windows, tai nghe vẫn nối: để nhạc chạy tiếp
        assert_eq!(xet_doi_loa(&loa("bt", true, true), Some(&loa("loa", false, true)), true, false, t), ViecNhac::Khong);
        let tat = TuyChon { dung_khi_ngat: false, ..t };
        assert_eq!(xet_doi_loa(&loa("bt", true, true), Some(&loa("loa", false, true)), false, false, tat), ViecNhac::Khong);
    }

    #[test]
    fn windows_tu_chuyen_sang_tai_nghe_vua_noi_thi_phat() {
        let t = TuyChon::default();
        assert_eq!(xet_doi_loa(&loa("loa", false, true), Some(&loa("bt", true, true)), true, true, t), ViecNhac::PhatTiep);
        // đổi tay trong Cài đặt Windows sang tai nghe đã nối từ lâu: không tự phát
        assert_eq!(xet_doi_loa(&loa("loa", false, true), Some(&loa("bt", true, true)), true, false, t), ViecNhac::Khong);
        let tat = TuyChon { phat_khi_noi: false, ..t };
        assert_eq!(xet_doi_loa(&loa("loa", false, true), Some(&loa("bt", true, true)), true, true, tat), ViecNhac::Khong);
        // từ loa máy tính sang jack: không làm gì
        assert_eq!(xet_doi_loa(&loa("loa", false, true), Some(&loa("jack", false, true)), true, true, t), ViecNhac::Khong);
    }

    #[test]
    fn tuy_chon_doc_thieu_truong_lay_mac_dinh() {
        let t: TuyChon = serde_json::from_str(r#"{"phatKhiNoi":false}"#).unwrap();
        assert_eq!(t, TuyChon { phat_khi_noi: false, ..TuyChon::default() });
    }
}
