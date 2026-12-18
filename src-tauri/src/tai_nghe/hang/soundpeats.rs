//! Bộ điều khiển SoundPEATS: dựng và giải mã khung lệnh SPP. Thuần, không dính Bluetooth.
//!
//! Khung: `FF 04 00 <len> 00 0A <op> <fid> [payload]`, len = số byte payload.
//! Riêng EQ dùng `FF 04 00 0A 00 1D 0E 02 ...`, dựng ở `soundpeats_eq.rs`.
//! Gần như mọi mẫu SoundPEATS dùng chung khung và mã lệnh này (tài liệu PairFree, GPL-3.0, khớp mọi mã đo trên
//! Air6 HS). Mẫu nhận theo mã đầu chuỗi firmware (`S14_...` = Air6 HS); tính năng nào có trả lời GET thì mới hiện.
//! Chỉ mẫu trong `DA_THU` được đổi cài đặt, EQ hiện chỉ có dữ liệu của Air6 HS.

use std::collections::HashSet;

use super::{BenPin, Ben, BoDieuKhien, CongTac, KhaNang, KieuEq, KieuTim, Lenh, PhimNang, SuKien, UUID_SPP, lua_chon, soundpeats_eq};

pub const OP_GUI: u8 = 0x03;
pub const OP_TRA: u8 = 0x83;
const DAU_KHUNG: usize = 8;

/// Mã GET được phép gửi.
pub const GET_CHO_PHEP: [u8; 13] = [0x0E, 0x14, 0x57, 0x31, 0x12, 0x38, 0x0C, 0x10, 0x06, 0x07, 0x23, 0x09, 0xAA];
/// Mã SET được phép gửi. Không bao giờ có 0x05 (khôi phục gốc), 0x16 (khởi động lại), OTA. EQ có đường riêng.
pub const SET_CHO_PHEP: [u8; 11] = [0x0F, 0x15, 0x58, 0x32, 0x13, 0x39, 0x0D, 0x11, 0xAB, 0x3A, 0x3B];

pub const FID_FIRMWARE: u8 = 0x09;
pub const FID_PIN_TRAI: u8 = 0x06;
pub const FID_PIN_PHAI: u8 = 0x07;
pub const FID_PIN_HOP: u8 = 0x23;
pub const FID_PHIM_GET: u8 = 0xAA;
pub const FID_PHIM_SET: u8 = 0xAB;
pub const FID_TIM_TRAI: u8 = 0x3A;
pub const FID_TIM_PHAI: u8 = 0x3B;
/// Chống ồn: 0 tắt, 1 chống ồn, 2 xuyên âm (3 thích ứng, 4 nhẹ ở vài mẫu).
pub const FID_CHONG_ON_GET: u8 = 0x10;
pub const FID_CHONG_ON_SET: u8 = 0x11;

/// Mã mẫu (đầu chuỗi firmware) đã thử thật với app, được đổi cài đặt.
const DA_THU: [&str; 1] = ["S14"];
/// Mã mẫu có dữ liệu EQ (`du-lieu/eq-s14.json`).
const CO_EQ: [&str; 1] = ["S14"];

/// Khóa công tắc dùng giữa Rust và React: (khóa, GET, SET).
pub const CHE_DO: [(&str, u8, u8); 7] = [
    ("choi_game", 0x0E, 0x0F),
    ("noi_hai_may", 0x14, 0x15),
    ("am_thanh_vom", 0x57, 0x58),
    ("bu_am", 0x31, 0x32),
    ("khoa_cam_ung", 0x12, 0x13),
    ("ldac", 0x38, 0x39),
    ("cam_bien_deo", 0x0C, 0x0D),
];

pub fn get_cua_che_do(khoa: &str) -> Option<u8> {
    CHE_DO.iter().find(|c| c.0 == khoa).map(|c| c.1)
}

