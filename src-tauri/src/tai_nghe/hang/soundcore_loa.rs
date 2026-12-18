//! Bộ điều khiển loa Soundcore (Anker): Boom 3i (D5100), Boom Go 3i (D5103), Motion+ (A3116).
//! Khung `08 EE` chung với tai nghe (`soundcore_khung.rs`). Giao thức lấy từ OpenSCQ30 (GPL-3.0, issue #315 và nhánh
//! fork `icdmkg2/OpenSCQ30:codex/boom3i-d5100`, `a3116.rs`), chỉ dùng thông tin giao thức. Chi tiết: `thiet-ke/NGHIEN-CUU-LOA-VN.md`.
//!
//! Chỉ Boom 3i có lệnh ghi (BassUp, EQ 4 kiểu, đèn bật/tắt, độ sáng, hiệu ứng): đã thử trên loa thật 18/12/2026,
//! loa xác nhận từng lệnh và app đọc lại khớp (`DA_THU_GHI`). Các mẫu còn lại chỉ đọc.
//! **Không có trong danh sách trắng và không bao giờ thêm:** báo động khẩn cấp, Buzz Clean, cập nhật firmware, khôi phục gốc.

use super::soundcore_khung::{Goi, LENH_TRANG_THAI, TachGoi, UUID_RIENG_DAU, dung};
use super::{BenPin, BoDieuKhien, CHUA_THU, CongTac, KhaNang, KhaNangDen, KieuEq, KieuTim, Lenh, SuKien, UUID_SPP, lua_chon};

/// Mẫu loa đã có người thử ghi lệnh thật với app này. Thêm mẫu vào đây sau khi thử xong trên loa thật.
const DA_THU_GHI: [MauLoa; 1] = [MauLoa::Boom3i];

const UUID_D5100: u128 = 0x0cf12d31_fac3_4553_bd80_d6832e7d5100;
const UUID_C5100: u128 = 0x0cf12d31_fac3_4553_bd80_d6832e7c5100;
const UUID_D5103: u128 = 0x0cf12d31_fac3_4553_bd80_d6832e7d5103;
const UUID_A3116: u128 = 0x0cf12d31_fac3_4553_bd80_d6832e7b3116;

const LENH_BASS_UP: [u8; 2] = [0x02, 0x84];
const LENH_EQ: [u8; 2] = [0x02, 0x88];
const LENH_DEN_SANG: [u8; 2] = [0x0E, 0x05];
const LENH_DEN_HIEU_UNG: [u8; 2] = [0x0E, 0x07];
const LENH_DEN_BAT: [u8; 2] = [0x0E, 0x08];

/// Vị trí trong câu trả lời trạng thái (D5100, D5103): tính từ byte đầu phần dữ liệu.
const VT_PIN: usize = 1;
const VT_FIRMWARE: std::ops::Range<usize> = 7..12;
const VT_BASS_UP: usize = 29;
const VT_EQ: usize = 35;
const VT_DEN_HIEU_UNG: usize = 67;
const VT_DEN_SANG: usize = 68;
const VT_DEN_BAT: usize = 69;
/// Từ đây là các khối "mã hiệu ứng, số màu, 3 byte mỗi màu" của 10 hiệu ứng đèn.
const VT_KHOI_DEN: usize = 70;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MauLoa {
    /// Soundcore Boom 3i
    Boom3i,
    /// Soundcore Boom Go 3i
    BoomGo3i,
    /// Soundcore Motion+
    MotionPlus,
}

/// Tên dài trước để "boom go 3i" không lọt vào "boom 3i".
const TEN_MAU: [(&str, MauLoa); 3] = [("boom go 3i", MauLoa::BoomGo3i), ("boom 3i", MauLoa::Boom3i), ("motion+", MauLoa::MotionPlus)];

pub fn nhan_dien(ten: &str) -> Option<MauLoa> {
    let t = ten.to_lowercase();
    if !t.contains("soundcore") {
        return None;
    }
    TEN_MAU.iter().find(|(k, _)| t.contains(k)).map(|(_, m)| *m)
}

impl MauLoa {
    fn co_tong(self) -> bool {
        self != MauLoa::MotionPlus
    }

    fn uuid_chinh(self) -> u128 {
        match self {
            MauLoa::Boom3i => UUID_D5100,
            MauLoa::BoomGo3i => UUID_D5103,
            MauLoa::MotionPlus => UUID_A3116,
        }
    }

