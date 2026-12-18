//! Giải bản ghi dịch vụ Bluetooth (SDP): danh sách UUID, kênh RFCOMM, tên dịch vụ, thông tin PnP (hãng, sản phẩm).

/// UUID gốc của Bluetooth: 0000xxxx-0000-1000-8000-00805F9B34FB.
const GOC: u128 = 0x0000_0000_0000_1000_8000_0080_5F9B_34FB;

pub fn tu_16(x: u32) -> u128 {
    (u128::from(x) << 96) | GOC
}

pub fn la_chuan(u: u128) -> bool {
    u & ((1u128 << 96) - 1) == GOC
}

/// Một phần tử dữ liệu SDP (chỉ các kiểu cần dùng).
#[derive(Debug, PartialEq)]
pub enum De {
    So(u64),
    Uuid(u128),
    Chu(String),
    Day(Vec<De>),
    Khac,
}

/// Đọc một phần tử ở đầu `b`, trả về phần tử và số byte đã đọc.
pub fn doc(b: &[u8]) -> Option<(De, usize)> {
    let dau = *b.first()?;
    let (kieu, co) = (dau >> 3, dau & 7);
    let (dai, bo_qua) = match co {
        _ if kieu == 0 => (0, 1),
        0..=4 => ([1usize, 2, 4, 8, 16][co as usize], 1),
        5 => (usize::from(*b.get(1)?), 2),
        6 => (usize::from(u16::from_be_bytes([*b.get(1)?, *b.get(2)?])), 3),
        _ => (u32::from_be_bytes(b.get(1..5)?.try_into().ok()?) as usize, 5),
    };
    let v = b.get(bo_qua..bo_qua + dai)?;
    let de = match kieu {
        1 | 2 if dai <= 8 => De::So(v.iter().fold(0u64, |a, x| (a << 8) | u64::from(*x))),
        3 => match dai {
            2 => De::Uuid(tu_16(u32::from(u16::from_be_bytes([v[0], v[1]])))),
            4 => De::Uuid(tu_16(u32::from_be_bytes(v.try_into().ok()?))),
            16 => De::Uuid(u128::from_be_bytes(v.try_into().ok()?)),
            _ => De::Khac,
        },
        4 | 8 => De::Chu(String::from_utf8_lossy(v).trim_end_matches('\0').to_string()),
        6 | 7 => {
            let mut ds = Vec::new();
            let mut i = 0;
            while i < v.len() {
                let (d, n) = doc(&v[i..])?;
                ds.push(d);
                i += n;
            }
            De::Day(ds)
        }
        _ => De::Khac,
    };
    Some((de, bo_qua + dai))
}

/// Thông tin PnP (dịch vụ 0x1200): nguồn mã hãng (1 = Bluetooth SIG, 2 = USB), mã hãng, mã sản phẩm, phiên bản.
#[derive(Debug, Default, PartialEq)]
pub struct PnP {
    pub nguon: Option<u64>,
    pub hang: Option<u64>,
    pub san_pham: Option<u64>,
    pub phien_ban: Option<u64>,
}

#[derive(Debug, Default, PartialEq)]
pub struct DichVu {
    pub uuid: Vec<u128>,
    pub rfcomm: Option<u8>,
    pub ten: Option<String>,
    pub pnp: Option<PnP>,
}

/// Giải một bản ghi: dãy các cặp (mã thuộc tính, giá trị).
pub fn giai(b: &[u8]) -> Option<DichVu> {
    let (De::Day(ds), _) = doc(b)? else { return None };
    let mut dv = DichVu::default();
    let mut pnp = PnP::default();
    for cap in ds.chunks(2) {
        let [De::So(id), gia] = cap else { continue };
        match (*id, gia) {
            (0x0001, De::Day(u)) => dv.uuid = u.iter().filter_map(|x| if let De::Uuid(u) = x { Some(*u) } else { None }).collect(),
            (0x0004, De::Day(giao_thuc)) => {
                for g in giao_thuc {
                    if let De::Day(p) = g {
                        if let [De::Uuid(u), De::So(k), ..] = p.as_slice() {
                            if *u == tu_16(0x0003) {
                                dv.rfcomm = u8::try_from(*k).ok();
                            }
                        }
                    }
                }
            }
            (0x0100, De::Chu(t)) if !t.is_empty() => dv.ten = Some(t.clone()),
            (0x0201, De::So(v)) => pnp.hang = Some(*v),
            (0x0202, De::So(v)) => pnp.san_pham = Some(*v),
            (0x0203, De::So(v)) => pnp.phien_ban = Some(*v),
            (0x0205, De::So(v)) => pnp.nguon = Some(*v),
            _ => {}
        }
    }
    if dv.uuid.contains(&tu_16(0x1200)) {
        dv.pnp = Some(pnp);
    }
    Some(dv)
}

