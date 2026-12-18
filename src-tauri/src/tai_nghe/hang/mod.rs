//! Bộ điều khiển theo hãng. `dieu_khien.rs` chỉ biết trait ở đây, không biết byte của hãng nào.

pub mod edifier;
pub mod galaxy_buds;
pub mod soundcore;
mod soundcore_khung;
pub mod soundcore_loa;
pub mod soundpeats;
mod soundpeats_eq;

use serde::Serialize;
use std::time::Duration;

/// Bên tai nghe, dùng cho lệnh tìm tai nghe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ben {
    Trai,
    Phai,
    Hai,
}

#[derive(Debug, Clone)]
pub enum Lenh {
    CheDo(String, bool),
    Phim(u8, u8),
    Tim { ben: Ben, bat: bool },
    ChongOn(u8),
    /// Mức của một chế độ chống ồn (ví dụ mức chống ồn, mức xuyên âm).
    MucChongOn { che_do: u8, muc: u8 },
    EqPreset(u8),
    /// `preset` là tên gốc trong dữ liệu EQ; có preset thì bỏ qua `gains`.
    EqTuyChinh { preset: Option<String>, gains: Option<Vec<i8>> },
    /// Đèn của loa: bật/tắt, độ sáng 0–100, hiệu ứng (mã trong `KhaNangDen`).
    DenBat(bool),
    DenDoSang(u8),
    DenHieuUng(u8),
    ChonThietBi(String),
    KetNoiLai,
    /// Người dùng ngắt thiết bị: đóng kênh điều khiển, không tự nối lại cho tới khi Windows báo đã ngắt hẳn.
    Ngat(String),
    /// Người dùng bấm kết nối thiết bị: bỏ chặn và ưu tiên thiết bị đó.
    Noi(String),
    /// Ngắt không được: bỏ chặn để app điều khiển lại thiết bị như cũ (không đổi thiết bị đang ưu tiên).
    BoChan(String),
}