    /// Pin báo 0–5 bậc (Boom 3i, Motion+) hay thẳng phần trăm (Boom Go 3i).
    fn phan_tram_pin(self, v: u8) -> Option<u8> {
        match self {
            MauLoa::BoomGo3i => (v <= 100).then_some(v),
            _ => (v <= 5).then_some(v * 20),
        }
    }

    fn vi_tri_firmware(self) -> std::ops::Range<usize> {
        if self == MauLoa::MotionPlus { 5..10 } else { VT_FIRMWARE }
    }

    /// Có bảng đọc BassUp, EQ, đèn trong câu trả lời trạng thái (Boom 3i, Boom Go 3i).
    fn co_cai_dat(self) -> bool {
        self != MauLoa::MotionPlus
    }
}

/// Bốn kiểu EQ của loa (id đọc từ trạng thái = id gửi). Mỗi body là 30 byte: id, 01, FF, rồi 9 dải (gain, 07/05/06/01, 0A).
const EQ_KIEU: [(u8, &str, [u8; 30]); 4] = [
    (
        0,
        "Tăng âm cao",
        [
            0x00, 0x01, 0xff, 0x8c, 0x07, 0x0a, 0x6e, 0x05, 0x0a, 0x82, 0x07, 0x0a, 0x78, 0x07, 0x0a, 0x82, 0x07, 0x0a, 0x6e, 0x07, 0x0a, 0x82,
            0x07, 0x0a, 0x87, 0x06, 0x0a, 0x87, 0x01, 0x0a,
        ],
    ),
    (
        1,
        "Giọng nói",
        [
            0x01, 0x01, 0xff, 0x3c, 0x07, 0x0a, 0x5a, 0x05, 0x0a, 0x6e, 0x07, 0x0a, 0x7d, 0x07, 0x0a, 0x82, 0x07, 0x0a, 0x87, 0x07, 0x0a, 0x96,
            0x07, 0x0a, 0x96, 0x06, 0x0a, 0x96, 0x01, 0x0a,
        ],
    ),
    (
        2,
        "Cân bằng",
        [
            0x02, 0x01, 0xff, 0x3c, 0x07, 0x0a, 0x6e, 0x05, 0x0a, 0x78, 0x07, 0x0a, 0x82, 0x07, 0x0a, 0x82, 0x07, 0x0a, 0x80, 0x07, 0x0a, 0x78,
            0x07, 0x0a, 0x5a, 0x06, 0x0a, 0x32, 0x01, 0x0a,
        ],
    ),
    (
        3,
        "Mặc định Soundcore",
        [
            0x03, 0x01, 0xff, 0x46, 0x07, 0x0a, 0x46, 0x05, 0x0a, 0x5f, 0x07, 0x0a, 0x64, 0x07, 0x0a, 0x64, 0x07, 0x0a, 0x64, 0x07, 0x0a, 0x5a,
            0x07, 0x0a, 0x64, 0x06, 0x0a, 0x50, 0x01, 0x0a,
        ],
    ),
];

/// Mười hiệu ứng đèn: mã trong câu trả lời trạng thái và lệnh `0E 07` (body của hiệu ứng lấy từ chính loa).
const HIEU_UNG_DEN: [(u8, &str); 10] = [
    (0, "Đêm neon"),
    (1, "Dạo bước lãng mạn"),
    (2, "Vũ điệu hưng phấn"),
    (3, "Kết hợp"),
    (4, "Vòng màu"),
    (5, "Ấm cúng"),
    (6, "Trời sao"),
    (7, "Năng lượng"),
    (8, "Thư thả"),
    (9, "Lửa trại"),
];

/// Tách các khối hiệu ứng đèn trong câu trả lời trạng thái; dừng ở khối lạ hoặc bị cắt.
fn khoi_hieu_ung(d: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let mut ra = Vec::new();
    let mut i = VT_KHOI_DEN;
    while i + 1 < d.len() {
        let ma = d[i];
        if !HIEU_UNG_DEN.iter().any(|(m, _)| *m == ma) {
            break;
        }
        let dai = 2 + usize::from(d[i + 1]) * 3;
        let Some(khoi) = d.get(i..i + dai) else { break };
        ra.push((ma, khoi.to_vec()));
        i += dai;
    }
    ra
}

