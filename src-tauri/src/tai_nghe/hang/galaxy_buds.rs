//! Bộ điều khiển Samsung Galaxy Buds (Buds+, Live, Pro, Buds2, Buds2 Pro, FE, Core, Buds3, Buds3 Pro, Buds3 FE,
//! Buds4, Buds4 Pro). Giao thức lấy từ mã nguồn GalaxyBudsClient (GPL-3.0), chỉ dùng thông tin giao thức.
//! Buds Pro đã thử thật đủ lệnh; các mẫu khác chỉ đọc (pin, chống ồn, EQ) tới khi có người thử.
//! Buds đời đầu (2019) dùng khung khác (FE/EE) nên chưa nhận.
//!
//! Khung: `FD | header u16 LE | id | payload | crc16 LE | DD`. Header: 10 bit thấp = 1 + len(payload) + 2,
//! bit 0x1000 do tai nghe đặt khi gửi lên máy, bit 0x2000 = mảnh (không dùng). CRC-16/XMODEM trên `[id] + payload`.

use super::{BenPin, Ben, BoDieuKhien, CongTac, KhaNang, KieuEq, KieuTim, Lenh, MucCheDo, PhimNang, SuKien, UUID_SPP, lua_chon};

const SOM: u8 = 0xFD;
const EOM: u8 = 0xDD;
const TOI_DA: usize = 0x3FF;
const KICH_THUOC_TOI_DA: usize = 0x100;

/// Tai nghe xác nhận lệnh: [mã lệnh, giá trị vừa đặt...] (đo trên Buds Pro thật).
const ID_XAC_NHAN: u8 = 0x42;
const ID_TRANG_THAI: u8 = 0x60;
const ID_TRANG_THAI_MO_RONG: u8 = 0x61;
const ID_CHONG_ON_BAO: u8 = 0x77;
const ID_CHONG_ON: u8 = 0x78;
/// Mức chống ồn: 0 thấp, 1 cao.
const ID_MUC_CHONG_ON: u8 = 0x83;
/// Mức xuyên âm 0–3 (Buds Pro tối đa 3).
const ID_MUC_XUYEN_AM: u8 = 0x84;
const ID_EQ: u8 = 0x86;
const CHE_DO_CHONG_ON: u8 = 1;
const CHE_DO_XUYEN_AM: u8 = 2;
const ID_THONG_TIN_MAY: u8 = 0x88;
const ID_KHOA_CAM_UNG: u8 = 0x90;
const ID_PHIM_GIU: u8 = 0x92;
const ID_TIM_BAT: u8 = 0xA0;
const ID_TIM_TAT: u8 = 0xA1;

/// Mã được phép gửi. Mọi mã khác bị từ chối ở `dung_goi`.
const GUI_CHO_PHEP: [u8; 9] = [ID_CHONG_ON, ID_MUC_CHONG_ON, ID_MUC_XUYEN_AM, ID_EQ, ID_THONG_TIN_MAY, ID_KHOA_CAM_UNG, ID_PHIM_GIU, ID_TIM_BAT, ID_TIM_TAT];

/// Dịch vụ SPP riêng của Samsung từ Buds2 trở đi (Buds+, Live, Pro dùng SPP chuẩn).
const UUID_MOI: u128 = 0x2e73_a4ad_332d_41fc_90e2_16be_f065_23f2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MauBuds {
    Plus,
    Live,
    Pro,
    Buds2,
    Buds2Pro,
    Fe,
    Core,
    Buds3,
    Buds3Pro,
    Buds3Fe,
    Buds4,
    Buds4Pro,
}

/// Xét theo thứ tự: tên dài trước để "buds2 pro" không lọt vào "buds2".
const TEN_MAU: [(&str, MauBuds); 12] = [
    ("buds4 pro", MauBuds::Buds4Pro),
    ("buds4", MauBuds::Buds4),
    ("buds3 pro", MauBuds::Buds3Pro),
    ("buds3 fe", MauBuds::Buds3Fe),
    ("buds3", MauBuds::Buds3),
    ("buds2 pro", MauBuds::Buds2Pro),
    ("buds2", MauBuds::Buds2),
    ("buds fe", MauBuds::Fe),
    ("buds core", MauBuds::Core),
    ("buds pro", MauBuds::Pro),
    ("buds live", MauBuds::Live),
    ("buds+", MauBuds::Plus),
];

pub fn nhan_dien(ten: &str) -> Option<MauBuds> {
    let t = ten.to_lowercase();
    if !t.contains("galaxy buds") {
        return None;
    }
    TEN_MAU.iter().find(|(k, _)| t.contains(k)).map(|(_, m)| *m)
}

