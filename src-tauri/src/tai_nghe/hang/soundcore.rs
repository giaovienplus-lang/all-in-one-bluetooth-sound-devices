//! Bộ điều khiển Soundcore (Anker), chỉ đọc: pin, firmware, chế độ chống ồn. Chưa ai thử trên tai nghe thật.
//! Giao thức lấy từ tài liệu PairFree (`docs/soundcore/PROTOCOL.md`) và bộ giải mã của OpenSCQ30 (cả hai GPL-3.0),
//! chỉ dùng thông tin giao thức.
//!
//! Khung `08 EE`/`09 FF` ở `soundcore_khung.rs` (dùng chung với loa `soundcore_loa.rs`).

use super::soundcore_khung::{Goi, LENH_TRANG_THAI, TachGoi, UUID_RIENG_DAU, dung};
#[cfg(test)]
use super::soundcore_khung::{DAU_NHAN, tong};
use super::{BenPin, BoDieuKhien, KhaNang, KieuEq, KieuTim, Lenh, SuKien, UUID_SPP, lua_chon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MauSc {
    /// P30i, R50i NC
    A3959,
    /// P20i, P25i, R50i
    A3949,
    /// Liberty 4 NC
    A3947,
    /// P40i
    A3955,
    /// P31i, R60i NC
    D1202,
    /// Q20i (chụp tai)
    A3004,
    /// Life Q30 (chụp tai)
    A3028,
}

/// Tên dài trước để "r50i nc" không lọt vào "r50i".
const TEN_MAU: [(&str, MauSc); 12] = [
    ("r50i nc", MauSc::A3959),
    ("p30i", MauSc::A3959),
    ("r60i nc", MauSc::D1202),
    ("p31i", MauSc::D1202),
    ("p40i", MauSc::A3955),
    ("liberty 4 nc", MauSc::A3947),
    ("p20i", MauSc::A3949),
    ("p25i", MauSc::A3949),
    ("r50i", MauSc::A3949),
    ("q20i", MauSc::A3004),
    ("life q30", MauSc::A3028),
    ("q30", MauSc::A3028),
];

pub fn nhan_dien(ten: &str) -> Option<MauSc> {
    let t = ten.to_lowercase();
    if !t.contains("soundcore") {
        return None;
    }
    TEN_MAU.iter().find(|(k, _)| t.contains(k)).map(|(_, m)| *m)
}

/// Dựng khung gửi; chỉ cho phép lệnh hỏi trạng thái.
pub fn dung_khung(lenh: [u8; 2], du_lieu: &[u8]) -> Result<Vec<u8>, String> {
    if lenh != LENH_TRANG_THAI {
        return Err(format!("Lệnh {:02X} {:02X} không nằm trong danh sách cho phép.", lenh[0], lenh[1]));
    }
    Ok(dung(lenh, du_lieu, true))
}


/// Vị trí các byte trong câu trả lời trạng thái (tính từ byte đầu của phần dữ liệu).
struct ViTri {
    /// Pin trái, phải; tai nghe chụp tai chỉ có một.
    pin: &'static [usize],
    hop: Option<usize>,
    /// Số mức pin tối đa (5 hoặc 10) và số cộng thêm trước khi đổi ra phần trăm.
    thang: u8,
    cong: u8,
    firmware: usize,
    che_do: Option<usize>,
}

fn vi_tri(m: MauSc) -> ViTri {
    match m {
        MauSc::A3959 => ViTri { pin: &[2, 3], hop: None, thang: 10, cong: 0, firmware: 6, che_do: Some(64) },
        MauSc::A3949 => ViTri { pin: &[2, 3], hop: None, thang: 5, cong: 0, firmware: 6, che_do: None },
        MauSc::A3947 => ViTri { pin: &[2, 3], hop: Some(139), thang: 5, cong: 0, firmware: 6, che_do: Some(126) },
        MauSc::A3955 => ViTri { pin: &[2, 3], hop: Some(37), thang: 5, cong: 0, firmware: 6, che_do: Some(119) },
        MauSc::D1202 => ViTri { pin: &[2, 3], hop: Some(37), thang: 10, cong: 1, firmware: 6, che_do: Some(119) },
        MauSc::A3004 => ViTri { pin: &[0], hop: None, thang: 5, cong: 0, firmware: 2, che_do: Some(35) },
        // chế độ của Life Q30 chưa rõ byte nên chưa đọc
        MauSc::A3028 => ViTri { pin: &[0], hop: None, thang: 5, cong: 0, firmware: 39, che_do: None },
    }
}

fn phan_tram(v: u8, thang: u8, cong: u8) -> Option<u8> {
    let muc = v.checked_add(cong)?;
    if muc > thang {
        // 0xFF: tai nghe không ở gần / chưa báo
        return None;
    }
    Some(muc * (100 / thang))
}

/// Giải mã câu trả lời trạng thái `01 01`; gói khác bỏ qua.
pub fn giai_ma(m: MauSc, g: &Goi) -> Vec<SuKien> {
    let mut ra = Vec::new();
    if g.lenh != LENH_TRANG_THAI {
        return ra;
    }
    let d = &g.du_lieu;
    let vt = vi_tri(m);
    let lay = |i: usize| d.get(i).copied();
    for (ben, i) in [BenPin::Trai, BenPin::Phai].into_iter().zip(vt.pin) {
        if let Some(v) = lay(*i) {
            ra.push(SuKien::Pin { ben, phan_tram: phan_tram(v, vt.thang, vt.cong) });
        }
    }
    if let Some(v) = vt.hop.and_then(lay) {
        ra.push(SuKien::Pin { ben: BenPin::Hop, phan_tram: phan_tram(v, vt.thang, vt.cong) });
    }
    if let Some(fw) = d.get(vt.firmware..vt.firmware + 5) {
        let s: String = fw.iter().filter(|b| b.is_ascii_graphic()).map(|b| *b as char).collect();
        if !s.is_empty() {
            ra.push(SuKien::Firmware(s));
        }
    }
    // Soundcore: 0 chống ồn, 1 xuyên âm, 2 bình thường → app: 1 chống ồn, 2 xuyên âm, 0 tắt
    match vt.che_do.and_then(lay) {
        Some(0) => ra.push(SuKien::ChongOn(1)),
        Some(1) => ra.push(SuKien::ChongOn(2)),
        Some(2) => ra.push(SuKien::ChongOn(0)),
        _ => {}
    }
    ra
}

pub struct Soundcore {
    mau: MauSc,
    tach: TachGoi,
}

impl Soundcore {
    pub fn new(mau: MauSc) -> Self {
        Soundcore { mau, tach: TachGoi::default() }
    }
}

impl BoDieuKhien for Soundcore {
    fn ten_hang(&self) -> &'static str {
        "Soundcore"
    }

    fn uuid(&self) -> u128 {
        UUID_SPP
    }

    /// Ưu tiên dịch vụ riêng của Soundcore nếu tai nghe khai, không thì SPP chuẩn.
    fn chon_uuid(&mut self, dich_vu: &[u128]) -> u128 {
        dich_vu.iter().copied().find(|u| u >> 20 == UUID_RIENG_DAU).unwrap_or(UUID_SPP)
    }

    fn get_ban_dau(&self) -> Vec<Vec<u8>> {
        dung_khung(LENH_TRANG_THAI, &[]).into_iter().collect()
    }

    fn get_pin(&self) -> Vec<Vec<u8>> {
        self.get_ban_dau()
    }

    fn tach(&mut self, byte: &[u8]) -> Vec<SuKien> {
        let mau = self.mau;
        self.tach.day(byte).iter().flat_map(|g| giai_ma(mau, g)).collect()
    }

    fn dung_lenh(&self, _lenh: &Lenh) -> Result<Vec<Vec<u8>>, String> {
        Err(super::CHUA_THU.into())
    }

    fn kha_nang(&self) -> KhaNang {
        let vt = vi_tri(self.mau);
        KhaNang {
            hang: "Soundcore".into(),
            cong_tac: Vec::new(),
            chong_on: if vt.che_do.is_some() {
                lua_chon(&[(0, "Tắt"), (1, "Chống ồn"), (2, "Xuyên âm")])
            } else {
                Vec::new()
            },
            muc_chong_on: Vec::new(),
            eq: KieuEq::Khong,
            phim: None,
            tim: KieuTim::Khong,
            co_pin_hop: vt.hop.is_some(),
            mot_pin: vt.pin.len() == 1,
            chi_doc: true,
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

    /// Dựng khung như tai nghe gửi lên.
    fn khung_nhan(lenh: [u8; 2], du_lieu: &[u8]) -> Vec<u8> {
        let mut v = DAU_NHAN.to_vec();
        v.extend_from_slice(&lenh);
        v.extend_from_slice(&((9 + du_lieu.len() + 1) as u16).to_le_bytes());
        v.extend_from_slice(du_lieu);
        v.push(tong(&v));
        v
    }

    #[test]
    fn khung_hoi_trang_thai_dung_mau() {
        // khung mẫu trong tài liệu PairFree
        assert_eq!(dung_khung(LENH_TRANG_THAI, &[]).unwrap(), hex("08 EE 00 00 00 01 01 0A 00 02"));
        assert!(dung_khung([0x06, 0x81], &[0, 1]).is_err());
        assert!(dung_khung([0x01, 0x03], &[]).is_err());
    }

    #[test]
    fn nhan_mau_theo_ten() {
        assert_eq!(nhan_dien("soundcore R50i NC"), Some(MauSc::A3959));
        assert_eq!(nhan_dien("Soundcore R50i"), Some(MauSc::A3949));
        assert_eq!(nhan_dien("Soundcore P30i"), Some(MauSc::A3959));
        assert_eq!(nhan_dien("Soundcore R60i NC"), Some(MauSc::D1202));
        assert_eq!(nhan_dien("Soundcore P31i"), Some(MauSc::D1202));
        assert_eq!(nhan_dien("Soundcore P40i"), Some(MauSc::A3955));
        assert_eq!(nhan_dien("Soundcore Liberty 4 NC"), Some(MauSc::A3947));
        assert_eq!(nhan_dien("Soundcore Q20I"), Some(MauSc::A3004));
        assert_eq!(nhan_dien("Soundcore Life Q30"), Some(MauSc::A3028));
        assert_eq!(nhan_dien("Soundcore Liberty 4"), None);
        assert_eq!(nhan_dien("R50i NC"), None);
    }

    #[test]
    fn chon_dich_vu_rieng_neu_co() {
        let mut s = Soundcore::new(MauSc::A3949);
        let rieng = 0x0cf1_2d31_fac3_4553_bd80_d683_2e7b_394b_u128;
        assert_eq!(s.chon_uuid(&[UUID_SPP, rieng]), rieng);
        assert_eq!(s.chon_uuid(&[UUID_SPP]), UUID_SPP);
        assert_eq!(s.chon_uuid(&[]), UUID_SPP);
    }

    #[test]
    fn giai_ma_r50i_nc() {
        let mut d = vec![0u8; 91];
        d[0] = 1;
        d[1] = 1;
        d[2] = 8; // trái 8/10
        d[3] = 0xFF; // phải không ở gần
        d[6..11].copy_from_slice(b"01.64");
        d[64] = 1; // xuyên âm
        let mut s = Soundcore::new(MauSc::A3959);
        let ks = s.tach(&khung_nhan(LENH_TRANG_THAI, &d));
        assert!(ks.contains(&SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(80) }));
        assert!(ks.contains(&SuKien::Pin { ben: BenPin::Phai, phan_tram: None }));
        assert!(ks.contains(&SuKien::Firmware("01.64".into())));
        assert!(ks.contains(&SuKien::ChongOn(2)));
        assert!(!ks.iter().any(|k| matches!(k, SuKien::Pin { ben: BenPin::Hop, .. })));
        let kn = s.kha_nang();
        assert!(kn.chi_doc && !s.cho_ghi() && !kn.co_pin_hop && !kn.mot_pin);
        assert!(s.dung_lenh(&Lenh::ChongOn(1)).is_err());
    }

    #[test]
    fn giai_ma_r60i_nc_pin_cong_mot() {
        let mut d = vec![0u8; 139];
        d[2] = 9; // (9+1)/10
        d[3] = 4;
        d[37] = 3; // hộp 4/10
        d[119] = 2; // bình thường
        let ks = giai_ma(MauSc::D1202, &Goi { lenh: LENH_TRANG_THAI, du_lieu: d });
        assert!(ks.contains(&SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(100) }));
        assert!(ks.contains(&SuKien::Pin { ben: BenPin::Phai, phan_tram: Some(50) }));
        assert!(ks.contains(&SuKien::Pin { ben: BenPin::Hop, phan_tram: Some(40) }));
        assert!(ks.contains(&SuKien::ChongOn(0)));
    }

    #[test]
    fn giai_ma_q20i_mot_pin() {
        let mut d = vec![0u8; 41];
        d[0] = 3; // 3/5
        d[2..7].copy_from_slice(b"02.10");
        d[35] = 0; // chống ồn
        let s = Soundcore::new(MauSc::A3004);
        let ks = giai_ma(MauSc::A3004, &Goi { lenh: LENH_TRANG_THAI, du_lieu: d });
        assert_eq!(ks.iter().filter(|k| matches!(k, SuKien::Pin { .. })).count(), 1);
        assert!(ks.contains(&SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(60) }));
        assert!(ks.contains(&SuKien::ChongOn(1)));
        assert!(s.kha_nang().mot_pin);
        // Life Q30 chưa rõ byte chế độ: không hiện chống ồn
        assert!(Soundcore::new(MauSc::A3028).kha_nang().chong_on.is_empty());
    }

    #[test]
    fn tach_dinh_lien_dut_doan_rac_va_sai_tong() {
        let a = khung_nhan(LENH_TRANG_THAI, &[1, 1, 5, 5]);
        let b = khung_nhan([0x01, 0x03], &[4, 4]);
        let mut luong = vec![0x00, 0x09, 0xFF];
        luong.extend(&a);
        luong.extend([0x12]);
        luong.extend(&b);
        let gs = TachGoi::default().day(&luong);
        assert_eq!(gs.iter().map(|g| g.lenh).collect::<Vec<_>>(), vec![LENH_TRANG_THAI, [0x01, 0x03]]);

        let mut t = TachGoi::default();
        let mut ra = Vec::new();
        for x in a.iter().chain(b.iter()) {
            ra.extend(t.day(&[*x]));
        }
        assert_eq!(ra.len(), 2);

        let mut hong = a.clone();
        *hong.last_mut().unwrap() ^= 0xFF;
        hong.extend(&b);
        let gs = TachGoi::default().day(&hong);
        assert_eq!(gs.len(), 1);
        assert_eq!(gs[0].lenh, [0x01, 0x03]);
        // gói khác lệnh trạng thái thì không sinh sự kiện
        assert!(giai_ma(MauSc::A3959, &gs[0]).is_empty());
    }
}
