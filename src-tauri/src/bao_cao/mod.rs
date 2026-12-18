//! Báo cáo thiết bị: gom thông tin để thêm hỗ trợ thiết bị mới ở bản sau.
//! Chỉ đọc và nghe, **không gửi lệnh nào** tới thiết bị. Địa chỉ MAC chỉ giữ 3 byte đầu (mã nhà sản xuất);
//! không có tên máy tính hay tên người dùng. Người dùng xem trước toàn bộ rồi mới gửi.

mod sdp;

use crate::tai_nghe::hang;
use crate::tai_nghe::ket_noi::{self, Kenh, KetQuaDoc};
use serde::Serialize;
use std::fmt::Write;
use std::time::{Duration, Instant};

/// Kho GitHub nhận báo cáo (tạo ở giai đoạn 7, trước đó đường link báo trang không tồn tại).
const KHO_GITHUB: &str = "giaovienplus-lang/all-in-one-bluetooth-sound-devices";
const THOI_GIAN_NGHE: Duration = Duration::from_secs(10);
/// Đường link dài hơn mức này GitHub và trình duyệt có thể cắt.
const DAI_TOI_DA: usize = 7000;

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BaoCao {
    pub tieu_de: String,
    pub noi_dung: String,
}

/// UUID các dịch vụ thiết bị khai trong SDP (bộ nhớ đệm của Windows); rỗng nếu không đọc được.
pub(crate) fn uuid_dich_vu(dia_chi: u64) -> Vec<u128> {
    ket_noi::ban_ghi_sdp(dia_chi).map(|ds| ds.iter().filter_map(|b| sdp::giai(b)).flat_map(|d| d.uuid).collect()).unwrap_or_default()
}

/// Thu báo cáo cho thiết bị `dia_chi_chu` ("AA:BB:..."). `dang_dieu_khien`: app đang giữ kênh điều khiển của nó,
/// khi đó không mở kênh mới mà lấy các khung gần đây.
pub fn thu(dia_chi_chu: &str, dang_dieu_khien: bool, firmware: Option<String>, phien_ban_app: &str) -> Result<BaoCao, String> {
    let dia_chi = u64::from_str_radix(&dia_chi_chu.replace(':', ""), 16).map_err(|_| "Địa chỉ thiết bị không hợp lệ.")?;
    let tb = ket_noi::liet_ke().into_iter().find(|t| t.dia_chi == dia_chi).ok_or("Không thấy thiết bị này trong danh sách đã ghép.")?;
    let ban_ghi = ket_noi::ban_ghi_sdp(dia_chi);
    let dich_vu: Vec<sdp::DichVu> = ban_ghi.as_ref().map(|ds| ds.iter().filter_map(|b| sdp::giai(b)).collect()).unwrap_or_default();

    let mut s = String::new();
    let _ = writeln!(s, "## Thiết bị");
    let _ = writeln!(s, "- Tên: {}", tb.ten.trim());
    let _ = writeln!(s, "- Loại: {} · lớp Bluetooth 0x{:06X}", if tb.la_loa { "Loa" } else { "Tai nghe / thiết bị âm thanh" }, tb.lop);
    let _ = writeln!(s, "- Địa chỉ: {} (3 byte đầu là mã nhà sản xuất)", dia_chi_che(dia_chi));
    let _ = writeln!(s, "- Trạng thái: {}", if tb.dang_noi { "đang kết nối" } else { "chưa kết nối" });
    let _ = writeln!(s, "- Pin Windows báo: {}", tb.pin_windows.map_or("không có".into(), |p| format!("{p}%")));
    let ma = ket_noi::ma_phan_cung(dia_chi);
    if !ma.is_empty() {
        let _ = writeln!(s, "- Mã phần cứng (Windows): {}", ma.join(", "));
    }
    if let Some(p) = dich_vu.iter().find_map(|d| d.pnp.as_ref()) {
        let so = |v: Option<u64>| v.map_or("?".into(), |x| format!("0x{x:04X}"));
        let _ = writeln!(s, "- PnP (SDP): nguồn {}, hãng {}, sản phẩm {}, phiên bản {}", so(p.nguon), so(p.hang), so(p.san_pham), so(p.phien_ban));
    }
    let _ = writeln!(s, "- App đã điều khiển được: {}", hang::nhan_dien(&tb.ten, tb.dia_chi).map_or("chưa".into(), |b| format!("có ({})", b.ten_hang())));
    if let Some(f) = firmware {
        let _ = writeln!(s, "- Firmware: {f}");
    }

    let _ = writeln!(s, "\n## Dịch vụ Bluetooth (SDP)");
    match &ban_ghi {
        Err(e) => {
            let _ = writeln!(s, "Không đọc được: {e}");
        }
        Ok(_) if dich_vu.is_empty() => {
            let _ = writeln!(s, "Windows không có bản ghi dịch vụ nào cho thiết bị này.");
        }
        Ok(_) => {
            let _ = writeln!(s, "| Dịch vụ | UUID | RFCOMM | Tên |\n|---|---|---|---|");
            for d in &dich_vu {
                let Some(u) = d.uuid.first() else { continue };
                let _ = writeln!(
                    s,
                    "| {} | {} | {} | {} |",
                    sdp::ten_uuid(*u),
                    d.uuid.iter().map(|u| sdp::uuid_chu(*u)).collect::<Vec<_>>().join(", "),
                    d.rfcomm.map_or(String::new(), |k| k.to_string()),
                    d.ten.as_deref().unwrap_or("").replace('|', "/")
                );
            }
        }
    }

    let _ = writeln!(s, "\n## Kênh điều khiển (chỉ nghe, không gửi lệnh)");
    if dang_dieu_khien {
        let _ = writeln!(s, "App đang điều khiển thiết bị này; các khung gửi (=>) và nhận (<=) gần đây:\n```");
        let ds = ket_noi_gan_day();
        for d in &ds[ds.len().saturating_sub(20)..] {
            let _ = writeln!(s, "{d}");
        }
        let _ = writeln!(s, "```");
    } else if !tb.dang_noi {
        let _ = writeln!(s, "Thiết bị chưa kết nối nên chưa nghe được. Kết nối rồi gửi lại sẽ có thêm thông tin.");
    } else {
        s.push_str(&nghe(dia_chi, &dich_vu));
    }
    let _ = writeln!(s, "\n---\nAll In One Bluetooth Sound Devices {phien_ban_app}");

    let ten = che(&tb.ten, dia_chi, true);
    Ok(BaoCao { tieu_de: format!("Thiết bị mới: {}", ten.trim()), noi_dung: che(&s, dia_chi, true) })
}