impl Lenh {
    /// Lệnh tác động lên tai nghe (khác chọn thiết bị, kết nối lại).
    pub fn la_lenh_tai_nghe(&self) -> bool {
        !matches!(self, Lenh::ChonThietBi(_) | Lenh::KetNoiLai | Lenh::Ngat(_) | Lenh::Noi(_) | Lenh::BoChan(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BenPin {
    Trai,
    Phai,
    Hop,
}

/// Điều tai nghe báo, đã giải mã.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SuKien {
    Firmware(String),
    Pin { ben: BenPin, phan_tram: Option<u8> },
    CheDo { khoa: &'static str, bat: bool },
    Phim(Vec<(u8, u8)>),
    ChongOn(u8),
    MucChongOn { che_do: u8, muc: u8 },
    EqPreset(u8),
    Den { bat: bool, do_sang: u8, hieu_ung: Option<u8> },
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CongTac {
    pub khoa: String,
    pub tieu_de: String,
    pub phu: String,
    pub bieu_tuong: String,
    pub mau: String,
    /// Có nội dung thì giao diện hỏi xác nhận trước khi đổi.
    pub canh_bao: Option<String>,
    /// Câu riêng khi tắt; không có thì dùng `canh_bao`.
    pub canh_bao_tat: Option<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct LuaChon {
    pub id: u8,
    pub ten: String,
}

/// Các mức chỉnh được của một chế độ chống ồn.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MucCheDo {
    pub che_do: u8,
    pub ten: String,
    pub ds: Vec<LuaChon>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BandEq {
    pub hz: u32,
    pub nhan: String,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PresetEq {
    /// Tên gốc, gửi lại cho Rust khi áp dụng.
    pub ma: String,
    pub ten: String,
    /// Gain làm tròn của các band người dùng, để vẽ thanh kéo.
    pub gains: Vec<i8>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "loai", rename_all = "kebab-case")]
pub enum KieuEq {
    Khong,
    Preset { ds: Vec<LuaChon> },
    TuyChinh { bands: Vec<BandEq>, min: i8, max: i8, preset: Vec<PresetEq> },
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum KieuTim {
    Khong,
    MoiBen,
    CaHai,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PhimNang {
    pub cu_chi: Vec<LuaChon>,
    pub hanh_dong: Vec<LuaChon>,
}

/// Đèn của loa: các hiệu ứng chọn được.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KhaNangDen {
    pub hieu_ung: Vec<LuaChon>,
}

/// Tai nghe làm được gì; giao diện vẽ theo đây, không viết cứng theo hãng.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KhaNang {
    pub hang: String,
    pub cong_tac: Vec<CongTac>,
    pub chong_on: Vec<LuaChon>,
    /// Rỗng nếu tai nghe không chỉnh mức.
    pub muc_chong_on: Vec<MucCheDo>,
    pub eq: KieuEq,
    pub phim: Option<PhimNang>,
    pub tim: KieuTim,
    pub co_pin_hop: bool,
    /// Tai nghe chụp tai chỉ có một mức pin (báo ở bên trái).
    pub mot_pin: bool,
    /// Mẫu chưa ai thử thật với app: chỉ đọc trạng thái, không cho đổi cài đặt.
    pub chi_doc: bool,
    /// Thiết bị là loa: giao diện dùng chữ và biểu tượng của loa.
    pub la_loa: bool,
    pub den: Option<KhaNangDen>,
}

pub trait BoDieuKhien: Send {
    fn ten_hang(&self) -> &'static str;
    /// UUID dịch vụ SPP dạng số 128 bit.
    fn uuid(&self) -> u128;
    /// Chọn dịch vụ để mở kênh theo các UUID tai nghe khai trong SDP (rỗng nếu không đọc được); mặc định `uuid()`.
    fn chon_uuid(&mut self, _dich_vu: &[u128]) -> u128 {
        self.uuid()
    }
    /// Được gửi lệnh đổi cài đặt chưa (mẫu đã có người thử thật). Mặc định theo `kha_nang().chi_doc`.
    fn cho_ghi(&self) -> bool {
        !self.kha_nang().chi_doc
    }
    /// Khoảng cách tối thiểu giữa hai khung gửi.
    fn cach_ghi(&self) -> Duration {
        Duration::from_millis(50)
    }
    /// Khung gửi ngay sau khi nối để đọc trạng thái.
    fn get_ban_dau(&self) -> Vec<Vec<u8>>;
    /// Khung gửi định kỳ để cập nhật pin; rỗng nếu tai nghe tự báo.
    fn get_pin(&self) -> Vec<Vec<u8>>;
    /// Nuốt byte nhận được, trả các sự kiện đã giải mã.
    fn tach(&mut self, byte: &[u8]) -> Vec<SuKien>;
    /// Dựng khung từ lệnh; từ chối mọi lệnh ngoài danh sách trắng của hãng.
    fn dung_lenh(&self, lenh: &Lenh) -> Result<Vec<Vec<u8>>, String>;
    /// Kiểm lệnh hợp lệ trước khi đưa vào luồng nền (chưa có trạng thái phiên).
    fn kiem_tra(&self, lenh: &Lenh) -> Result<(), String> {
        self.dung_lenh(lenh).map(|_| ())
    }
    /// Khung GET để đọc lại sau khi gửi lệnh (tai nghe không trả lời SET).
    fn doc_lai(&self, _lenh: &Lenh) -> Vec<Vec<u8>> {
        Vec::new()
    }
    /// Khung gửi một lần nếu nối xong mà tai nghe im lặng.
    fn goi_khi_im(&self) -> Vec<Vec<u8>> {
        Vec::new()
    }
    fn kha_nang(&self) -> KhaNang;
}

/// Chọn bộ điều khiển theo tên Bluetooth, rồi theo dịch vụ riêng của hãng trong bộ đệm SDP của thiết bị `dia_chi`
/// (Edifier); None nếu chưa hỗ trợ.
pub fn nhan_dien(ten: &str, dia_chi: u64) -> Option<Box<dyn BoDieuKhien>> {
    if soundpeats::nhan_dien(ten) {
        Some(Box::new(soundpeats::SoundPeats::new()))
    } else if let Some(m) = galaxy_buds::nhan_dien(ten) {
        Some(Box::new(galaxy_buds::GalaxyBuds::new(m)))
    } else if let Some(m) = soundcore_loa::nhan_dien(ten) {
        Some(Box::new(soundcore_loa::SoundcoreLoa::new(m)))
    } else if let Some(m) = soundcore::nhan_dien(ten) {
        Some(Box::new(soundcore::Soundcore::new(m)))
    } else if super::ket_noi::sdp_co_uuid(dia_chi, edifier::UUID) {
        Some(Box::new(edifier::Edifier::new(ten)))
    } else {
        None
    }
}

/// Câu báo khi người dùng đổi cài đặt trên mẫu chưa ai thử.
pub const CHUA_THU: &str = "Mẫu này chưa có ai thử với app nên mới cho xem, chưa cho đổi cài đặt. Bấm Gửi thông tin để được mở đủ tính năng.";

pub(crate) fn lua_chon(ds: &[(u8, &str)]) -> Vec<LuaChon> {
    ds.iter().map(|(id, ten)| LuaChon { id: *id, ten: (*ten).to_string() }).collect()
}

/// UUID 00001101-0000-1000-8000-00805F9B34FB.
pub(crate) const UUID_SPP: u128 = 0x0000_1101_0000_1000_8000_0080_5F9B_34FB;
