//! Bộ điều khiển Edifier (cả họ, mọi chip BES, Qualcomm, Jieli). Nhận theo dịch vụ riêng `EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF`
//! trong bộ đệm SDP, vì tên Bluetooth có khi không có chữ Edifier (Zero Air Pro).
//! Giao thức lấy từ mEDIFIER (MIT), remEDIFIER (MPL-2.0), HyperEars và EncoDeck (GPL-3.0), chỉ dùng thông tin giao thức;
//! đã đo trên Zero Air Pro 18/12/2026: `thiet-ke/NGHIEN-CUU-EDIFIER-JIELI.md`.
//!
//! Khung v1 `AA <1 + số byte dữ liệu> <lệnh> [dữ liệu] <tổng 16 bit BE, gốc 0x2019>`;
//! v2 `AA EC <lệnh> <số byte dữ liệu, 2 byte BE> [dữ liệu] <tổng 8 bit>`, có mẫu XOR dữ liệu với 0xA5.
//! Tai nghe trả lời đầu `BB` (vài lệnh `CC`). Hỏi dồn 50 ms thì tai nghe trả lời lẫn (đo trên Zero Air Pro) nên gửi thưa.

use std::time::Duration;

use super::{BenPin, BoDieuKhien, CongTac, KhaNang, KieuEq, KieuTim, Lenh, SuKien};

/// Dịch vụ điều khiển của Edifier.
pub const UUID: u128 = 0xEDF0_0000_EDFE_DFED_FEDF_EDFE_DFED_FEDF;

/// Mẫu đã thử thật (một phần tên Bluetooth, chữ thường): được đổi cài đặt. Mẫu khác chỉ xem.
const DA_THU: [&str; 1] = ["zero air pro"];

const HOI_TINH_NANG: u8 = 0xD8;
const HOI_TWS: u8 = 0xF2;
const HOI_PIN: u8 = 0xD0;
const HOI_FIRMWARE: u8 = 0xC6;
const HOI_GAME: u8 = 0x08;
const DAT_GAME: u8 = 0x09;
const XOR: u8 = 0xA5;
const GOC_V1: u16 = 0x2019;
const KHOA_GAME: &str = "choi_game";

fn tong_v1(b: &[u8]) -> u16 {
    b.iter().fold(GOC_V1, |s, x| s.wrapping_add(u16::from(*x)))
}

fn tong_v2(b: &[u8]) -> u8 {
    b.iter().fold(0, |s, x| s.wrapping_add(*x))
}

/// Dựng khung gửi. Danh sách trắng: các câu hỏi trên và bật/tắt chế độ game. Mọi mã khác (khôi phục gốc 07, tắt nguồn CE,
/// ngắt CD, ghép lại CF, đổi tên CA, hẹn giờ tắt D1...) bị từ chối.
pub fn dung_khung(lenh: u8, du_lieu: &[u8], v1: bool, xor: bool) -> Result<Vec<u8>, String> {
    let hop_le = match lenh {
        HOI_TINH_NANG | HOI_TWS | HOI_PIN | HOI_FIRMWARE | HOI_GAME => du_lieu.is_empty(),
        DAT_GAME => matches!(du_lieu, [0] | [1]),
        _ => false,
    };
    if !hop_le {
        return Err(format!("Lệnh {lenh:02X} không nằm trong danh sách cho phép."));
    }
    if v1 {
        let mut f = vec![0xAA, du_lieu.len() as u8 + 1, lenh];
        f.extend_from_slice(du_lieu);
        f.extend_from_slice(&tong_v1(&f).to_be_bytes());
        Ok(f)
    } else {
        let mut f = vec![0xAA, 0xEC, lenh, 0, du_lieu.len() as u8];
        f.extend(du_lieu.iter().map(|b| if xor { b ^ XOR } else { *b }));
        f.push(tong_v2(&f));
        Ok(f)
    }
}

/// Một khung tai nghe gửi lên; dữ liệu chưa bỏ XOR.
struct Goi {
    v1: bool,
    lenh: u8,
    du_lieu: Vec<u8>,
}