fn ket_noi_gan_day() -> Vec<String> {
    crate::tai_nghe::khung_gan_day()
}

/// Mở lần lượt tối đa 3 kênh RFCOMM có thể là kênh điều khiển và chỉ đọc, tổng 10 giây.
fn nghe(dia_chi: u64, dich_vu: &[sdp::DichVu]) -> String {
    let mut s = String::new();
    let ung_vien: Vec<(u128, u8)> =
        dich_vu.iter().filter_map(|d| Some((*d.uuid.iter().find(|u| sdp::nen_nghe(**u))?, d.rfcomm?))).take(3).collect();
    if ung_vien.is_empty() {
        let _ = writeln!(s, "Không thấy kênh điều khiển (RFCOMM) nào ngoài các dịch vụ chuẩn.");
        return s;
    }
    let moi_kenh = THOI_GIAN_NGHE / ung_vien.len() as u32;
    for (uuid, kenh) in ung_vien {
        let _ = write!(s, "- {} {} (RFCOMM {kenh}): ", sdp::ten_uuid(uuid), sdp::uuid_chu(uuid));
        let k = match Kenh::mo(dia_chi, uuid) {
            Ok(k) => k,
            Err(e) => {
                let _ = writeln!(s, "không mở được ({e})");
                continue;
            }
        };
        let bat_dau = Instant::now();
        let mut buf = [0u8; 1024];
        let mut dong = Vec::new();
        let mut lan = 0;
        while bat_dau.elapsed() < moi_kenh {
            match k.doc(&mut buf) {
                KetQuaDoc::DuLieu(n) => {
                    lan += 1;
                    if dong.len() < 20 {
                        let hex: Vec<String> = buf[..n.min(64)].iter().map(|x| format!("{x:02X}")).collect();
                        dong.push(format!("<= +{:.1}s {}{}", bat_dau.elapsed().as_secs_f32(), hex.join(" "), if n > 64 { " …" } else { "" }));
                    }
                }
                KetQuaDoc::HetGio => {}
                KetQuaDoc::Dong => break,
            }
        }
        if lan == 0 {
            let _ = writeln!(s, "mở được, {} giây không nhận gì (thiết bị chờ được hỏi).", moi_kenh.as_secs());
        } else {
            let _ = writeln!(s, "nhận {lan} lần\n```\n{}\n```", dong.join("\n"));
        }
    }
    s
}