/// Tên dễ hiểu của dịch vụ.
pub fn ten_uuid(u: u128) -> String {
    if !la_chuan(u) {
        return "Riêng của hãng".into();
    }
    let ten = match (u >> 96) as u32 {
        0x1101 => "Cổng nối tiếp (SPP)",
        0x1105 => "Gửi tệp (OPP)",
        0x1108 | 0x1112 => "Tai nghe gọi (HSP)",
        0x110A => "Nguồn nhạc (A2DP)",
        0x110B => "Phát nhạc (A2DP)",
        0x110C | 0x110E | 0x110F => "Điều khiển nhạc (AVRCP)",
        0x111E | 0x111F => "Gọi điện rảnh tay (HFP)",
        0x1200 => "Thông tin PnP",
        0x1800 | 0x1801 => "GATT",
        x => return format!("Dịch vụ 0x{x:04X}"),
    };
    ten.into()
}

pub fn uuid_chu(u: u128) -> String {
    if la_chuan(u) {
        return format!("0x{:04X}", (u >> 96) as u32);
    }
    let h = format!("{u:032x}");
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

/// Kênh nên nghe thử để tìm giao thức điều khiển: cổng nối tiếp và dịch vụ riêng của hãng
/// (bỏ gọi điện, nhạc, gửi tệp mà Windows đang dùng).
pub fn nen_nghe(u: u128) -> bool {
    u == tu_16(0x1101) || !la_chuan(u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giai_ban_ghi_spp() {
        let b = [
            0x35, 0x25, // dãy 37 byte
            0x09, 0x00, 0x01, 0x35, 0x03, 0x19, 0x11, 0x01, // lớp dịch vụ: SPP
            0x09, 0x00, 0x04, 0x35, 0x0C, 0x35, 0x03, 0x19, 0x01, 0x00, 0x35, 0x05, 0x19, 0x00, 0x03, 0x08, 0x05, // L2CAP, RFCOMM kênh 5
            0x09, 0x01, 0x00, 0x25, 0x07, b'S', b'P', b'P', b' ', b'D', b'e', b'v', // tên
        ];
        let dv = giai(&b).unwrap();
        assert_eq!(dv.uuid, vec![tu_16(0x1101)]);
        assert_eq!(dv.rfcomm, Some(5));
        assert_eq!(dv.ten.as_deref(), Some("SPP Dev"));
        assert!(dv.pnp.is_none());
        assert!(nen_nghe(dv.uuid[0]));
    }

    #[test]
    fn giai_pnp_va_uuid_128() {
        let b = [
            0x35, 0x20, //
            0x09, 0x00, 0x01, 0x35, 0x03, 0x19, 0x12, 0x00, //
            0x09, 0x02, 0x01, 0x09, 0x00, 0x9E, //
            0x09, 0x02, 0x02, 0x09, 0x40, 0x0A, //
            0x09, 0x02, 0x05, 0x09, 0x00, 0x01, //
            0x09, 0x02, 0x03, 0x09, 0x01, 0x00,
        ];
        let pnp = giai(&b).unwrap().pnp.unwrap();
        assert_eq!(pnp, PnP { nguon: Some(1), hang: Some(0x9E), san_pham: Some(0x400A), phien_ban: Some(0x100) });
        let rieng = 0x2e73a4ad_332d_41fc_90e2_16bef06523f2u128;
        assert_eq!(uuid_chu(rieng), "2e73a4ad-332d-41fc-90e2-16bef06523f2");
        assert_eq!(uuid_chu(tu_16(0x110B)), "0x110B");
        assert!(nen_nghe(rieng) && !nen_nghe(tu_16(0x111E)));
    }

    #[test]
    fn du_lieu_hong_khong_treo() {
        assert!(giai(&[0x35, 0x10, 0x09]).is_none());
        assert!(giai(&[]).is_none());
    }
}