/// Tách các khung trọn vẹn khỏi đầu bộ đệm; bỏ byte rác và khung sai tổng.
fn tach_goi(buf: &mut Vec<u8>) -> Vec<Goi> {
    let mut ra = Vec::new();
    loop {
        match buf.iter().position(|b| *b == 0xBB || *b == 0xCC) {
            Some(i) => drop(buf.drain(..i)),
            None => {
                buf.clear();
                break;
            }
        }
        if buf.len() < 2 {
            break;
        }
        let v1 = buf[1] != 0xEC;
        if v1 && buf[1] == 0 {
            buf.remove(0);
            continue;
        }
        if !v1 && buf.len() < 5 {
            break;
        }
        let dai = if v1 { usize::from(buf[1]) + 4 } else { 6 + (usize::from(buf[3]) << 8 | usize::from(buf[4])) };
        if dai > 4096 {
            buf.remove(0);
            continue;
        }
        if buf.len() < dai {
            break;
        }
        let dung = if v1 { tong_v1(&buf[..dai - 2]).to_be_bytes() == buf[dai - 2..dai] } else { tong_v2(&buf[..dai - 1]) == buf[dai - 1] };
        if !dung {
            buf.remove(0);
            continue;
        }
        let du_lieu = if v1 { buf[3..dai - 2].to_vec() } else { buf[5..dai - 1].to_vec() };
        ra.push(Goi { v1, lenh: buf[2], du_lieu });
        buf.drain(..dai);
    }
    ra
}

pub struct Edifier {
    da_thu: bool,
    buf: Vec<u8>,
    /// Tai nghe dùng khung v1 (biết khi nó trả lời).
    v1: bool,
    /// Dữ liệu khung v2 có XOR 0xA5 không; None khi chưa đoán được.
    xor: Option<bool>,
    /// Khung v2 đến trước khi đoán được XOR: giải lại khi đã biết.
    cho: Vec<Goi>,
    /// Bảng tính năng `D8` như tai nghe gửi (chưa bỏ XOR).
    tinh_nang: Option<Vec<u8>>,
    /// Tai nghe hai tai rời (TWS) hay chụp tai.
    tws: Option<bool>,
    co_game: bool,
    co_hop: bool,
}

/// Tên có chứa mẫu đã thử thật không.
fn da_thu(ten: &str) -> bool {
    let t = ten.to_lowercase();
    DA_THU.iter().any(|m| t.contains(m))
}

impl Edifier {
    pub fn new(ten: &str) -> Self {
        Edifier { da_thu: da_thu(ten), buf: Vec::new(), v1: false, xor: None, cho: Vec::new(), tinh_nang: None, tws: None, co_game: false, co_hop: false }
    }

    /// Đoán XOR từ câu trả lời đầu tiên có giá trị biết trước khoảng (cách của EncoDeck).
    fn doan_xor(&mut self, g: &Goi) {
        if g.v1 || self.xor.is_some() {
            return;
        }
        let Some(&b) = g.du_lieu.first() else { return };
        let hop_le = |x: u8| match g.lenh {
            HOI_TWS => Some((1..=3).contains(&x)),
            HOI_PIN => Some(x <= 100),
            HOI_GAME => Some(x <= 1),
            _ => None,
        };
        if hop_le(b) == Some(true) {
            self.xor = Some(false);
        } else if hop_le(b ^ XOR) == Some(true) {
            self.xor = Some(true);
        }
    }

    fn bo_xor(&self, v1: bool, d: &[u8]) -> Option<Vec<u8>> {
        match (v1, self.xor) {
            (true, _) | (false, Some(false)) => Some(d.to_vec()),
            (false, Some(true)) => Some(d.iter().map(|b| b ^ XOR).collect()),
            (false, None) => None,
        }
    }

    /// Bảng tính năng đã giải (theo `SupportData.cs` của remEDIFIER), khi đã biết kiểu mã hóa.
    fn bang_tinh_nang(&self) -> Option<Vec<u8>> {
        self.bo_xor(self.v1, self.tinh_nang.as_ref()?)
    }