fn dia_chi_che(dia_chi: u64) -> String {
    format!("{:02X}:{:02X}:{:02X}:xx:xx:xx", (dia_chi >> 40) & 0xFF, (dia_chi >> 32) & 0xFF, (dia_chi >> 24) & 0xFF)
}

/// Thay mọi chỗ có địa chỉ MAC: dạng có dấu ":", dạng liền, dạng byte cách nhau (cả hai chiều) trong khung;
/// `ca_duoi`: thay cả 4 chữ số cuối (tên kiểu "Galaxy Buds Pro (FCD6)").
fn che(s: &str, dia_chi: u64, ca_duoi: bool) -> String {
    let b: Vec<u8> = (0..6).rev().map(|i| (dia_chi >> (i * 8)) as u8).collect();
    let nguoc: Vec<u8> = b.iter().rev().copied().collect();
    let hex = |v: &[u8], cach: &str| v.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(cach);
    let mut thay = vec![
        (hex(&b, ":"), dia_chi_che(dia_chi)),
        (hex(&b, " "), "xx xx xx xx xx xx".to_string()),
        (hex(&nguoc, " "), "xx xx xx xx xx xx".to_string()),
        (hex(&b, ""), "xxxxxxxxxxxx".to_string()),
    ];
    if ca_duoi {
        thay.push((hex(&b[4..], ""), "xxxx".to_string()));
    }
    thay.iter().fold(s.to_string(), |s, (tim, moi)| thay_khong_hoa(&s, tim, moi))
}

/// Thay `tim` (chữ ASCII) không phân biệt hoa thường.
fn thay_khong_hoa(s: &str, tim: &str, moi: &str) -> String {
    let (b, t) = (s.as_bytes(), tim.as_bytes());
    let mut ra = String::with_capacity(s.len());
    let (mut i, mut tu) = (0, 0);
    while i + t.len() <= b.len() {
        if b[i..i + t.len()].eq_ignore_ascii_case(t) {
            ra.push_str(&s[tu..i]);
            ra.push_str(moi);
            i += t.len();
            tu = i;
        } else {
            i += 1;
        }
    }
    ra.push_str(&s[tu..]);
    ra
}

fn ma_hoa_url(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") })
        .collect()
}

/// Link "tạo issue mới" điền sẵn tiêu đề và nội dung; quá dài thì bớt dòng cuối và nhắc dán bản đầy đủ.
pub fn duong_dan_github(tieu_de: &str, noi_dung: &str) -> String {
    let dau = format!("https://github.com/{KHO_GITHUB}/issues/new?title={}&body=", ma_hoa_url(tieu_de));
    let mut dong: Vec<&str> = noi_dung.lines().collect();
    let mut than = noi_dung.to_string();
    while dau.len() + ma_hoa_url(&than).len() > DAI_TOI_DA && !dong.is_empty() {
        dong.pop();
        than = dong.join("\n");
        if than.matches("```").count() % 2 == 1 {
            than.push_str("\n```");
        }
        than.push_str("\n\n_(Bản đầy đủ dài quá đường link: trong app bấm Sao chép rồi dán vào đây.)_");
    }
    dau + &ma_hoa_url(&than)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAC: u64 = 0x0A1B_2C3D_4E5F;

    #[test]
    fn che_dia_chi_moi_dang() {
        let s = "0a:1b:2c:3d:4e:5f | 0A1B2C3D4E5F | <= 01 0A 1B 2C 3D 4E 5F 02 | 5F 4E 3D 2C 1B 0A | Buds (4E5F)";
        let c = che(s, MAC, true);
        assert_eq!(c, "0A:1B:2C:xx:xx:xx | xxxxxxxxxxxx | <= 01 xx xx xx xx xx xx 02 | xx xx xx xx xx xx | Buds (xxxx)");
        // chữ có dấu quanh chỗ thay vẫn nguyên
        assert_eq!(che("Tai nghe (4E5F) đã nối", MAC, true), "Tai nghe (xxxx) đã nối");
    }

    #[test]
    fn link_github_khong_qua_dai() {
        let dai = "Thiết bị có dấu tiếng Việt\n".repeat(500);
        let url = duong_dan_github("Thiết bị mới: Thử", &dai);
        assert!(url.len() <= DAI_TOI_DA, "{}", url.len());
        assert!(url.starts_with("https://github.com/giaovienplus-lang/all-in-one-bluetooth-sound-devices/issues/new?title=Thi%E1%BA%BFt"));
        assert!(url.contains("Sao%20ch%C3%A9p"));
        let ngan = duong_dan_github("A", "B & C");
        assert!(ngan.ends_with("body=B%20%26%20C"));
    }
}