/// CRC-16/XMODEM: đa thức 0x1021, khởi tạo 0, không đảo bit, không XOR cuối.
pub fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { (crc << 1) ^ 0x1021 } else { crc << 1 };
        }
    }
    crc
}

/// Dựng khung gửi đi; từ chối mã ngoài danh sách trắng.
pub fn dung_goi(id: u8, payload: &[u8]) -> Result<Vec<u8>, String> {
    if !GUI_CHO_PHEP.contains(&id) {
        return Err(format!("Lệnh {id:02X} không nằm trong danh sách cho phép."));
    }
    let kich_thuoc = 1 + payload.len() + 2;
    if kich_thuoc > TOI_DA {
        return Err("Dữ liệu lệnh quá dài.".into());
    }
    let mut v = vec![SOM, (kich_thuoc & 0xFF) as u8, (kich_thuoc >> 8) as u8, id];
    v.extend_from_slice(payload);
    let mut crc_in = vec![id];
    crc_in.extend_from_slice(payload);
    v.extend_from_slice(&crc16(&crc_in).to_le_bytes());
    v.push(EOM);
    Ok(v)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goi {
    pub id: u8,
    pub payload: Vec<u8>,
}

/// Gom byte thành gói; chịu được gói đứt đoạn, dính liền, rác xen giữa, gói sai CRC.
#[derive(Default)]
pub struct TachGoi {
    dem: Vec<u8>,
}

impl TachGoi {
    pub fn day(&mut self, byte: &[u8]) -> Vec<Goi> {
        self.dem.extend_from_slice(byte);
        let mut ra = Vec::new();
        loop {
            match self.dem.iter().position(|b| *b == SOM) {
                Some(0) => {}
                Some(i) => {
                    self.dem.drain(..i);
                }
                None => {
                    self.dem.clear();
                    break;
                }
            }
            if self.dem.len() < 3 {
                break;
            }
            let kich_thuoc = (u16::from_le_bytes([self.dem[1], self.dem[2]]) as usize) & TOI_DA;
            // bit 12-15 của header là cờ/bộ đếm cuốn chiếu nên chỉ che đi; gói thật ngắn, kích thước lớn là rác
            if !(3..=KICH_THUOC_TOI_DA).contains(&kich_thuoc) {
                self.dem.remove(0);
                continue;
            }
            let tong = 3 + kich_thuoc + 1;
            if self.dem.len() < tong {
                break;
            }
            let thuc = &self.dem[3..3 + kich_thuoc];
            let (du_lieu, crc) = thuc.split_at(kich_thuoc - 2);
            let hop_le = self.dem[tong - 1] == EOM && crc16(du_lieu).to_le_bytes() == [crc[0], crc[1]];
            if hop_le {
                ra.push(Goi { id: du_lieu[0], payload: du_lieu[1..].to_vec() });
                self.dem.drain(..tong);
            } else {
                // 0xFD có thể chỉ là byte dữ liệu: bỏ nó đi và tìm đầu gói kế
                self.dem.remove(0);
            }
        }
        ra
    }
}

fn pin(v: u8) -> Option<u8> {
    if v <= 100 { Some(v) } else { None }
}

/// Giải mã 0x60 (trạng thái cơ bản) và 0x61 (mở rộng). Mẫu chưa thử chỉ lấy pin, chống ồn, EQ.
pub fn giai_ma(m: MauBuds, g: &Goi) -> Vec<SuKien> {
    let p = &g.payload;
    let mut ra = Vec::new();
    match g.id {
        ID_TRANG_THAI if p.len() >= 7 => {
            ra.push(SuKien::Pin { ben: BenPin::Trai, phan_tram: pin(p[1]) });
            ra.push(SuKien::Pin { ben: BenPin::Phai, phan_tram: pin(p[2]) });
            ra.push(SuKien::Pin { ben: BenPin::Hop, phan_tram: pin(p[6]) });
        }
        ID_TRANG_THAI_MO_RONG if m != MauBuds::Pro && p.len() >= 13 => {
            ra.push(SuKien::Pin { ben: BenPin::Trai, phan_tram: pin(p[2]) });
            ra.push(SuKien::Pin { ben: BenPin::Phai, phan_tram: pin(p[3]) });
            ra.push(SuKien::Pin { ben: BenPin::Hop, phan_tram: pin(p[7]) });
            match m {
                // Buds+: [8] bật xuyên âm, [11] EQ; không có chống ồn
                MauBuds::Plus => {
                    ra.push(SuKien::ChongOn(if p[8] != 0 { CHE_DO_XUYEN_AM } else { 0 }));
                    ra.push(SuKien::EqPreset(p[11]));
                }
                // Buds Live: [9] EQ, [12] bật chống ồn; không có xuyên âm
                MauBuds::Live => {
                    ra.push(SuKien::EqPreset(p[9]));
                    ra.push(SuKien::ChongOn(if p[12] != 0 { CHE_DO_CHONG_ON } else { 0 }));
                }
                _ => {
                    ra.push(SuKien::EqPreset(p[9]));
                    ra.push(SuKien::ChongOn(p[12]));
                }
            }
        }
        ID_TRANG_THAI_MO_RONG if p.len() >= 13 => {
            ra.push(SuKien::Pin { ben: BenPin::Trai, phan_tram: pin(p[2]) });
            ra.push(SuKien::Pin { ben: BenPin::Phai, phan_tram: pin(p[3]) });
            ra.push(SuKien::Pin { ben: BenPin::Hop, phan_tram: pin(p[7]) });
            ra.push(SuKien::EqPreset(p[9]));
            ra.push(SuKien::CheDo { khoa: "khoa_cam_ung", bat: p[10] == 0 });
            ra.push(SuKien::Phim(vec![(1, p[11] >> 4), (2, p[11] & 0x0F)]));
            ra.push(SuKien::ChongOn(p[12]));
            if p.len() >= 25 {
                ra.push(SuKien::MucChongOn { che_do: CHE_DO_XUYEN_AM, muc: p[23] });
                ra.push(SuKien::MucChongOn { che_do: CHE_DO_CHONG_ON, muc: p[24] });
            }
        }
        // Buds+ và Live báo đổi chế độ bằng mã khác nên chỉ nhận 0x77 từ Pro trở đi
        ID_CHONG_ON_BAO if !p.is_empty() && !matches!(m, MauBuds::Plus | MauBuds::Live) => ra.push(SuKien::ChongOn(p[0])),
        // 0x42 kèm giá trị tai nghe thực sự đang dùng: chống ồn bị từ chối (tai không đeo) thì vẫn trả 00
        ID_XAC_NHAN if p.len() >= 2 => match p[0] {
            ID_CHONG_ON => ra.push(SuKien::ChongOn(p[1])),
            ID_MUC_CHONG_ON => ra.push(SuKien::MucChongOn { che_do: CHE_DO_CHONG_ON, muc: p[1] }),
            ID_MUC_XUYEN_AM => ra.push(SuKien::MucChongOn { che_do: CHE_DO_XUYEN_AM, muc: p[1] }),
            ID_EQ => ra.push(SuKien::EqPreset(p[1])),
            ID_KHOA_CAM_UNG => ra.push(SuKien::CheDo { khoa: "khoa_cam_ung", bat: p[1] == 0 }),
            ID_PHIM_GIU if p.len() >= 3 => ra.push(SuKien::Phim(vec![(1, p[1]), (2, p[2])])),
            _ => {}
        },
        _ => {}
    }
    ra
}

pub struct GalaxyBuds {
    mau: MauBuds,
    tach: TachGoi,
    /// Hành động chạm-giữ hiện tại của (trái, phải); lệnh đặt một bên phải gửi kèm bên kia.
    giu: Option<(u8, u8)>,
}

impl GalaxyBuds {
    pub fn new(mau: MauBuds) -> Self {
        GalaxyBuds { mau, tach: TachGoi::default(), giu: None }
    }
}

fn cong_tac_khoa() -> CongTac {
    CongTac {
        khoa: "khoa_cam_ung".into(),
        tieu_de: "Khóa cảm ứng".into(),
        phu: "Chạm vào tai nghe không làm gì.".into(),
        bieu_tuong: "khoa".into(),
        mau: "gray".into(),
        canh_bao: None,
        canh_bao_tat: None,
    }
}

impl BoDieuKhien for GalaxyBuds {
    fn ten_hang(&self) -> &'static str {
        "Samsung"
    }

    fn uuid(&self) -> u128 {
        match self.mau {
            MauBuds::Plus | MauBuds::Live | MauBuds::Pro => UUID_SPP,
            _ => UUID_MOI,
        }
    }

    /// Theo dịch vụ mẫu đó vẫn dùng; tai nghe không khai thì thử dịch vụ còn lại.
    fn chon_uuid(&mut self, dich_vu: &[u128]) -> u128 {
        let u = self.uuid();
        if dich_vu.is_empty() || dich_vu.contains(&u) {
            u
        } else if dich_vu.contains(&UUID_MOI) {
            UUID_MOI
        } else if dich_vu.contains(&UUID_SPP) {
            UUID_SPP
        } else {
            u
        }
    }

    /// Tai nghe tự báo trạng thái khi nối, không có lệnh GET.
    fn get_ban_dau(&self) -> Vec<Vec<u8>> {
        Vec::new()
    }

    fn get_pin(&self) -> Vec<Vec<u8>> {
        Vec::new()
    }

    fn tach(&mut self, byte: &[u8]) -> Vec<SuKien> {
        let mut ra = Vec::new();
        for g in self.tach.day(byte) {
            let ks = giai_ma(self.mau, &g);
            for k in &ks {
                if let SuKien::Phim(v) = k {
                    self.giu = Some((v[0].1, v[1].1));
                }
            }
            ra.extend(ks);
        }
        ra
    }

    fn dung_lenh(&self, lenh: &Lenh) -> Result<Vec<Vec<u8>>, String> {
        match lenh {
            Lenh::ChongOn(m) if *m <= 2 => Ok(vec![dung_goi(ID_CHONG_ON, &[*m])?]),
            Lenh::MucChongOn { che_do: CHE_DO_CHONG_ON, muc } if *muc <= 1 => Ok(vec![dung_goi(ID_MUC_CHONG_ON, &[*muc])?]),
            Lenh::MucChongOn { che_do: CHE_DO_XUYEN_AM, muc } if *muc <= 3 => Ok(vec![dung_goi(ID_MUC_XUYEN_AM, &[*muc])?]),
            Lenh::EqPreset(p) if *p <= 5 => Ok(vec![dung_goi(ID_EQ, &[*p])?]),
            Lenh::CheDo(k, khoa) if k == "khoa_cam_ung" => {
                // byte đầu là "cho phép chạm", các byte sau là từng kiểu chạm
                let c = if *khoa { 0 } else { 1 };
                Ok(vec![dung_goi(ID_KHOA_CAM_UNG, &[c, c, c, c, c])?])
            }
            Lenh::Phim(cu_chi, hanh) => {
                if !(1..=2).contains(cu_chi) || !(1..=3).contains(hanh) {
                    return Err("Cử chỉ hoặc hành động không hợp lệ.".into());
                }
                // phải gửi cả hai bên nên cần giá trị bên kia từ trạng thái tai nghe đã báo
                let (t, p) = self.giu.ok_or("Chưa đọc được cài đặt chạm-giữ của tai nghe. Thử lại sau vài giây.")?;
                let (t, p) = if *cu_chi == 1 { (*hanh, p) } else { (t, *hanh) };
                Ok(vec![dung_goi(ID_PHIM_GIU, &[t, p])?])
            }
            Lenh::Tim { ben: Ben::Hai, bat } => Ok(vec![dung_goi(if *bat { ID_TIM_BAT } else { ID_TIM_TAT }, &[])?]),
            Lenh::Tim { .. } => Err("Tai nghe này chỉ kêu cả hai bên cùng lúc.".into()),
            _ => Err("Tai nghe này không hỗ trợ lệnh đó.".into()),
        }
    }

    fn kiem_tra(&self, lenh: &Lenh) -> Result<(), String> {
        match lenh {
            // chưa có trạng thái nên chỉ kiểm khoảng giá trị
            Lenh::Phim(c, h) if (1..=2).contains(c) && (1..=3).contains(h) => Ok(()),
            Lenh::Phim(..) => Err("Cử chỉ hoặc hành động không hợp lệ.".into()),
            _ => self.dung_lenh(lenh).map(|_| ()),
        }
    }

    /// Nếu nối xong mà tai nghe im lặng thì báo thông tin máy khách, giống app Samsung (loại 1 = Samsung, SDK 34).
    fn goi_khi_im(&self) -> Vec<Vec<u8>> {
        dung_goi(ID_THONG_TIN_MAY, &[1, 1, 34]).into_iter().collect()
    }

    fn kha_nang(&self) -> KhaNang {
        let eq = KieuEq::Preset {
            ds: lua_chon(&[(0, "Tắt"), (1, "Tăng âm trầm"), (2, "Êm dịu"), (3, "Sôi động"), (4, "Trong trẻo"), (5, "Tăng âm cao")]),
        };
        if self.mau != MauBuds::Pro {
            let chong_on = match self.mau {
                MauBuds::Plus => lua_chon(&[(0, "Tắt"), (CHE_DO_XUYEN_AM, "Xuyên âm")]),
                MauBuds::Live => lua_chon(&[(0, "Tắt"), (CHE_DO_CHONG_ON, "Chống ồn")]),
                MauBuds::Buds4 | MauBuds::Buds4Pro => {
                    lua_chon(&[(0, "Tắt"), (CHE_DO_CHONG_ON, "Chống ồn"), (CHE_DO_XUYEN_AM, "Xuyên âm"), (3, "Thích ứng")])
                }
                _ => lua_chon(&[(0, "Tắt"), (CHE_DO_CHONG_ON, "Chống ồn"), (CHE_DO_XUYEN_AM, "Xuyên âm")]),
            };
            return KhaNang {
                hang: "Samsung".into(),
                cong_tac: Vec::new(),
                chong_on,
                muc_chong_on: Vec::new(),
                eq,
                phim: None,
                tim: KieuTim::Khong,
                co_pin_hop: true,
                mot_pin: false,
                chi_doc: true,
                la_loa: false,
                den: None,
            };
        }
        KhaNang {
            hang: "Samsung".into(),
            cong_tac: vec![cong_tac_khoa()],
            chong_on: lua_chon(&[(0, "Tắt"), (CHE_DO_CHONG_ON, "Chống ồn"), (CHE_DO_XUYEN_AM, "Xuyên âm")]),
            muc_chong_on: vec![
                MucCheDo { che_do: CHE_DO_CHONG_ON, ten: "Mức chống ồn".into(), ds: lua_chon(&[(0, "Thấp"), (1, "Cao")]) },
                MucCheDo {
                    che_do: CHE_DO_XUYEN_AM,
                    ten: "Mức xuyên âm".into(),
                    ds: lua_chon(&[(0, "Nhỏ"), (1, "Vừa"), (2, "To"), (3, "Rất to")]),
                },
            ],
            eq,
            phim: Some(PhimNang {
                cu_chi: lua_chon(&[(1, "Chạm giữ, tai trái"), (2, "Chạm giữ, tai phải")]),
                hanh_dong: lua_chon(&[(1, "Trợ lý giọng nói"), (2, "Đổi chế độ chống ồn"), (3, "Âm lượng")]),
            }),
            tim: KieuTim::CaHai,
            co_pin_hop: true,
            mot_pin: false,
            chi_doc: false,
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

    #[test]
    fn crc_gia_tri_chuan() {
        assert_eq!(crc16(b"123456789"), 0x31C3);
        assert_eq!(crc16(&[]), 0);
        // gói thật nằm trong chú thích của GalaxyBudsClient (Utils/Crc16.cs): 2 byte CRC cuối ghi little-endian
        let mau = hex("61 02 00 4B 5F 01 00 00 00 01 05 00 02 00 13 0F F3");
        assert_eq!(crc16(&mau[..15]).to_le_bytes(), [mau[15], mau[16]]);
    }

    #[test]
    fn dung_khoa_cam_ung_hop_voi_vi_du() {
        // payload 5 byte toàn 0. Tài liệu kế hoạch ghi CRC "8E A8" nhưng thuật toán (đúng giá trị chuẩn và
        // đúng gói mẫu thật) cho A4 CE, nên khung chuẩn là FD 08 00 90 00 00 00 00 00 A4 CE DD.
        let k = dung_goi(ID_KHOA_CAM_UNG, &[0, 0, 0, 0, 0]).unwrap();
        assert_eq!(&k[..9], &hex("FD 08 00 90 00 00 00 00 00")[..]);
        assert_eq!(k.last(), Some(&0xDD));
        // ghi nhận CRC thật của thuật toán để các lần sau phát hiện lệch
        let crc = crc16(&[0x90, 0, 0, 0, 0, 0]);
        assert_eq!(&k[9..11], &crc.to_le_bytes());
        assert_eq!(&k[9..], &hex("A4 CE DD")[..]);
    }

    #[test]
    fn dung_goi_tu_choi_ma_la() {
        assert!(dung_goi(0x00, &[]).is_err());
        assert!(dung_goi(0x63, &[]).is_err());
        assert!(dung_goi(0xA2, &[1, 1]).is_err());
        assert!(dung_goi(ID_CHONG_ON, &[1]).is_ok());
    }

    fn goi_tu(id: u8, payload: &[u8]) -> Vec<u8> {
        // dựng như tai nghe gửi: header có bit 0x1000
        let n = 1 + payload.len() + 2;
        let mut v = vec![SOM, (n & 0xFF) as u8, ((n >> 8) as u8) | 0x10, id];
        v.extend_from_slice(payload);
        let mut c = vec![id];
        c.extend_from_slice(payload);
        v.extend_from_slice(&crc16(&c).to_le_bytes());
        v.push(EOM);
        v
    }

    fn payload_61() -> Vec<u8> {
        let mut p = vec![0u8; 40];
        p[0] = 10; // phiên bản
        p[2] = 89; // pin trái
        p[3] = 94; // pin phải
        p[6] = 0x13; // trái đeo (1), phải trong hộp (3)
        p[7] = 100; // pin hộp
        p[9] = 3; // EQ: Sôi động
        p[10] = 0; // 0 = cảm ứng bị khóa (1 = đang bật), đo trên tai nghe thật
        p[11] = 0x22; // giữ: chống ồn cả hai bên
        p[12] = 2; // xuyên âm
        p
    }

    #[test]
    fn giai_ma_trang_thai_mo_rong() {
        let ks = TachGoi::default().day(&goi_tu(ID_TRANG_THAI_MO_RONG, &payload_61()));
        assert_eq!(ks.len(), 1);
        let s = giai_ma(MauBuds::Pro, &ks[0]);
        assert!(s.contains(&SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(89) }));
        assert!(s.contains(&SuKien::Pin { ben: BenPin::Phai, phan_tram: Some(94) }));
        assert!(s.contains(&SuKien::Pin { ben: BenPin::Hop, phan_tram: Some(100) }));
        assert!(s.contains(&SuKien::EqPreset(3)));
        assert!(s.contains(&SuKien::CheDo { khoa: "khoa_cam_ung", bat: true }));
        assert!(s.contains(&SuKien::Phim(vec![(1, 2), (2, 2)])));
        assert!(s.contains(&SuKien::ChongOn(2)));
    }

    #[test]
    fn xac_nhan_lenh_do_that() {
        // khung xác nhận thật: EQ 01, khóa hết cảm ứng, chạm giữ trái = âm lượng
        let eq = giai_ma(MauBuds::Pro, &Goi { id: ID_XAC_NHAN, payload: vec![0x86, 0x01] });
        assert_eq!(eq, vec![SuKien::EqPreset(1)]);
        let khoa = giai_ma(MauBuds::Pro, &Goi { id: ID_XAC_NHAN, payload: vec![0x90, 0, 0, 0, 0, 0] });
        assert_eq!(khoa, vec![SuKien::CheDo { khoa: "khoa_cam_ung", bat: true }]);
        let phim = giai_ma(MauBuds::Pro, &Goi { id: ID_XAC_NHAN, payload: vec![0x92, 0x03, 0x02] });
        assert_eq!(phim, vec![SuKien::Phim(vec![(1, 3), (2, 2)])]);
        // chống ồn: tai nghe trả chế độ thật sau lệnh (không đeo thì từ chối, trả 00)
        let on = giai_ma(MauBuds::Pro, &Goi { id: ID_XAC_NHAN, payload: vec![0x78, 0x00] });
        assert_eq!(on, vec![SuKien::ChongOn(0)]);
        let muc = giai_ma(MauBuds::Pro, &Goi { id: ID_XAC_NHAN, payload: vec![0x83, 0x01] });
        assert_eq!(muc, vec![SuKien::MucChongOn { che_do: CHE_DO_CHONG_ON, muc: 1 }]);
        let muc = giai_ma(MauBuds::Pro, &Goi { id: ID_XAC_NHAN, payload: vec![0x84, 0x02] });
        assert_eq!(muc, vec![SuKien::MucChongOn { che_do: CHE_DO_XUYEN_AM, muc: 2 }]);
    }

    #[test]
    fn giai_ma_gui_that_tu_buds_pro() {
        // 0x61 thật bắt từ Galaxy Buds Pro; header có bit đếm cuốn chiếu 0x4000
        let p = hex("0A 02 64 64 01 00 22 39 00 00 01 22 00 00 2B 01 2B 01 03 00 03 66 00 01 00 00 00 01 00 10 00 00 00 00 11 02 01 00");
        let mut g = vec![SOM, 0x29, 0x40, ID_TRANG_THAI_MO_RONG];
        g.extend(&p);
        let mut c = vec![ID_TRANG_THAI_MO_RONG];
        c.extend(&p);
        g.extend(crc16(&c).to_le_bytes());
        g.push(EOM);
        let ks = TachGoi::default().day(&g);
        assert_eq!(ks.len(), 1);
        let s = giai_ma(MauBuds::Pro, &ks[0]);
        assert!(s.contains(&SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(100) }));
        assert!(s.contains(&SuKien::Pin { ben: BenPin::Hop, phan_tram: Some(57) }));
        assert!(s.contains(&SuKien::EqPreset(0)));
        assert!(s.contains(&SuKien::CheDo { khoa: "khoa_cam_ung", bat: false }));
        assert!(s.contains(&SuKien::Phim(vec![(1, 2), (2, 2)])));
        assert!(s.contains(&SuKien::ChongOn(0)));
        // [23] mức xuyên âm, [24] mức chống ồn
        assert!(s.contains(&SuKien::MucChongOn { che_do: CHE_DO_XUYEN_AM, muc: 1 }));
        assert!(s.contains(&SuKien::MucChongOn { che_do: CHE_DO_CHONG_ON, muc: 0 }));
    }

    #[test]
    fn giai_ma_trang_thai_co_ban_va_chong_on() {
        let ks = TachGoi::default().day(&goi_tu(ID_TRANG_THAI, &[10, 80, 70, 1, 0, 0x11, 55]));
        let s = giai_ma(MauBuds::Pro, &ks[0]);
        assert!(s.contains(&SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(80) }));
        assert!(s.contains(&SuKien::Pin { ben: BenPin::Phai, phan_tram: Some(70) }));
        assert!(s.contains(&SuKien::Pin { ben: BenPin::Hop, phan_tram: Some(55) }));
        let ks = TachGoi::default().day(&goi_tu(ID_CHONG_ON_BAO, &[1]));
        assert_eq!(giai_ma(MauBuds::Pro, &ks[0]), vec![SuKien::ChongOn(1)]);
    }

    #[test]
    fn tach_dinh_lien_dut_doan_va_rac() {
        let a = goi_tu(ID_CHONG_ON_BAO, &[1]);
        let b = goi_tu(ID_TRANG_THAI, &[10, 80, 70, 1, 0, 0x11, 55]);
        // dính liền, có rác phía trước và giữa
        let mut luong = vec![0x00, 0xFD, 0x01];
        luong.extend(&a);
        luong.extend([0x12, 0x34]);
        luong.extend(&b);
        let ks = TachGoi::default().day(&luong);
        assert_eq!(ks.iter().map(|g| g.id).collect::<Vec<_>>(), vec![ID_CHONG_ON_BAO, ID_TRANG_THAI]);

        // đứt từng byte
        let mut t = TachGoi::default();
        let mut ra = Vec::new();
        for x in a.iter().chain(b.iter()) {
            ra.extend(t.day(&[*x]));
        }
        assert_eq!(ra.len(), 2);

        // sai CRC thì bỏ, gói đúng sau đó vẫn nhận được
        let mut hong = a.clone();
        let n = hong.len();
        hong[n - 2] ^= 0xFF;
        let mut luong = hong;
        luong.extend(&b);
        let ks = TachGoi::default().day(&luong);
        assert_eq!(ks.len(), 1);
        assert_eq!(ks[0].id, ID_TRANG_THAI);
    }

    #[test]
    fn lenh_va_gioi_han() {
        let g = GalaxyBuds::new(MauBuds::Pro);
        let k = g.dung_lenh(&Lenh::ChongOn(1)).unwrap();
        assert_eq!(&k[0][..4], &hex("FD 04 00 78")[..]);
        assert!(g.dung_lenh(&Lenh::ChongOn(3)).is_err());
        let k = g.dung_lenh(&Lenh::MucChongOn { che_do: CHE_DO_CHONG_ON, muc: 1 }).unwrap();
        assert_eq!(&k[0][..5], &hex("FD 04 00 83 01")[..]);
        let k = g.dung_lenh(&Lenh::MucChongOn { che_do: CHE_DO_XUYEN_AM, muc: 3 }).unwrap();
        assert_eq!(&k[0][..5], &hex("FD 04 00 84 03")[..]);
        assert!(g.dung_lenh(&Lenh::MucChongOn { che_do: CHE_DO_CHONG_ON, muc: 2 }).is_err());
        assert!(g.dung_lenh(&Lenh::MucChongOn { che_do: CHE_DO_XUYEN_AM, muc: 4 }).is_err());
        assert!(g.dung_lenh(&Lenh::MucChongOn { che_do: 0, muc: 0 }).is_err());
        assert!(g.dung_lenh(&Lenh::EqPreset(6)).is_err());
        assert!(g.dung_lenh(&Lenh::Tim { ben: Ben::Trai, bat: true }).is_err());
        let k = g.dung_lenh(&Lenh::Tim { ben: Ben::Hai, bat: true }).unwrap();
        assert_eq!(&k[0][..4], &hex("FD 03 00 A0")[..]);
        assert!(g.dung_lenh(&Lenh::CheDo("choi_game".into(), true)).is_err());
        assert!(g.dung_lenh(&Lenh::Phim(3, 1)).is_err());
        assert!(g.dung_lenh(&Lenh::Phim(1, 4)).is_err());
        // chưa có trạng thái: kiểm khoảng thì qua, dựng khung thì từ chối
        assert!(g.kiem_tra(&Lenh::Phim(1, 2)).is_ok());
        assert!(g.kiem_tra(&Lenh::Phim(1, 4)).is_err());
        assert!(g.dung_lenh(&Lenh::Phim(1, 2)).is_err());
    }

    #[test]
    fn phim_giu_gui_kem_ben_kia() {
        let mut g = GalaxyBuds::new(MauBuds::Pro);
        g.tach(&goi_tu(ID_TRANG_THAI_MO_RONG, &payload_61()));
        // đang là (2, 2); đổi tai trái sang âm lượng (3) thì phải gửi [3, 2]
        let k = g.dung_lenh(&Lenh::Phim(1, 3)).unwrap();
        assert_eq!(&k[0][3..6], &[ID_PHIM_GIU, 3, 2]);
        let k = g.dung_lenh(&Lenh::Phim(2, 1)).unwrap();
        assert_eq!(&k[0][3..6], &[ID_PHIM_GIU, 2, 1]);
    }

    #[test]
    fn nhan_dien_ten() {
        assert_eq!(nhan_dien("Galaxy Buds Pro (3A1B)"), Some(MauBuds::Pro));
        assert_eq!(nhan_dien("galaxy buds pro"), Some(MauBuds::Pro));
        assert_eq!(nhan_dien("Galaxy Buds2 Pro (1234)"), Some(MauBuds::Buds2Pro));
        assert_eq!(nhan_dien("Galaxy Buds2 (1234)"), Some(MauBuds::Buds2));
        assert_eq!(nhan_dien("Galaxy Buds FE (AB12)"), Some(MauBuds::Fe));
        assert_eq!(nhan_dien("Galaxy Buds Core"), Some(MauBuds::Core));
        assert_eq!(nhan_dien("Galaxy Buds3 Pro (77)"), Some(MauBuds::Buds3Pro));
        assert_eq!(nhan_dien("Galaxy Buds3 FE"), Some(MauBuds::Buds3Fe));
        assert_eq!(nhan_dien("Galaxy Buds3 (77)"), Some(MauBuds::Buds3));
        assert_eq!(nhan_dien("Galaxy Buds4 Pro"), Some(MauBuds::Buds4Pro));
        assert_eq!(nhan_dien("Galaxy Buds Live (C0)"), Some(MauBuds::Live));
        assert_eq!(nhan_dien("Galaxy Buds+ (9A)"), Some(MauBuds::Plus));
        // đời đầu dùng khung khác; tên khác hãng không nhận
        assert_eq!(nhan_dien("Galaxy Buds (1A2B)"), None);
        assert_eq!(nhan_dien("Buds Pro clone"), None);
    }

    #[test]
    fn chon_dich_vu_theo_mau() {
        let mut pro = GalaxyBuds::new(MauBuds::Pro);
        assert_eq!(pro.chon_uuid(&[UUID_SPP, UUID_MOI]), UUID_SPP);
        assert_eq!(pro.chon_uuid(&[UUID_MOI]), UUID_MOI);
        assert_eq!(pro.chon_uuid(&[]), UUID_SPP);
        let mut b2 = GalaxyBuds::new(MauBuds::Buds2);
        assert_eq!(b2.chon_uuid(&[UUID_SPP, UUID_MOI]), UUID_MOI);
        assert_eq!(b2.chon_uuid(&[]), UUID_MOI);
        assert_eq!(b2.chon_uuid(&[UUID_SPP]), UUID_SPP);
    }

    #[test]
    fn mau_chua_thu_chi_doc_pin_chong_on_eq() {
        let mut g = GalaxyBuds::new(MauBuds::Buds2Pro);
        let mut p = payload_61();
        p[10] = 0x80;
        p[12] = 1;
        let s = g.tach(&goi_tu(ID_TRANG_THAI_MO_RONG, &p));
        assert!(s.contains(&SuKien::Pin { ben: BenPin::Trai, phan_tram: Some(89) }));
        assert!(s.contains(&SuKien::Pin { ben: BenPin::Hop, phan_tram: Some(100) }));
        assert!(s.contains(&SuKien::EqPreset(3)));
        assert!(s.contains(&SuKien::ChongOn(1)));
        // khóa cảm ứng, phím của mẫu này khác Buds Pro nên chưa đọc
        assert!(!s.iter().any(|k| matches!(k, SuKien::CheDo { .. } | SuKien::Phim(_) | SuKien::MucChongOn { .. })));
        let kn = g.kha_nang();
        assert!(kn.chi_doc && !g.cho_ghi());
        assert!(kn.cong_tac.is_empty() && kn.phim.is_none() && kn.muc_chong_on.is_empty());
        assert!(GalaxyBuds::new(MauBuds::Pro).cho_ghi());
        assert_eq!(GalaxyBuds::new(MauBuds::Buds4).kha_nang().chong_on.len(), 4);
    }

    #[test]
    fn buds_plus_va_live() {
        let mut p = payload_61();
        p[8] = 1;
        p[11] = 2;
        let s = giai_ma(MauBuds::Plus, &Goi { id: ID_TRANG_THAI_MO_RONG, payload: p.clone() });
        assert!(s.contains(&SuKien::ChongOn(CHE_DO_XUYEN_AM)));
        assert!(s.contains(&SuKien::EqPreset(2)));
        p[12] = 1;
        let s = giai_ma(MauBuds::Live, &Goi { id: ID_TRANG_THAI_MO_RONG, payload: p });
        assert!(s.contains(&SuKien::ChongOn(CHE_DO_CHONG_ON)));
        assert!(s.contains(&SuKien::EqPreset(3)));
        assert!(giai_ma(MauBuds::Live, &Goi { id: ID_CHONG_ON_BAO, payload: vec![2] }).is_empty());
    }
}
