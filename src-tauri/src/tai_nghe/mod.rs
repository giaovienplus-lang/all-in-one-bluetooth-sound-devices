//! Điều khiển tai nghe Bluetooth qua SPP (SoundPEATS, Samsung Galaxy Buds Pro). Cửa duy nhất của module Rust này.

mod dieu_khien;
pub(crate) use dieu_khien::khung_gan_day;
mod eq_luu;
pub mod hang;
#[cfg(windows)]
pub(crate) mod ket_noi;

pub use dieu_khien::{TaiNghe, khoi_dong};
pub use hang::{Ben, KhaNang, Lenh};

use serde::Serialize;

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum KetNoi {
    #[default]
    DangTim,
    KhongThay,
    DangKetNoi,
    DaKetNoi,
    /// Tai nghe đang nối nhưng chưa có bộ điều khiển: chỉ hiện thông tin chung.
    ChungChung,
    Loi,
}

#[derive(Serialize, Clone, Default, Debug, PartialEq, Eq)]
pub struct CheDo {
    pub choi_game: Option<bool>,
    pub noi_hai_may: Option<bool>,
    pub am_thanh_vom: Option<bool>,
    pub bu_am: Option<bool>,
    pub khoa_cam_ung: Option<bool>,
    pub ldac: Option<bool>,
    pub bass_up: Option<bool>,
}

impl CheDo {
    pub fn dat(&mut self, khoa: &str, bat: bool) {
        let o = match khoa {
            "choi_game" => &mut self.choi_game,
            "noi_hai_may" => &mut self.noi_hai_may,
            "am_thanh_vom" => &mut self.am_thanh_vom,
            "bu_am" => &mut self.bu_am,
            "khoa_cam_ung" => &mut self.khoa_cam_ung,
            "ldac" => &mut self.ldac,
            "bass_up" => &mut self.bass_up,
            _ => return,
        };
        *o = Some(bat);
    }
}

/// Đèn của loa theo lần đọc gần nhất.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrangThaiDen {
    pub bat: bool,
    pub do_sang: u8,
    pub hieu_ung: Option<u8>,
}

/// Một thiết bị âm thanh Bluetooth đã ghép với máy.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThongTinThietBi {
    pub ten: String,
    pub dia_chi: String,
    pub dang_noi: bool,
    /// Pin do Windows báo, nếu tai nghe cung cấp.
    pub pin_windows: Option<u8>,
    /// Có bộ điều khiển riêng cho hãng này.
    pub co_bo_dieu_khien: bool,
    pub la_loa: bool,
    /// Lần cuối Windows dùng thiết bị (mili giây từ 1/1/1970).
    pub lan_dung: Option<i64>,
}

/// Đường cong EQ đã áp dụng lần cuối qua app (tai nghe không cho đọc lại).
#[derive(Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct EqDaLuu {
    pub preset: Option<String>,
    pub gains: Option<Vec<i8>>,
}

#[derive(Serialize, Clone, Default, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrangThai {
    pub ket_noi: KetNoi,
    pub ten: Option<String>,
    pub dia_chi: Option<String>,
    pub firmware: Option<String>,
    pub pin_trai: Option<u8>,
    pub pin_phai: Option<u8>,
    pub pin_hop: Option<u8>,
    pub che_do: CheDo,
    pub phim: Vec<(u8, u8)>,
    pub hang: Option<String>,
    pub kha_nang: Option<KhaNang>,
    pub chong_on: Option<u8>,
    /// (chế độ, mức) tai nghe đã báo, xếp theo chế độ.
    pub muc_chong_on: Vec<(u8, u8)>,
    pub eq_preset: Option<u8>,
    pub eq_da_luu: Option<EqDaLuu>,
    pub eq_dang_gui: bool,
    pub den: Option<TrangThaiDen>,
    pub pin_windows: Option<u8>,
    pub thiet_bi: Vec<ThongTinThietBi>,
    pub loi: Option<String>,
}

impl TrangThai {
    /// Chữ gợi ý ở biểu tượng khay.
    pub fn goi_y(&self) -> String {
        if self.ket_noi == KetNoi::ChungChung {
            let ten = self.ten.clone().unwrap_or_else(|| "Tai nghe".into());
            return match self.pin_windows {
                Some(p) => format!("{ten} · {p}%"),
                None => ten,
            };
        }
        if self.ket_noi != KetNoi::DaKetNoi {
            return "Chưa kết nối tai nghe".into();
        }
        let p = |v: Option<u8>| v.map_or("—".to_string(), |x| format!("{x}%"));
        if self.kha_nang.as_ref().is_some_and(|k| k.la_loa) {
            return format!("{} · Pin {}", self.ten.clone().unwrap_or_else(|| "Loa".into()), p(self.pin_trai));
        }
        format!("Trái {} · Phải {} · Hộp {}", p(self.pin_trai), p(self.pin_phai), p(self.pin_hop))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goi_y_khay_cua_loa_chi_co_mot_pin() {
        let mut t = TrangThai { ket_noi: KetNoi::DaKetNoi, ten: Some("soundcore Boom 3i".into()), pin_trai: Some(80), ..Default::default() };
        let kn = hang::nhan_dien("soundcore Boom 3i", 0).unwrap().kha_nang();
        t.kha_nang = Some(kn);
        assert_eq!(t.goi_y(), "soundcore Boom 3i · Pin 80%");
        t.kha_nang = None;
        assert!(t.goi_y().starts_with("Trái 80%"));
    }
}