    fn la_tws(&self) -> Option<bool> {
        self.tws.or_else(|| self.bang_tinh_nang().and_then(|p| p.first().map(|b| b & 0x80 != 0)))
    }

    fn co_game(&self) -> bool {
        self.co_game || self.bang_tinh_nang().is_some_and(|p| p.get(17).is_some_and(|b| b & 0x40 != 0))
    }

    fn giai(&mut self, g: Goi) -> Vec<SuKien> {
        let mut ra = Vec::new();
        self.v1 = g.v1;
        self.doan_xor(&g);
        if g.lenh == HOI_TINH_NANG {
            self.tinh_nang = Some(g.du_lieu);
            return ra;
        }
        let Some(p) = self.bo_xor(g.v1, &g.du_lieu) else {
            if self.cho.len() < 8 {
                self.cho.push(g);
            }
            return ra;
        };
        let phan_tram = |v: u8| (1..=100).contains(&v).then_some(v);
        match g.lenh {
            // [peer 1 chỉ trái, 2 chỉ phải, 3 cả hai][trái][phải][hộp][cờ: 3 = hộp không báo]; 0 hoặc 255 là không có số
            HOI_TWS => {
                let &[peer, trai, phai, ..] = p.as_slice() else { return ra };
                if !(1..=3).contains(&peer) {
                    return ra;
                }
                self.tws = Some(true);
                ra.push(SuKien::Pin { ben: BenPin::Trai, phan_tram: if peer == 2 { None } else { phan_tram(trai) } });
                ra.push(SuKien::Pin { ben: BenPin::Phai, phan_tram: if peer == 1 { None } else { phan_tram(phai) } });
                let hop = p.get(3).filter(|_| p.get(4) != Some(&3)).and_then(|v| phan_tram(*v));
                self.co_hop |= hop.is_some();
                if self.co_hop {
                    ra.push(SuKien::Pin { ben: BenPin::Hop, phan_tram: hop });
                }
            }
            // tai nghe TWS cũng trả lời D0 nhưng chưa rõ là pin gì (Zero Air Pro báo 100 khi hai tai 86/75): chỉ dùng cho tai chụp
            HOI_PIN if self.la_tws() != Some(true) => {
                if let Some(&v) = p.first().filter(|v| **v <= 100) {
                    self.tws = Some(false);
                    ra.push(SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(v) });
                }
            }
            HOI_FIRMWARE if !p.is_empty() => {
                ra.push(SuKien::Firmware(p.iter().map(u8::to_string).collect::<Vec<_>>().join(".")));
            }
            // tai nghe tự gửi 08 khi chế độ game đổi (kể cả do lệnh 09); Zero Air Pro trả 2 byte, byte sau chưa rõ
            HOI_GAME => {
                if let Some(&v) = p.first().filter(|v| **v <= 1) {
                    self.co_game = true;
                    ra.push(SuKien::CheDo { khoa: KHOA_GAME, bat: v == 1 });
                }
            }
            _ => {}
        }
        ra
    }

    fn khung(&self, lenh: u8, du_lieu: &[u8]) -> Vec<Vec<u8>> {
        dung_khung(lenh, du_lieu, self.v1, self.xor == Some(true)).into_iter().collect()
    }
}