/// Giải mã câu trả lời trạng thái `01 01`.
pub fn giai_ma(m: MauLoa, d: &[u8]) -> Vec<SuKien> {
    let mut ra = Vec::new();
    if let Some(p) = d.get(VT_PIN).and_then(|v| m.phan_tram_pin(*v)) {
        ra.push(SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(p) });
    }
    if let Some(fw) = d.get(m.vi_tri_firmware()) {
        let s: String = fw.iter().filter(|b| b.is_ascii_graphic()).map(|b| *b as char).collect();
        if !s.is_empty() {
            ra.push(SuKien::Firmware(s));
        }
    }
    if !m.co_cai_dat() {
        return ra;
    }
    if let Some(v) = d.get(VT_BASS_UP).filter(|v| **v <= 1) {
        ra.push(SuKien::CheDo { khoa: "bass_up", bat: *v == 1 });
    }
    // 0xFE: EQ tự chỉnh (đặt từ app hãng): không trùng kiểu nào, giao diện bỏ chọn nhưng vẫn cho đổi
    if let Some(id) = d.get(VT_EQ).filter(|id| **id == 0xFE || EQ_KIEU.iter().any(|k| k.0 == **id)) {
        ra.push(SuKien::EqPreset(*id));
    }
    if let (Some(bat), Some(sang)) = (d.get(VT_DEN_BAT), d.get(VT_DEN_SANG)) {
        let hieu_ung = d.get(VT_DEN_HIEU_UNG).copied().filter(|h| HIEU_UNG_DEN.iter().any(|(m, _)| m == h));
        ra.push(SuKien::Den { bat: *bat != 0, do_sang: (*sang).min(100), hieu_ung });
    }
    ra
}

pub struct SoundcoreLoa {
    mau: MauLoa,
    tach: TachGoi,
    /// Câu trả lời trạng thái gần nhất, để lấy body các hiệu ứng đèn khi đổi hiệu ứng.
    trang_thai: Vec<u8>,
}

impl SoundcoreLoa {
    pub fn new(mau: MauLoa) -> Self {
        let tach = if mau.co_tong() { TachGoi::default() } else { TachGoi::khong_tong() };
        SoundcoreLoa { mau, tach, trang_thai: Vec::new() }
    }

    /// Loa này đã được phép ghi lệnh chưa.
    fn duoc_ghi(&self) -> bool {
        DA_THU_GHI.contains(&self.mau)
    }

    fn khung(&self, lenh: [u8; 2], du_lieu: &[u8]) -> Vec<u8> {
        dung(lenh, du_lieu, self.mau.co_tong())
    }

    /// Phân lệnh thành (mã lệnh, dữ liệu) nếu body đã biết trước, `None` nếu phải lấy từ trạng thái loa (hiệu ứng đèn).
    /// Chưa kiểm khóa ghi: gọi qua `kiem` hoặc `dung_lenh`.
    fn phan_lenh(&self, l: &Lenh) -> Result<Option<([u8; 2], Vec<u8>)>, String> {
        match l {
            Lenh::CheDo(k, b) if k == "bass_up" => Ok(Some((LENH_BASS_UP, vec![u8::from(*b)]))),
            Lenh::EqPreset(id) => EQ_KIEU
                .iter()
                .find(|k| k.0 == *id)
                .map(|k| Some((LENH_EQ, k.2.to_vec())))
                .ok_or_else(|| "Kiểu EQ này loa không có.".to_string()),
            Lenh::DenBat(b) => Ok(Some((LENH_DEN_BAT, vec![u8::from(*b)]))),
            Lenh::DenDoSang(v) if *v <= 100 => Ok(Some((LENH_DEN_SANG, vec![*v]))),
            Lenh::DenDoSang(_) => Err("Độ sáng đèn từ 0 đến 100.".into()),
            Lenh::DenHieuUng(id) if HIEU_UNG_DEN.iter().any(|(m, _)| m == id) => Ok(None),
            Lenh::DenHieuUng(_) => Err("Hiệu ứng đèn này loa không có.".into()),
            _ => Err("Loa này không có tính năng đó.".into()),
        }
    }

    /// Chỉ kiểm lệnh hợp lệ và loa được ghi.
    fn kiem(&self, l: &Lenh) -> Result<(), String> {
        if !self.duoc_ghi() {
            return Err(CHUA_THU.into());
        }
        self.phan_lenh(l).map(|_| ())
    }

