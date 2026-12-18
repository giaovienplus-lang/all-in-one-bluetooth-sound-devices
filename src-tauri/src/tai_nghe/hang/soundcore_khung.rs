//! Khung `08 EE`/`09 FF` chung của Soundcore (tai nghe và loa), theo PairFree `docs/soundcore/PROTOCOL.md`
//! và OpenSCQ30 (cả hai GPL-3.0), chỉ lấy thông tin giao thức.
//!
//! Gửi `08 EE 00 00 00 | lệnh 2 byte | độ dài u16 LE | dữ liệu | tổng`, nhận bắt đầu `09 FF 00 00 01`.
//! Độ dài tính cả khung (đầu 9 byte + dữ liệu + 1 byte tổng nếu có); byte tổng = cộng mọi byte trước nó, lấy 8 bit thấp.
//! Vài mẫu cũ (loa Motion+ A3116) không có byte tổng.

pub(super) const DAU_GUI: [u8; 5] = [0x08, 0xEE, 0x00, 0x00, 0x00];
pub(super) const DAU_NHAN: [u8; 5] = [0x09, 0xFF, 0x00, 0x00, 0x01];
/// Lệnh hỏi trạng thái.
pub(super) const LENH_TRANG_THAI: [u8; 2] = [0x01, 0x01];
const DAI_TOI_DA: usize = 1024;
/// Dịch vụ riêng của Soundcore: `0cf12d31-fac3-4553-bd80-d6832e7?????`, phần cuối theo số mẫu.
pub(super) const UUID_RIENG_DAU: u128 = 0x0cf1_2d31_fac3_4553_bd80_d683_2e7;

pub(super) fn tong(b: &[u8]) -> u8 {
    b.iter().fold(0u8, |a, x| a.wrapping_add(*x))
}

/// Dựng khung gửi. Không kiểm danh sách trắng: bộ điều khiển của từng hãng tự kiểm trước khi gọi.
pub(super) fn dung(lenh: [u8; 2], du_lieu: &[u8], co_tong: bool) -> Vec<u8> {
    let dai = 9 + du_lieu.len() + usize::from(co_tong);
    let mut v = DAU_GUI.to_vec();
    v.extend_from_slice(&lenh);
    v.extend_from_slice(&(dai as u16).to_le_bytes());
    v.extend_from_slice(du_lieu);
    if co_tong {
        v.push(tong(&v));
    }
    v
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goi {
    pub lenh: [u8; 2],
    pub du_lieu: Vec<u8>,
}

/// Gom byte thành gói; chịu được gói đứt đoạn, dính liền, rác xen giữa, sai tổng.
pub struct TachGoi {
    dem: Vec<u8>,
    co_tong: bool,
}

impl Default for TachGoi {
    fn default() -> Self {
        TachGoi { dem: Vec::new(), co_tong: true }
    }
}

impl TachGoi {
    /// Khung không có byte tổng (loa Motion+).
    pub fn khong_tong() -> Self {
        TachGoi { dem: Vec::new(), co_tong: false }
    }

    pub fn day(&mut self, byte: &[u8]) -> Vec<Goi> {
        let them = usize::from(self.co_tong);
        self.dem.extend_from_slice(byte);
        let mut ra = Vec::new();
        loop {
            match self.dem.windows(DAU_NHAN.len()).position(|w| w == DAU_NHAN) {
                Some(i) => {
                    self.dem.drain(..i);
                }
                None => {
                    // giữ lại phần đuôi có thể là đầu khung chưa tới đủ
                    let giu = self.dem.len().min(DAU_NHAN.len() - 1);
                    self.dem.drain(..self.dem.len() - giu);
                    break;
                }
            }
            if self.dem.len() < 9 {
                break;
            }
            let dai = u16::from_le_bytes([self.dem[7], self.dem[8]]) as usize;
            if !((9 + them)..=DAI_TOI_DA).contains(&dai) {
                self.dem.remove(0);
                continue;
            }
            if self.dem.len() < dai {
                break;
            }
            if !self.co_tong || tong(&self.dem[..dai - 1]) == self.dem[dai - 1] {
                ra.push(Goi { lenh: [self.dem[5], self.dem[6]], du_lieu: self.dem[9..dai - them].to_vec() });
                self.dem.drain(..dai);
            } else {
                self.dem.remove(0);
            }
        }
        ra
    }
}