impl BoDieuKhien for Edifier {
    fn ten_hang(&self) -> &'static str {
        "Edifier"
    }

    fn uuid(&self) -> u128 {
        UUID
    }

    fn cach_ghi(&self) -> Duration {
        Duration::from_millis(300)
    }

    /// Bảng tính năng trước để biết TWS hay chụp tai, có chế độ game không.
    fn get_ban_dau(&self) -> Vec<Vec<u8>> {
        [HOI_TINH_NANG, HOI_TWS, HOI_FIRMWARE, HOI_GAME].iter().flat_map(|l| self.khung(*l, &[])).collect()
    }

    fn get_pin(&self) -> Vec<Vec<u8>> {
        self.khung(if self.la_tws() == Some(false) { HOI_PIN } else { HOI_TWS }, &[])
    }

    /// Không trả lời khung v2: thử khung v1 của mẫu cũ (W820NB...).
    fn goi_khi_im(&self) -> Vec<Vec<u8>> {
        [HOI_TINH_NANG, HOI_PIN, HOI_FIRMWARE].iter().flat_map(|l| dung_khung(*l, &[], true, false)).collect()
    }

    fn tach(&mut self, byte: &[u8]) -> Vec<SuKien> {
        self.buf.extend_from_slice(byte);
        if self.buf.len() > 8192 {
            self.buf.clear();
        }
        let mut ra = Vec::new();
        for g in tach_goi(&mut self.buf) {
            let chua_biet = self.xor.is_none();
            ra.extend(self.giai(g));
            if chua_biet && self.xor.is_some() {
                for g in std::mem::take(&mut self.cho) {
                    ra.extend(self.giai(g));
                }
            }
        }
        ra
    }

    fn dung_lenh(&self, lenh: &Lenh) -> Result<Vec<Vec<u8>>, String> {
        match lenh {
            Lenh::CheDo(k, bat) if k == KHOA_GAME => {
                Ok(vec![dung_khung(DAT_GAME, &[u8::from(*bat)], self.v1, self.xor == Some(true))?])
            }
            _ => Err("Tai nghe Edifier chưa đổi được cài đặt này trong app.".into()),
        }
    }

    fn doc_lai(&self, lenh: &Lenh) -> Vec<Vec<u8>> {
        match lenh {
            Lenh::CheDo(k, _) if k == KHOA_GAME => self.khung(HOI_GAME, &[]),
            _ => Vec::new(),
        }
    }

    fn kha_nang(&self) -> KhaNang {
        let cong_tac = if self.co_game() {
            vec![CongTac {
                khoa: KHOA_GAME.into(),
                tieu_de: "Chế độ chơi game".into(),
                phu: "Giảm độ trễ âm thanh khi chơi game, xem phim.".into(),
                bieu_tuong: "gamepad".into(),
                mau: "indigo".into(),
                canh_bao: None,
                canh_bao_tat: None,
            }]
        } else {
            Vec::new()
        };
        KhaNang {
            hang: "Edifier".into(),
            cong_tac,
            chong_on: Vec::new(),
            muc_chong_on: Vec::new(),
            eq: KieuEq::Khong,
            phim: None,
            tim: KieuTim::Khong,
            co_pin_hop: self.co_hop,
            mot_pin: self.la_tws() == Some(false),
            chi_doc: !self.da_thu,
            la_loa: false,
            den: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        s.split_whitespace().map(|x| u8::from_str_radix(x, 16).unwrap()).collect()
    }

    fn pin(ks: &[SuKien], ben: BenPin) -> Option<Option<u8>> {
        ks.iter().find_map(|k| match k {
            SuKien::Pin { ben: b, phan_tram } if *b == ben => Some(*phan_tram),
            _ => None,
        })
    }

    #[test]
    fn khung_gui_khop_khung_that() {
        // Zero Air Pro (v2, đo 18/12/2026)
        assert_eq!(dung_khung(0xD8, &[], false, false).unwrap(), hex("AA EC D8 00 00 6E"));
        assert_eq!(dung_khung(0xF2, &[], false, false).unwrap(), hex("AA EC F2 00 00 88"));
        assert_eq!(dung_khung(0xC6, &[], false, false).unwrap(), hex("AA EC C6 00 00 5C"));
        assert_eq!(dung_khung(0x08, &[], false, false).unwrap(), hex("AA EC 08 00 00 9E"));
        assert_eq!(dung_khung(0x09, &[1], false, false).unwrap(), hex("AA EC 09 00 01 01 A1"));
        assert_eq!(dung_khung(0x09, &[0], false, false).unwrap(), hex("AA EC 09 00 01 00 A0"));
        // HyperEars: câu hỏi pin, dữ liệu rỗng nên giống nhau dù có XOR
        assert_eq!(dung_khung(0xD0, &[], false, true).unwrap(), hex("AA EC D0 00 00 66"));
        assert_eq!(dung_khung(0x09, &[1], false, true).unwrap(), hex("AA EC 09 00 01 A4 44"));
        // mEDIFIER, W820NB Double Gold (v1)
        assert_eq!(dung_khung(0xD0, &[], true, false).unwrap(), hex("AA 01 D0 21 94"));
        assert_eq!(dung_khung(0xC6, &[], true, false).unwrap(), hex("AA 01 C6 21 8A"));
        assert_eq!(dung_khung(0xD8, &[], true, false).unwrap(), hex("AA 01 D8 21 9C"));
        assert_eq!(dung_khung(0x09, &[1], true, false).unwrap(), hex("AA 02 09 01 20 CF"));
        assert_eq!(dung_khung(0x09, &[0], true, false).unwrap(), hex("AA 02 09 00 20 CE"));
    }

    #[test]
    fn danh_sach_trang_tu_choi_lenh_nguy_hiem() {
        for l in [0x07, 0xCE, 0xCD, 0xCF, 0xCA, 0xD1, 0xD2, 0xC1, 0xC4, 0x06, 0x49, 0xC2] {
            assert!(dung_khung(l, &[], false, false).is_err(), "{l:02X}");
            assert!(dung_khung(l, &[1], true, false).is_err(), "{l:02X}");
        }
        assert!(dung_khung(0x09, &[2], false, false).is_err());
        assert!(dung_khung(0x09, &[], false, false).is_err());
        assert!(dung_khung(0xD0, &[0], false, false).is_err());
        let e = Edifier::new("Zero Air Pro");
        assert!(e.dung_lenh(&Lenh::ChongOn(1)).is_err());
        assert!(e.dung_lenh(&Lenh::EqPreset(1)).is_err());
        assert!(e.dung_lenh(&Lenh::CheDo("ldac".into(), true)).is_err());
    }

    #[test]
    fn zero_air_pro_tra_loi_that() {
        let mut e = Edifier::new("Zero Air Pro");
        // chưa biết gì: không có công tắc, chưa rõ TWS
        assert!(e.kha_nang().cong_tac.is_empty());
        let mut luong = hex("BB EC D8 00 17 C0 01 01 02 01 01 01 01 00 01 01 01 00 3D 01 00 0E 70 00 50 00 80 20 0D");
        luong.extend(hex("BB EC F2 00 06 03 56 4B 00 03 00 46"));
        luong.extend(hex("BB EC C6 00 03 01 00 00 71"));
        luong.extend(hex("BB EC 08 00 02 00 00 B1"));
        let ks = e.tach(&luong);
        assert_eq!(pin(&ks, BenPin::Trai), Some(Some(86)));
        assert_eq!(pin(&ks, BenPin::Phai), Some(Some(75)));
        assert_eq!(pin(&ks, BenPin::Hop), None);
        assert!(ks.contains(&SuKien::Firmware("1.0.0".into())));
        assert!(ks.contains(&SuKien::CheDo { khoa: KHOA_GAME, bat: false }));
        // D0 của tai nghe TWS bị bỏ qua
        assert!(e.tach(&hex("BB EC D0 00 01 64 DC")).is_empty());
        let kn = e.kha_nang();
        assert_eq!(kn.cong_tac.iter().map(|c| c.khoa.as_str()).collect::<Vec<_>>(), [KHOA_GAME]);
        assert!(!kn.mot_pin && !kn.co_pin_hop && !kn.chi_doc && e.cho_ghi());
        assert_eq!(e.get_pin(), vec![hex("AA EC F2 00 00 88")]);
    }

    #[test]
    fn bat_game_tai_nghe_tu_bao_va_xac_nhan() {
        let mut e = Edifier::new("Zero Air Pro");
        assert_eq!(e.dung_lenh(&Lenh::CheDo(KHOA_GAME.into(), true)).unwrap(), vec![hex("AA EC 09 00 01 01 A1")]);
        assert_eq!(e.doc_lai(&Lenh::CheDo(KHOA_GAME.into(), true)), vec![hex("AA EC 08 00 00 9E")]);
        // đo 18/12: tai nghe gửi 08 trạng thái mới rồi 09 xác nhận [giá trị, tổng của khung gửi]
        let ks = e.tach(&hex("BB EC 08 00 02 01 00 B2 BB EC 09 00 02 01 A1 54"));
        assert_eq!(ks, vec![SuKien::CheDo { khoa: KHOA_GAME, bat: true }]);
    }

    #[test]
    fn mau_chua_thu_chi_xem() {
        let e = Edifier::new("EDIFIER X3");
        assert!(e.kha_nang().chi_doc && !e.cho_ghi());
        assert!(da_thu("zero air pro (L)") && !da_thu("Zero Buds"));
    }

    #[test]
    fn mau_co_xor_hyperears() {
        // 花再 Evo Pro: F2 XOR A5 = 03 64 62 00 03 11 → trái 100, phải 98, hộp không báo
        let mut e = Edifier::new("EDIFIER Evo Pro");
        let ks = e.tach(&hex("BB EC F2 00 06 A6 C1 C7 A5 A6 B4 CC"));
        assert_eq!(pin(&ks, BenPin::Trai), Some(Some(100)));
        assert_eq!(pin(&ks, BenPin::Phai), Some(Some(98)));
        assert_eq!(e.xor, Some(true));
        assert_eq!(e.dung_lenh(&Lenh::CheDo(KHOA_GAME.into(), true)).unwrap(), vec![hex("AA EC 09 00 01 A4 44")]);
        // W860NB PRO (chụp tai): D0 0x99 XOR A5 = 60 %
        let mut w = Edifier::new("EDIFIER W860NB Pro");
        let ks = w.tach(&hex("BB EC D0 00 01 99 11"));
        assert_eq!(pin(&ks, BenPin::Trai), Some(Some(60)));
        assert!(w.kha_nang().mot_pin);
        assert_eq!(w.get_pin(), vec![hex("AA EC D0 00 00 66")]);
        // FitBuds Turbo: không XOR, hộp không báo
        let mut f = Edifier::new("EDIFIER FitBuds Turbo");
        let ks = f.tach(&hex("BB EC F2 00 06 03 64 64 00 03 11 7E"));
        assert_eq!((pin(&ks, BenPin::Trai), pin(&ks, BenPin::Phai), pin(&ks, BenPin::Hop)), (Some(Some(100)), Some(Some(100)), None));
    }

    #[test]
    fn hop_va_mot_tai() {
        let mut e = Edifier::new("Zero Air Pro");
        let khung = |d: &[u8]| {
            let mut f = vec![0xBB, 0xEC, 0xF2, 0, d.len() as u8];
            f.extend_from_slice(d);
            f.push(tong_v2(&f));
            f
        };
        let ks = e.tach(&khung(&[3, 50, 60, 70, 0]));
        assert_eq!(pin(&ks, BenPin::Hop), Some(Some(70)));
        assert!(e.kha_nang().co_pin_hop);
        // chỉ tai phải nối, hộp đóng: tai trái và hộp thành "—"
        let ks = e.tach(&khung(&[2, 50, 60, 70, 3]));
        assert_eq!((pin(&ks, BenPin::Trai), pin(&ks, BenPin::Phai), pin(&ks, BenPin::Hop)), (Some(None), Some(Some(60)), Some(None)));
        // peer lạ thì bỏ
        assert!(e.tach(&khung(&[0, 50, 60])).is_empty());
    }

    #[test]
    fn mau_v1_w820nb() {
        // mEDIFIER: pin 0x4D = 77 %, game tắt, rồi lệnh ghi đi theo khung v1
        let mut e = Edifier::new("EDIFIER W820NB");
        let ks = e.tach(&hex("BB 02 D0 4D 21 F3 BB 02 08 00 20 DE BB 04 C6 03 00 02 21 A3"));
        assert_eq!(pin(&ks, BenPin::Trai), Some(Some(77)));
        assert!(ks.contains(&SuKien::CheDo { khoa: KHOA_GAME, bat: false }));
        assert!(ks.contains(&SuKien::Firmware("3.0.2".into())));
        assert!(e.v1 && e.kha_nang().mot_pin);
        assert_eq!(e.get_pin(), vec![hex("AA 01 D0 21 94")]);
        assert_eq!(e.dung_lenh(&Lenh::CheDo(KHOA_GAME.into(), true)).unwrap(), vec![hex("AA 02 09 01 20 CF")]);
    }

    #[test]
    fn tach_tung_byte_rac_va_sai_tong() {
        let a = hex("BB EC 08 00 02 01 00 B2");
        let b = hex("BB EC C6 00 03 01 00 00 71");
        let mut e = Edifier::new("Zero Air Pro");
        let mut ra = Vec::new();
        for x in [0x00, 0x12].iter().chain(&a).chain([0x55].iter()).chain(&b) {
            ra.extend(e.tach(&[*x]));
        }
        assert_eq!(ra, vec![SuKien::CheDo { khoa: KHOA_GAME, bat: true }, SuKien::Firmware("1.0.0".into())]);
        // khung game sai tổng bị bỏ; firmware đến trước khi đoán được XOR thì chờ, giải khi khung game sau tới
        let mut hong = a.clone();
        *hong.last_mut().unwrap() ^= 0xFF;
        hong.extend(&b);
        let mut e = Edifier::new("Zero Air Pro");
        assert!(e.tach(&hong).is_empty());
        assert_eq!(e.tach(&a), vec![SuKien::CheDo { khoa: KHOA_GAME, bat: true }, SuKien::Firmware("1.0.0".into())]);
    }

    #[test]
    fn gui_thua_va_thu_v1_khi_im() {
        let e = Edifier::new("Zero Air Pro");
        assert_eq!(e.cach_ghi(), Duration::from_millis(300));
        assert_eq!(e.get_ban_dau().len(), 4);
        assert_eq!(e.goi_khi_im(), vec![hex("AA 01 D8 21 9C"), hex("AA 01 D0 21 94"), hex("AA 01 C6 21 8A")]);
    }

    /// Cần tai nghe Edifier thật đang nối, app phải tắt. Chỉ gửi câu hỏi (không gửi lệnh ghi).
    #[test]
    #[ignore]
    fn that_chi_doc() {
        use crate::tai_nghe::ket_noi::{Kenh, KetQuaDoc, liet_ke, sdp_co_uuid};
        use std::time::Instant;
        let tb = liet_ke().into_iter().find(|t| t.dang_noi && sdp_co_uuid(t.dia_chi, UUID)).expect("không thấy thiết bị Edifier đang nối");
        println!("thiết bị: {}", tb.ten);
        let mut e = Edifier::new(&tb.ten);
        let kenh = Kenh::mo(tb.dia_chi, e.uuid()).expect("mở kênh");
        for k in e.get_ban_dau() {
            kenh.ghi(&k).unwrap();
            std::thread::sleep(e.cach_ghi());
        }
        let mut buf = [0u8; 512];
        let het = Instant::now() + Duration::from_secs(2);
        let mut gap = Vec::new();
        while Instant::now() < het {
            match kenh.doc(&mut buf) {
                KetQuaDoc::DuLieu(n) => {
                    let ks = e.tach(&buf[..n]);
                    println!("{ks:?}");
                    gap.extend(ks);
                }
                KetQuaDoc::HetGio => {}
                KetQuaDoc::Dong => panic!("kênh bị đóng"),
            }
        }
        println!("{:?}", e.kha_nang());
        assert!(gap.iter().any(|k| matches!(k, SuKien::Pin { .. })), "không đọc được pin");
        assert!(gap.iter().any(|k| matches!(k, SuKien::Firmware(_))), "không đọc được firmware");
    }
}