    /// Dựng khung ghi (chưa kiểm khóa ghi).
    fn dung_tu_lenh(&self, l: &Lenh) -> Result<Vec<u8>, String> {
        let (lenh, du_lieu) = match self.phan_lenh(l)? {
            Some(x) => x,
            None => {
                // đổi hiệu ứng đèn: gửi lại đúng khối của hiệu ứng mà loa đã báo, giữ nguyên màu đang có
                let Lenh::DenHieuUng(id) = l else { return Err("Loa này không có tính năng đó.".into()) };
                let Some((_, khoi)) = khoi_hieu_ung(&self.trang_thai).into_iter().find(|(m, _)| m == id) else {
                    return Err("Chưa đọc được hiệu ứng đèn từ loa. Đợi vài giây rồi thử lại.".into());
                };
                (LENH_DEN_HIEU_UNG, khoi)
            }
        };
        Ok(self.khung(lenh, &du_lieu))
    }
}

impl BoDieuKhien for SoundcoreLoa {
    fn ten_hang(&self) -> &'static str {
        "Soundcore"
    }

    fn uuid(&self) -> u128 {
        self.mau.uuid_chinh()
    }

    /// Dịch vụ riêng của đúng mẫu nếu loa khai; Boom 3i có thêm `…7c5100` dự phòng; không có thì SPP chuẩn.
    fn chon_uuid(&mut self, dich_vu: &[u128]) -> u128 {
        let chinh = self.mau.uuid_chinh();
        if dich_vu.contains(&chinh) {
            chinh
        } else if self.mau == MauLoa::Boom3i && dich_vu.contains(&UUID_C5100) {
            UUID_C5100
        } else if dich_vu.is_empty() {
            chinh
        } else {
            dich_vu.iter().copied().find(|u| u >> 20 == UUID_RIENG_DAU && *u == chinh).unwrap_or(UUID_SPP)
        }
    }

    fn get_ban_dau(&self) -> Vec<Vec<u8>> {
        vec![self.khung(LENH_TRANG_THAI, &[])]
    }

    fn get_pin(&self) -> Vec<Vec<u8>> {
        self.get_ban_dau()
    }

    fn tach(&mut self, byte: &[u8]) -> Vec<SuKien> {
        let mut ra = Vec::new();
        for Goi { lenh, du_lieu } in self.tach.day(byte) {
            if lenh == LENH_TRANG_THAI {
                ra.extend(giai_ma(self.mau, &du_lieu));
                self.trang_thai = du_lieu;
            }
        }
        ra
    }

    fn dung_lenh(&self, l: &Lenh) -> Result<Vec<Vec<u8>>, String> {
        self.kiem(l)?;
        self.dung_tu_lenh(l).map(|f| vec![f])
    }

    fn kiem_tra(&self, l: &Lenh) -> Result<(), String> {
        self.kiem(l)
    }

    /// Loa có xác nhận bằng trạng thái đầy đủ: sau khi ghi hỏi lại để giao diện thấy giá trị thật.
    fn doc_lai(&self, _l: &Lenh) -> Vec<Vec<u8>> {
        self.get_ban_dau()
    }

    fn kha_nang(&self) -> KhaNang {
        let co_ghi_duoc = self.mau == MauLoa::Boom3i;
        KhaNang {
            hang: "Soundcore".into(),
            cong_tac: if co_ghi_duoc {
                vec![CongTac {
                    khoa: "bass_up".into(),
                    tieu_de: "BassUp".into(),
                    phu: "Tăng âm trầm".into(),
                    bieu_tuong: "tram".into(),
                    mau: "indigo".into(),
                    canh_bao: None,
                    canh_bao_tat: None,
                }]
            } else {
                Vec::new()
            },
            chong_on: Vec::new(),
            muc_chong_on: Vec::new(),
            eq: if co_ghi_duoc {
                KieuEq::Preset { ds: lua_chon(&EQ_KIEU.map(|k| (k.0, k.1))) }
            } else {
                KieuEq::Khong
            },
            phim: None,
            tim: KieuTim::Khong,
            co_pin_hop: false,
            mot_pin: true,
            chi_doc: !self.duoc_ghi(),
            la_loa: true,
            den: co_ghi_duoc.then(|| KhaNangDen { hieu_ung: lua_chon(&HIEU_UNG_DEN) }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        s.split_whitespace().map(|x| u8::from_str_radix(x, 16).unwrap()).collect()
    }

    /// Câu trả lời trạng thái thật của một Boom 3i (từ issue #315 của OpenSCQ30, đã thay số serial).
    fn trang_thai_boom3i() -> Vec<u8> {
        vec![0x00, 0x05, 0x00, 0x00, 0x01, 0x01, 0x02, 0x30, 0x31, 0x2e, 0x32, 0x38, 0x41, 0x42, 0x43, 0x44, 0x45, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x00, 0x31, 0x00, 0xff, 0xff, 0xff, 0x00, 0xc8, 0x07, 0x0a, 0xc8, 0x05, 0x0a, 0xc8, 0x07, 0x0a, 0x83, 0x07, 0x0a, 0x83, 0x07, 0x0a, 0x80, 0x07, 0x0a, 0x7f, 0x07, 0x0a, 0x78, 0x06, 0x0a, 0x72, 0x01, 0x0a, 0xaa, 0xaa, 0xaa, 0x7e, 0x04, 0x64, 0x01, 0x00, 0x05, 0xff, 0x00, 0xd8, 0x00, 0x14, 0xff, 0x00, 0xff, 0xcc, 0xff, 0xfc, 0x00, 0xff, 0x3a, 0x00, 0x01, 0x03, 0x00, 0xff, 0xf0, 0x00, 0xff, 0x1e, 0x00, 0x72, 0xff, 0x02, 0x03, 0xa8, 0x42, 0xff, 0xff, 0x00, 0x7c, 0xfc, 0x1d, 0xff, 0x03, 0x03, 0xff, 0x1e, 0x00, 0xff, 0x7a, 0x00, 0xff, 0xe2, 0x00, 0x04, 0x03, 0x00, 0x7e, 0xff, 0xff, 0x1b, 0x1b, 0xff, 0x00, 0xff, 0x05, 0x03, 0x00, 0xcd, 0xff, 0xff, 0x69, 0xb4, 0xff, 0xff, 0xff, 0x06, 0x01, 0xff, 0xfb, 0xe2, 0x07, 0x06, 0xff, 0x1b, 0x1b, 0xb1, 0x2a, 0xff, 0xff, 0x98, 0x2a, 0x39, 0xff, 0x2a, 0x2a, 0xa2, 0xff, 0xff, 0xf7, 0x2a, 0x08, 0x02, 0xff, 0x96, 0x00, 0xff, 0xed, 0x27, 0x09, 0x05, 0xff, 0x17, 0x84, 0x35, 0x99, 0xff, 0xff, 0x54, 0xc5, 0xc6, 0x00, 0xff, 0xff, 0x00, 0x00]
    }

    fn khung_nhan(du_lieu: &[u8], co_tong: bool) -> Vec<u8> {
        let mut v = super::super::soundcore_khung::DAU_NHAN.to_vec();
        v.extend_from_slice(&LENH_TRANG_THAI);
        v.extend_from_slice(&((9 + du_lieu.len() + usize::from(co_tong)) as u16).to_le_bytes());
        v.extend_from_slice(du_lieu);
        if co_tong {
            v.push(super::super::soundcore_khung::tong(&v));
        }
        v
    }

    fn boom_mo_khoa() -> SoundcoreLoa {
        SoundcoreLoa::new(MauLoa::Boom3i)
    }

    #[test]
    fn nhan_mau_theo_ten() {
        assert_eq!(nhan_dien("soundcore Boom 3i"), Some(MauLoa::Boom3i));
        assert_eq!(nhan_dien("Soundcore Boom Go 3i"), Some(MauLoa::BoomGo3i));
        assert_eq!(nhan_dien("soundcore Motion+"), Some(MauLoa::MotionPlus));
        assert_eq!(nhan_dien("soundcore Boom 2"), None);
        assert_eq!(nhan_dien("Boom 3i"), None);
    }

    #[test]
    fn chon_dich_vu_dung_mau() {
        let mut b = SoundcoreLoa::new(MauLoa::Boom3i);
        assert_eq!(b.chon_uuid(&[UUID_SPP, UUID_C5100, UUID_D5100]), UUID_D5100);
        assert_eq!(b.chon_uuid(&[UUID_C5100]), UUID_C5100);
        assert_eq!(b.chon_uuid(&[UUID_SPP]), UUID_SPP);
        assert_eq!(b.chon_uuid(&[]), UUID_D5100);
        // dịch vụ lạ của hãng khác không bị chọn nhầm
        assert_eq!(b.chon_uuid(&[0xdf21fe2c_2515_4fdb_8886_f12c4d67927c]), UUID_SPP);
        assert_eq!(SoundcoreLoa::new(MauLoa::BoomGo3i).chon_uuid(&[UUID_D5100]), UUID_SPP);
    }

    #[test]
    fn khung_hoi_trang_thai_boom_va_motion_plus() {
        let b = SoundcoreLoa::new(MauLoa::Boom3i);
        assert_eq!(b.get_ban_dau(), vec![hex("08 EE 00 00 00 01 01 0A 00 02")]);
        // Motion+ không có byte tổng, độ dài 9 (OpenSCQ30 ChecksumKind::None)
        let m = SoundcoreLoa::new(MauLoa::MotionPlus);
        assert_eq!(m.get_ban_dau(), vec![hex("08 EE 00 00 00 01 01 09 00")]);
    }

    #[test]
    fn giai_ma_trang_thai_that_cua_boom3i() {
        let mut b = SoundcoreLoa::new(MauLoa::Boom3i);
        let ks = b.tach(&khung_nhan(&trang_thai_boom3i(), true));
        assert!(ks.contains(&SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(100) }));
        assert!(ks.contains(&SuKien::Firmware("01.28".into())));
        assert!(ks.contains(&SuKien::CheDo { khoa: "bass_up", bat: false }));
        assert!(ks.contains(&SuKien::EqPreset(0)));
        assert!(ks.contains(&SuKien::Den { bat: true, do_sang: 100, hieu_ung: Some(4) }));
        // mười khối hiệu ứng đèn đều tách được
        assert_eq!(khoi_hieu_ung(&b.trang_thai).len(), 10);
    }

    #[test]
    fn eq_tuy_chinh_va_pin_ngoai_thang_khong_sinh_su_kien() {
        let mut d = trang_thai_boom3i();
        d[VT_EQ] = 0xFE;
        d[VT_PIN] = 9;
        let ks = giai_ma(MauLoa::Boom3i, &d);
        assert!(ks.contains(&SuKien::EqPreset(0xFE)));
        assert!(!ks.iter().any(|k| matches!(k, SuKien::Pin { .. })));
        d[VT_EQ] = 0x77;
        assert!(!giai_ma(MauLoa::Boom3i, &d).iter().any(|k| matches!(k, SuKien::EqPreset(_))));
    }

    #[test]
    fn boom_go_3i_pin_phan_tram_va_motion_plus_chi_doc() {
        let mut d = vec![0u8; 40];
        d[VT_PIN] = 70;
        d[VT_FIRMWARE].copy_from_slice(b"2.5.0");
        let ks = giai_ma(MauLoa::BoomGo3i, &d);
        assert!(ks.contains(&SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(70) }));
        assert!(ks.contains(&SuKien::Firmware("2.5.0".into())));

        // Motion+: [0]=sạc, [1]=pin 0-5, firmware ở 5..10; không có BassUp/EQ/đèn
        let mut m = vec![0, 5, 7, 0, 2];
        m.extend_from_slice(b"99.99");
        m.extend_from_slice(&[0; 20]);
        let mut sc = SoundcoreLoa::new(MauLoa::MotionPlus);
        let ks = sc.tach(&khung_nhan(&m, false));
        assert!(ks.contains(&SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(100) }));
        assert!(ks.contains(&SuKien::Firmware("99.99".into())));
        assert!(!ks.iter().any(|k| matches!(k, SuKien::Den { .. } | SuKien::EqPreset(_))));
        let kn = sc.kha_nang();
        assert!(kn.chi_doc && kn.den.is_none() && kn.cong_tac.is_empty() && kn.mot_pin && kn.la_loa);
    }

    #[test]
    fn chua_thu_thi_khoa_moi_lenh_ghi() {
        let lenh = [Lenh::CheDo("bass_up".into(), true), Lenh::EqPreset(1), Lenh::DenBat(false), Lenh::DenDoSang(10), Lenh::DenHieuUng(4)];
        // Boom Go 3i và Motion+ chưa ai thử: mọi lệnh ghi bị từ chối, giao diện khóa
        for m in [MauLoa::BoomGo3i, MauLoa::MotionPlus] {
            let b = SoundcoreLoa::new(m);
            for l in &lenh {
                assert_eq!(b.dung_lenh(l).unwrap_err(), CHUA_THU);
                assert_eq!(b.kiem_tra(l).unwrap_err(), CHUA_THU);
            }
            assert!(b.kha_nang().chi_doc && !b.cho_ghi());
        }
        // Boom 3i đã thử thật: kiểm lệnh qua ngay ở cửa; hiệu ứng đèn cần đã đọc trạng thái
        let mut b = boom_mo_khoa();
        assert!(!b.kha_nang().chi_doc && b.cho_ghi());
        for l in &lenh {
            assert!(b.kiem_tra(l).is_ok());
        }
        assert!(b.dung_lenh(&Lenh::DenHieuUng(4)).is_err());
        b.tach(&khung_nhan(&trang_thai_boom3i(), true));
        assert!(b.dung_lenh(&Lenh::DenHieuUng(4)).is_ok());
        assert!(b.dung_lenh(&Lenh::EqPreset(9)).is_err());
    }

    /// Khung ghi phải trùng từng byte với gói của app Soundcore chính hãng (test của fork Boom 3i).
    #[test]
    fn khung_ghi_trung_goi_app_chinh_hang() {
        let b = boom_mo_khoa();
        let d = |l| b.dung_tu_lenh(&l).unwrap();
        assert_eq!(d(Lenh::CheDo("bass_up".into(), false)), hex("08 EE 00 00 00 02 84 0B 00 00 87"));
        assert_eq!(d(Lenh::CheDo("bass_up".into(), true)), hex("08 EE 00 00 00 02 84 0B 00 01 88"));
        assert_eq!(d(Lenh::DenBat(false)), hex("08 EE 00 00 00 0E 08 0B 00 00 17"));
        assert_eq!(d(Lenh::DenBat(true)), hex("08 EE 00 00 00 0E 08 0B 00 01 18"));
        assert_eq!(d(Lenh::DenDoSang(11)), hex("08 EE 00 00 00 0E 05 0B 00 0B 1F"));
        assert_eq!(d(Lenh::DenDoSang(100)), hex("08 EE 00 00 00 0E 05 0B 00 64 78"));
        let eq = |id| d(Lenh::EqPreset(id));
        assert_eq!(*eq(3).last().unwrap(), 0x60);
        assert_eq!(*eq(0).last().unwrap(), 0xAC);
        assert_eq!(*eq(1).last().unwrap(), 0x85);
        assert_eq!(*eq(2).last().unwrap(), 0xE4);
        assert_eq!(eq(3)[..10], hex("08 EE 00 00 00 02 88 28 00 03")[..]);
    }

    #[test]
    fn doi_hieu_ung_dung_khoi_cua_loa_va_tu_choi_khi_chua_doc() {
        let mut b = boom_mo_khoa();
        // chưa đọc trạng thái: không có khối để gửi
        assert!(b.dung_tu_lenh(&Lenh::DenHieuUng(4)).is_err());
        b.tach(&khung_nhan(&trang_thai_boom3i(), true));
        // khối Vòng màu (mã 4, 3 màu) = khung trong test của fork
        let f = b.dung_tu_lenh(&Lenh::DenHieuUng(4)).unwrap();
        assert_eq!(f, hex("08 EE 00 00 00 0E 07 15 00 04 03 00 7E FF FF 1B 1B FF 00 FF D7"));
    }

    #[test]
    fn lenh_cam_va_ngoai_pham_vi_khong_dung_duoc() {
        let b = boom_mo_khoa();
        assert!(b.phan_lenh(&Lenh::DenDoSang(101)).is_err());
        assert!(b.phan_lenh(&Lenh::CheDo("bao_dong".into(), true)).is_err());
        assert!(b.phan_lenh(&Lenh::ChongOn(1)).is_err());
        assert!(b.phan_lenh(&Lenh::EqPreset(9)).is_err());
        assert!(b.phan_lenh(&Lenh::DenHieuUng(10)).is_err());
        // Motion+ và Boom Go 3i không có lệnh ghi nào
        for m in [MauLoa::MotionPlus, MauLoa::BoomGo3i] {
            assert!(!SoundcoreLoa::new(m).duoc_ghi());
        }
    }
}