pub fn khoa_cua_get(fid: u8) -> Option<&'static str> {
    CHE_DO.iter().find(|c| c.1 == fid).map(|c| c.0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Khung {
    pub op: u8,
    pub fid: u8,
    pub payload: Vec<u8>,
}

/// Điểm duy nhất dựng khung gửi đi; từ chối mọi mã ngoài danh sách trắng.
fn dung_khung(fid: u8, payload: &[u8], la_set: bool) -> Result<Vec<u8>, String> {
    let ds: &[u8] = if la_set { &SET_CHO_PHEP } else { &GET_CHO_PHEP };
    if !ds.contains(&fid) {
        return Err(format!("Lệnh {fid:02X} không nằm trong danh sách cho phép."));
    }
    if payload.len() > 0xFF {
        return Err("Dữ liệu lệnh quá dài.".into());
    }
    let mut v = vec![0xFF, 0x04, 0x00, payload.len() as u8, 0x00, 0x0A, OP_GUI, fid];
    v.extend_from_slice(payload);
    Ok(v)
}

pub fn khung_get(fid: u8) -> Result<Vec<u8>, String> {
    dung_khung(fid, &[], false)
}

pub fn khung_che_do(khoa: &str, bat: bool) -> Result<Vec<u8>, String> {
    let set = CHE_DO
        .iter()
        .find(|c| c.0 == khoa)
        .map(|c| c.2)
        .ok_or_else(|| format!("Không có chế độ \"{khoa}\"."))?;
    dung_khung(set, &[bat as u8], true)
}

pub fn khung_phim(cu_chi: u8, hanh_dong: u8) -> Result<Vec<u8>, String> {
    if !(1..=8).contains(&cu_chi) {
        return Err("Cử chỉ phải từ 1 đến 8.".into());
    }
    if hanh_dong > 8 {
        return Err("Hành động phải từ 0 đến 8.".into());
    }
    dung_khung(FID_PHIM_SET, &[cu_chi, hanh_dong], true)
}

pub fn khung_chong_on(m: u8) -> Result<Vec<u8>, String> {
    if m > 2 {
        return Err("Chế độ chống ồn không hợp lệ.".into());
    }
    dung_khung(FID_CHONG_ON_SET, &[m], true)
}

/// "S14_20250815_v0.4.3" → "S14"; "AIR4PRO-BS588R2E_0.1.4" → "AIR4PRO-BS588R2E".
pub fn ma_mau(firmware: &str) -> String {
    firmware.split('_').next().unwrap_or("").trim().to_uppercase()
}

pub fn khung_tim(phai: bool, bat: bool) -> Result<Vec<u8>, String> {
    let fid = if phai { FID_TIM_PHAI } else { FID_TIM_TRAI };
    dung_khung(fid, &[bat as u8], true)
}

/// Gom byte nhận được thành khung; chịu được khung đứt đoạn, dính liền, rác xen giữa.
#[derive(Default)]
pub struct TachKhung {
    dem: Vec<u8>,
}

impl TachKhung {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn day(&mut self, byte: &[u8]) -> Vec<Khung> {
        self.dem.extend_from_slice(byte);
        let mut ra = Vec::new();
        loop {
            // bỏ rác cho tới chỗ đầu khung
            // Air6 HS trả byte phiên bản 04, tài liệu PairFree ghi một số mẫu trả 03
            match self.dem.windows(3).position(|w| w[0] == 0xFF && (w[1] == 0x03 || w[1] == 0x04) && w[2] == 0x00) {
                Some(0) => {}
                Some(i) => {
                    self.dem.drain(..i);
                }
                None => {
                    // giữ lại tối đa 2 byte cuối phòng đầu khung bị cắt đôi
                    let giu = self.dem.len().min(2);
                    let bo = self.dem.len() - giu;
                    self.dem.drain(..bo);
                    break;
                }
            }
            if self.dem.len() < DAU_KHUNG {
                break;
            }
            let tong = DAU_KHUNG + self.dem[3] as usize;
            if self.dem.len() < tong {
                break;
            }
            let k: Vec<u8> = self.dem.drain(..tong).collect();
            if k[4] == 0x00 && k[5] == 0x0A {
                ra.push(Khung { op: k[6], fid: k[7], payload: k[8..].to_vec() });
            }
        }
        ra
    }
}

fn pin(v: u8) -> Option<u8> {
    if v <= 100 { Some(v) } else { None }
}

pub fn giai_ma(k: &Khung) -> Option<SuKien> {
    if k.op != OP_TRA {
        return None;
    }
    let p = &k.payload;
    match k.fid {
        FID_FIRMWARE => {
            let p = if p.first() == Some(&0) { &p[1..] } else { &p[..] };
            let s: String = p
                .iter()
                .take_while(|b| **b != 0)
                .filter(|b| (32..127).contains(*b))
                .map(|b| *b as char)
                .collect();
            if s.is_empty() { None } else { Some(SuKien::Firmware(s)) }
        }
        FID_PIN_TRAI | FID_PIN_PHAI | FID_PIN_HOP => {
            if p.len() == 2 && p[0] == 0 {
                let ben = match k.fid {
                    FID_PIN_TRAI => BenPin::Trai,
                    FID_PIN_PHAI => BenPin::Phai,
                    _ => BenPin::Hop,
                };
                Some(SuKien::Pin { ben, phan_tram: pin(p[1]) })
            } else {
                None
            }
        }
        FID_CHONG_ON_GET if p.len() >= 2 && p[0] == 0 => Some(SuKien::ChongOn(p[1])),
        FID_PHIM_GET => {
            // 16 byte = 8 cặp không có byte trạng thái; độ dài lẻ thì byte đầu là trạng thái
            let d = if p.len() % 2 == 1 { &p[1..] } else { &p[..] };
            if d.is_empty() {
                return None;
            }
            Some(SuKien::Phim(d.chunks_exact(2).map(|c| (c[0], c[1])).collect()))
        }
        f => {
            let khoa = khoa_cua_get(f)?;
            // âm thanh vòm khi bật trả thêm byte chế độ: 83 57 00 01 01
            if p.len() >= 2 && p[0] == 0 && p[1] <= 1 {
                Some(SuKien::CheDo { khoa, bat: p[1] == 1 })
            } else {
                None
            }
        }
    }
}

pub fn nhan_dien(ten: &str) -> bool {
    ten.to_uppercase().starts_with("SOUNDPEATS")
}

pub struct SoundPeats {
    tach: TachKhung,
    /// Mã mẫu, biết sau khi đọc firmware.
    ma: Option<String>,
    /// Các mã GET tai nghe đã trả lời: chỉ hiện tính năng có trong này.
    co: HashSet<u8>,
}

impl SoundPeats {
    pub fn new() -> Self {
        SoundPeats { tach: TachKhung::new(), ma: None, co: HashSet::new() }
    }

    fn la(&self, ds: &[&str]) -> bool {
        self.ma.as_deref().is_some_and(|m| ds.contains(&m))
    }
}

fn cong_tac(khoa: &str, tieu_de: &str, phu: &str, bieu_tuong: &str, mau: &str, canh_bao: Option<&str>, canh_bao_tat: Option<&str>) -> CongTac {
    CongTac {
        khoa: khoa.into(),
        tieu_de: tieu_de.into(),
        phu: phu.into(),
        bieu_tuong: bieu_tuong.into(),
        mau: mau.into(),
        canh_bao: canh_bao.map(Into::into),
        canh_bao_tat: canh_bao_tat.map(Into::into),
    }
}

impl BoDieuKhien for SoundPeats {
    fn ten_hang(&self) -> &'static str {
        "SoundPEATS"
    }

    fn uuid(&self) -> u128 {
        UUID_SPP
    }

    fn get_ban_dau(&self) -> Vec<Vec<u8>> {
        [FID_FIRMWARE, FID_PIN_TRAI, FID_PIN_PHAI, FID_PIN_HOP]
            .into_iter()
            .chain(CHE_DO.iter().map(|c| c.1))
            .chain([FID_CHONG_ON_GET, FID_PHIM_GET])
            .map(|f| khung_get(f).unwrap())
            .collect()
    }

    fn get_pin(&self) -> Vec<Vec<u8>> {
        [FID_PIN_TRAI, FID_PIN_PHAI, FID_PIN_HOP].into_iter().map(|f| khung_get(f).unwrap()).collect()
    }

    fn tach(&mut self, byte: &[u8]) -> Vec<SuKien> {
        let mut ra = Vec::new();
        for k in self.tach.day(byte) {
            let Some(sk) = giai_ma(&k) else { continue };
            self.co.insert(k.fid);
            if let SuKien::Firmware(f) = &sk {
                self.ma = Some(ma_mau(f));
            }
            ra.push(sk);
        }
        ra
    }

    /// Chỉ đổi cài đặt khi đã đọc firmware và mẫu nằm trong danh sách đã thử.
    fn cho_ghi(&self) -> bool {
        self.la(&DA_THU)
    }

    fn dung_lenh(&self, lenh: &Lenh) -> Result<Vec<Vec<u8>>, String> {
        match lenh {
            Lenh::CheDo(k, b) => Ok(vec![khung_che_do(k, *b)?]),
            Lenh::ChongOn(m) => Ok(vec![khung_chong_on(*m)?]),
            Lenh::Phim(c, h) => Ok(vec![khung_phim(*c, *h)?]),
            Lenh::Tim { ben: Ben::Trai, bat } => Ok(vec![khung_tim(false, *bat)?]),
            Lenh::Tim { ben: Ben::Phai, bat } => Ok(vec![khung_tim(true, *bat)?]),
            Lenh::Tim { ben: Ben::Hai, .. } => Err("Tai nghe này chỉ kêu từng bên một.".into()),
            Lenh::EqTuyChinh { preset, gains } => soundpeats_eq::khung_eq(preset.as_deref(), gains.as_deref()),
            _ => Err("Tai nghe này không hỗ trợ lệnh đó.".into()),
        }
    }

    fn doc_lai(&self, lenh: &Lenh) -> Vec<Vec<u8>> {
        match lenh {
            Lenh::CheDo(k, _) => get_cua_che_do(k).and_then(|f| khung_get(f).ok()).into_iter().collect(),
            Lenh::Phim(..) => vec![khung_get(FID_PHIM_GET).unwrap()],
            Lenh::ChongOn(_) => vec![khung_get(FID_CHONG_ON_GET).unwrap()],
            _ => Vec::new(),
        }
    }

    fn kha_nang(&self) -> KhaNang {
        let tat_ca = vec![
            cong_tac("choi_game", "Chế độ chơi game", "Giảm độ trễ, sẽ tắt âm thanh vòm.", "gamepad", "indigo", None, None),
            cong_tac(
                "noi_hai_may",
                "Nối cùng lúc 2 máy",
                "Điện thoại và máy tính cùng lúc.",
                "may",
                "blue",
                Some("LDAC sẽ tự tắt. Tai nghe ngắt kết nối vài giây rồi tự nối lại."),
                Some("LDAC sẽ tự bật. Tai nghe sẽ chỉ giữ một máy và có thể ngắt hẳn khỏi máy tính này. Khi đó mở Cài đặt Bluetooth của Windows và bấm Kết nối."),
            ),
            cong_tac("am_thanh_vom", "Âm thanh vòm", "Tiếng nghe rộng, có không gian.", "vom", "purple", None, None),
            cong_tac("bu_am", "Tự bù âm theo âm lượng", "Nghe nhỏ vẫn đủ trầm, đủ cao.", "loa", "teal", None, None),
            cong_tac("khoa_cam_ung", "Khóa cảm ứng", "Chạm vào tai nghe không làm gì.", "khoa", "gray", None, None),
            cong_tac(
                "ldac",
                "Âm thanh LDAC",
                "Chất lượng cao, chỉ với Android.",
                "song",
                "orange",
                Some("Nối cùng lúc 2 máy sẽ tự tắt. Tai nghe ngắt kết nối vài giây rồi tự nối lại."),
                Some("Nối cùng lúc 2 máy sẽ tự bật. Tai nghe ngắt kết nối vài giây rồi tự nối lại."),
            ),
            cong_tac("cam_bien_deo", "Tự dừng khi tháo tai nghe", "Tháo tai nghe ra thì nhạc tự dừng.", "taiNghe", "green", None, None),
        ];
        // chỉ hiện công tắc tai nghe đã trả lời: mẫu nào thiếu tính năng thì không có nút đó
        let cong_tac = tat_ca.into_iter().filter(|c| get_cua_che_do(&c.khoa).is_some_and(|g| self.co.contains(&g))).collect();
        let co_chong_on = self.co.contains(&FID_CHONG_ON_GET);
        let da_thu = self.la(&DA_THU);
        let mut hanh_dong = vec![
            (0, "Mặc định"),
            (1, "Tăng âm lượng"),
            (2, "Giảm âm lượng"),
            (3, "Phát / dừng nhạc"),
            (4, "Bật / tắt chế độ chơi game"),
            (5, "Bài trước"),
            (6, "Bài sau"),
            (8, "Trợ lý giọng nói"),
        ];
        if co_chong_on {
            hanh_dong.insert(7, (7, "Đổi chế độ chống ồn"));
        }
        KhaNang {
            hang: "SoundPEATS".into(),
            cong_tac,
            chong_on: if co_chong_on { lua_chon(&[(0, "Tắt"), (1, "Chống ồn"), (2, "Xuyên âm")]) } else { Vec::new() },
            muc_chong_on: Vec::new(),
            eq: if self.la(&CO_EQ) {
                KieuEq::TuyChinh {
                    bands: soundpeats_eq::bands_nguoi_dung(),
                    min: -(soundpeats_eq::GAIN_NGUOI_DUNG as i8),
                    max: soundpeats_eq::GAIN_NGUOI_DUNG as i8,
                    preset: soundpeats_eq::preset_hien_thi(),
                }
            } else {
                KieuEq::Khong
            },
            phim: (da_thu && self.co.contains(&FID_PHIM_GET)).then(|| PhimNang {
                cu_chi: lua_chon(&[
                    (1, "Chạm 1 lần, tai trái"),
                    (2, "Chạm 1 lần, tai phải"),
                    (3, "Chạm 2 lần, tai trái"),
                    (4, "Chạm 2 lần, tai phải"),
                    (5, "Chạm 3 lần, tai trái"),
                    (6, "Chạm 3 lần, tai phải"),
                    (7, "Giữ, tai trái"),
                    (8, "Giữ, tai phải"),
                ]),
                hanh_dong: lua_chon(&hanh_dong),
            }),
            tim: if da_thu { KieuTim::MoiBen } else { KieuTim::Khong },
            co_pin_hop: true,
            mot_pin: false,
            // chưa đọc được firmware thì chưa kết luận (giao diện chưa có nút nào vì chưa có trả lời)
            chi_doc: self.ma.is_some() && !da_thu,
            la_loa: false,
            den: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn am_thanh_vom_bat_co_byte_che_do() {
        let ks = TachKhung::new().day(&hex("FF 04 00 03 00 0A 83 57 00 01 01"));
        assert_eq!(giai_ma(&ks[0]), Some(SuKien::CheDo { khoa: "am_thanh_vom", bat: true }));
    }

    fn hex(s: &str) -> Vec<u8> {
        s.split_whitespace().map(|x| u8::from_str_radix(x, 16).unwrap()).collect()
    }

    #[test]
    fn dung_khung_get_va_set() {
        assert_eq!(khung_get(0x09).unwrap(), hex("FF 04 00 00 00 0A 03 09"));
        assert_eq!(khung_che_do("choi_game", true).unwrap(), hex("FF 04 00 01 00 0A 03 0F 01"));
        assert_eq!(khung_che_do("choi_game", false).unwrap(), hex("FF 04 00 01 00 0A 03 0F 00"));
        assert_eq!(khung_phim(3, 5).unwrap(), hex("FF 04 00 02 00 0A 03 AB 03 05"));
        assert_eq!(khung_tim(false, true).unwrap(), hex("FF 04 00 01 00 0A 03 3A 01"));
        assert_eq!(khung_tim(true, false).unwrap(), hex("FF 04 00 01 00 0A 03 3B 00"));
    }

    #[test]
    fn danh_sach_trang_tu_choi_lenh_nguy_hiem() {
        for fid in [0x05u8, 0x16, 0x1D, 0x00, 0x24, 0x20, 0x19] {
            assert!(dung_khung(fid, &[], true).is_err(), "SET {fid:02X}");
            assert!(dung_khung(fid, &[], false).is_err(), "GET {fid:02X}");
        }
        // SET không được dùng mã GET và ngược lại
        assert!(dung_khung(0x0E, &[1], true).is_err());
        assert!(dung_khung(0x0F, &[], false).is_err());
        assert!(khung_che_do("khoi_phuc_goc", true).is_err());
        assert!(khung_phim(0, 1).is_err());
        assert!(khung_phim(9, 1).is_err());
        assert!(khung_phim(1, 9).is_err());
    }

    #[test]
    fn tach_khung_dinh_lien_va_dut_doan() {
        let mut t = TachKhung::new();
        let a = hex("FF 04 00 02 00 0A 83 06 00 64");
        let b = hex("FF 04 00 02 00 0A 83 23 00 35");
        let mut luong = a.clone();
        luong.extend(&b);
        let ks = t.day(&luong);
        assert_eq!(ks.len(), 2);
        assert_eq!(giai_ma(&ks[0]), Some(SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(100) }));
        assert_eq!(giai_ma(&ks[1]), Some(SuKien::Pin { ben: BenPin::Hop, phan_tram: Some(53) }));

        // đứt giữa chừng, kể cả cắt ngay trong đầu khung
        let mut t = TachKhung::new();
        assert!(t.day(&a[..2]).is_empty());
        assert!(t.day(&a[2..6]).is_empty());
        assert!(t.day(&a[6..9]).is_empty());
        let ks = t.day(&a[9..]);
        assert_eq!(ks.len(), 1);
        assert_eq!(ks[0].fid, 0x06);
    }

    #[test]
    fn tach_khung_bo_rac() {
        let mut t = TachKhung::new();
        let mut luong = hex("12 34 FF 00 FF");
        luong.extend(hex("FF 04 00 02 00 0A 83 57 00 00"));
        let ks = t.day(&luong);
        assert_eq!(ks.len(), 1);
        assert_eq!(giai_ma(&ks[0]), Some(SuKien::CheDo { khoa: "am_thanh_vom", bat: false }));
    }

    #[test]
    fn firmware_co_va_khong_co_byte_00_dau() {
        let mut co = hex("FF 04 00 13 00 0A 83 09");
        co.extend(b"S14_20250815_v0.4.3");
        let ks = TachKhung::new().day(&co);
        assert_eq!(giai_ma(&ks[0]), Some(SuKien::Firmware("S14_20250815_v0.4.3".into())));

        let mut co00 = hex("FF 04 00 14 00 0A 83 09 00");
        co00.extend(b"S14_20250815_v0.4.3");
        let ks = TachKhung::new().day(&co00);
        assert_eq!(giai_ma(&ks[0]), Some(SuKien::Firmware("S14_20250815_v0.4.3".into())));
    }

    #[test]
    fn phim_do_dai_chan_khong_co_byte_trang_thai() {
        let ks = TachKhung::new().day(&hex(
            "FF 04 00 10 00 0A 83 AA 01 00 02 00 03 00 04 00 05 00 06 00 07 00 08 00",
        ));
        match giai_ma(&ks[0]) {
            Some(SuKien::Phim(v)) => {
                assert_eq!(v.len(), 8);
                assert_eq!(v[0], (1, 0));
                assert_eq!(v[7], (8, 0));
            }
            x => panic!("{x:?}"),
        }
        // độ dài lẻ: byte đầu là trạng thái
        let ks = TachKhung::new().day(&hex("FF 04 00 05 00 0A 83 AA 00 01 03 02 05"));
        assert_eq!(giai_ma(&ks[0]), Some(SuKien::Phim(vec![(1, 3), (2, 5)])));
    }

    #[test]
    fn pin_ff_la_khong_doc_duoc() {
        let ks = TachKhung::new().day(&hex("FF 04 00 02 00 0A 83 07 00 FF"));
        assert_eq!(giai_ma(&ks[0]), Some(SuKien::Pin { ben: BenPin::Phai, phan_tram: None }));
    }

    #[test]
    fn che_do_doc_lai_va_khung_khong_lien_quan() {
        let ks = TachKhung::new().day(&hex("FF 04 00 02 00 0A 83 31 00 01"));
        assert_eq!(giai_ma(&ks[0]), Some(SuKien::CheDo { khoa: "bu_am", bat: true }));
        // 83 27 (chưa rõ nghĩa) bị bỏ qua
        let ks = TachKhung::new().day(&hex("FF 04 00 02 00 0A 83 27 00 00"));
        assert_eq!(giai_ma(&ks[0]), None);
    }

    fn khung_tra(fid: u8, payload: &str) -> Vec<u8> {
        let p = hex(payload);
        let mut v = hex("FF 04 00 00 00 0A 83");
        v[3] = p.len() as u8;
        v.push(fid);
        v.extend(p);
        v
    }

    #[test]
    fn nhan_mau_theo_firmware() {
        assert_eq!(ma_mau("S14_20250815_v0.4.3"), "S14");
        assert_eq!(ma_mau("AIR4PRO-BS588R2E_0.1.4"), "AIR4PRO-BS588R2E");
        assert_eq!(ma_mau("s22_0.7.5"), "S22");
    }

    #[test]
    fn air6_hs_du_tinh_nang_mau_la_chi_doc() {
        let mut fw = hex("FF 04 00 13 00 0A 83 09");
        fw.extend(b"S14_20250815_v0.4.3");
        let mut b = SoundPeats::new();
        // chưa có trả lời: chưa có nút nào, chưa kết luận chỉ đọc nhưng cũng chưa cho ghi
        assert!(b.kha_nang().cong_tac.is_empty());
        assert!(!b.kha_nang().chi_doc);
        assert!(!b.cho_ghi());
        b.tach(&fw);
        b.tach(&khung_tra(0x0E, "00 00"));
        b.tach(&khung_tra(0x38, "00 01"));
        let k = b.kha_nang();
        assert!(!k.chi_doc && b.cho_ghi());
        assert_eq!(k.cong_tac.iter().map(|c| c.khoa.as_str()).collect::<Vec<_>>(), ["choi_game", "ldac"]);
        assert!(matches!(k.eq, KieuEq::TuyChinh { .. }));
        assert!(k.chong_on.is_empty());

        // mẫu khác (C30): chỉ đọc, có chống ồn, không EQ, không tìm tai nghe
        let mut fw = hex("FF 04 00 11 00 0A 83 09");
        fw.extend(b"S22_20250101_V0.7.5");
        let mut c = SoundPeats::new();
        c.tach(&fw);
        let ks = c.tach(&khung_tra(0x10, "00 01"));
        assert_eq!(ks, vec![SuKien::ChongOn(1)]);
        let k = c.kha_nang();
        assert!(k.chi_doc && !c.cho_ghi());
        assert_eq!(k.chong_on.len(), 3);
        assert!(matches!(k.eq, KieuEq::Khong));
        assert_eq!(k.tim, KieuTim::Khong);
        assert!(k.phim.is_none());
    }

    #[test]
    fn chong_on_va_cam_bien_deo() {
        assert_eq!(khung_chong_on(2).unwrap(), hex("FF 04 00 01 00 0A 03 11 02"));
        assert!(khung_chong_on(3).is_err());
        assert_eq!(khung_che_do("cam_bien_deo", true).unwrap(), hex("FF 04 00 01 00 0A 03 0D 01"));
        let ks = TachKhung::new().day(&khung_tra(0x0C, "00 01"));
        assert_eq!(giai_ma(&ks[0]), Some(SuKien::CheDo { khoa: "cam_bien_deo", bat: true }));
    }
}
