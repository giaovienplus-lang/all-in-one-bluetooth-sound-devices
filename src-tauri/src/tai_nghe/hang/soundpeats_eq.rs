//! EQ của SoundPEATS (mã mẫu S14): lệnh `00 1D / 0E 02`, mỗi band một khung, mỗi lần gửi đủ 16 band.
//! Dữ liệu band và preset nằm ở `du-lieu/eq-s14.json`. EQ chỉ ghi, không đọc lại được.

use super::{BandEq, PresetEq};
use serde::Deserialize;
use std::sync::OnceLock;

const DU_LIEU: &str = include_str!("../../../du-lieu/eq-s14.json");

/// Biên độ chỉnh tay mỗi band người dùng (dB).
pub const GAIN_NGUOI_DUNG: f64 = 6.0;
const SO_BAND_CO_DINH: usize = 8;
const SO_BAND_NGUOI_DUNG: usize = 8;
const HZ: (f64, f64) = (20.0, 20000.0);
const GAIN: (f64, f64) = (-12.0, 12.0);
const Q: (f64, f64) = (0.1, 15.0);

#[derive(Deserialize, Clone, Copy, Debug)]
struct BandJson {
    hz: f64,
    q: f64,
    #[serde(default)]
    gain_db: f64,
}

#[derive(Deserialize)]
struct PresetJson {
    name: String,
    bands: Vec<BandJson>,
}

#[derive(Deserialize)]
struct EqJson {
    master_gain_db: f64,
    fixed_bands: Vec<BandJson>,
    bands: Vec<BandJson>,
    presets: Vec<PresetJson>,
}

#[derive(Deserialize)]
struct Goc {
    eq: EqJson,
}

fn du_lieu() -> &'static EqJson {
    static D: OnceLock<EqJson> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str::<Goc>(DU_LIEU).expect("eq-s14.json sai định dạng").eq)
}

const TEN_VIET: [(&str, &str); 12] = [
    ("Classic", "Âm gốc (Classic)"),
    ("Treble enhancement", "Tăng âm cao"),
    ("Bass boost", "Tăng âm trầm"),
    ("Bass reduction", "Giảm âm trầm"),
    ("Rock&roll", "Rock"),
    ("Popular", "Nhạc pop"),
    ("Electronic", "Nhạc điện tử"),
    ("Folk", "Dân ca"),
    ("Classical Music", "Nhạc cổ điển"),
    ("ACG", "Nhạc hoạt hình"),
    ("HIFI", "HiFi"),
    ("Book Whisper", "Sách nói, podcast"),
];

fn nhan_hz(hz: f64) -> String {
    if hz >= 1000.0 { format!("{} kHz", hz / 1000.0) } else { format!("{} Hz", hz) }
}

pub fn bands_nguoi_dung() -> Vec<BandEq> {
    du_lieu().bands.iter().map(|b| BandEq { hz: b.hz as u32, nhan: nhan_hz(b.hz) }).collect()
}

pub fn preset_hien_thi() -> Vec<PresetEq> {
    du_lieu()
        .presets
        .iter()
        .map(|p| PresetEq {
            ma: p.name.clone(),
            ten: TEN_VIET.iter().find(|t| t.0 == p.name).map_or(p.name.clone(), |t| t.1.to_string()),
            gains: p.bands.iter().skip(SO_BAND_CO_DINH).map(|b| b.gain_db.round() as i8).collect(),
        })
        .collect()
}

/// Một khung band: `FF 04 00 0A 00 1D 0E 02` + `[tổng, thứ tự từ 1, master×60, Hz×3, gain×60, Q×4096]`.
fn khung_band(tong: u8, thu_tu: u8, master_db: f64, b: BandJson) -> Result<Vec<u8>, String> {
    if !(HZ.0..=HZ.1).contains(&b.hz) {
        return Err(format!("Tần số {} Hz ngoài khoảng 20 đến 20000 Hz.", b.hz));
    }
    if !(GAIN.0..=GAIN.1).contains(&b.gain_db) {
        return Err(format!("Mức {} dB ngoài khoảng -12 đến +12 dB.", b.gain_db));
    }
    if !(Q.0..=Q.1).contains(&b.q) {
        return Err(format!("Q {} ngoài khoảng 0,1 đến 15.", b.q));
    }
    if !(GAIN.0..=GAIN.1).contains(&master_db) {
        return Err("Master gain ngoài khoảng cho phép.".into());
    }
    // cắt phần lẻ, không làm tròn
    let master = ((master_db * 60.0) as i16).to_be_bytes();
    let hz = ((b.hz * 3.0) as u16).to_be_bytes();
    let gain = ((b.gain_db * 60.0) as i16).to_be_bytes();
    let q = ((b.q * 4096.0) as u16).to_be_bytes();
    let mut v = vec![0xFF, 0x04, 0x00, 0x0A, 0x00, 0x1D, 0x0E, 0x02, tong, thu_tu];
    v.extend_from_slice(&master);
    v.extend_from_slice(&hz);
    v.extend_from_slice(&gain);
    v.extend_from_slice(&q);
    Ok(v)
}

fn khung_16(bands: &[BandJson]) -> Result<Vec<Vec<u8>>, String> {
    let tong = (SO_BAND_CO_DINH + SO_BAND_NGUOI_DUNG) as u8;
    if bands.len() != tong as usize {
        return Err("EQ phải có đúng 16 band.".into());
    }
    let master = du_lieu().master_gain_db;
    bands.iter().enumerate().map(|(i, b)| khung_band(tong, i as u8 + 1, master, *b)).collect()
}

/// 16 khung cho một preset (đúng như hãng định nghĩa) hoặc cho 8 gain người dùng (mỗi band ±6 dB, số nguyên).
pub fn khung_eq(preset: Option<&str>, gains: Option<&[i8]>) -> Result<Vec<Vec<u8>>, String> {
    let d = du_lieu();
    let nguoi_dung: Vec<BandJson> = if let Some(ten) = preset {
        let p = d.presets.iter().find(|p| p.name == ten).ok_or_else(|| format!("Không có preset \"{ten}\"."))?;
        if p.bands.len() != SO_BAND_CO_DINH + SO_BAND_NGUOI_DUNG {
            return Err("Preset trong dữ liệu không đủ 16 band.".into());
        }
        p.bands[SO_BAND_CO_DINH..].to_vec()
    } else {
        let g = gains.ok_or("Thiếu preset hoặc mức EQ.")?;
        if g.len() != SO_BAND_NGUOI_DUNG {
            return Err("EQ cần đúng 8 mức.".into());
        }
        let lim = GAIN_NGUOI_DUNG as i8;
        if g.iter().any(|x| !(-lim..=lim).contains(x)) {
            return Err("Mỗi band chỉ chỉnh trong khoảng -6 đến +6 dB.".into());
        }
        d.bands.iter().zip(g).map(|(b, x)| BandJson { gain_db: *x as f64, ..*b }).collect()
    };
    // 8 band cổ điển luôn đứng trước
    let tat_ca: Vec<BandJson> = d.fixed_bands.iter().copied().chain(nguoi_dung).collect();
    khung_16(&tat_ca)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn khung_band_20hz_mau() {
        let b = BandJson { hz: 20.0, q: 1.4, gain_db: -4.0 };
        let k = khung_band(16, 1, -3.5, b).unwrap();
        assert_eq!(hex(&k), "FF 04 00 0A 00 1D 0E 02 10 01 FF 2E 00 3C FF 10 16 66");
    }

    #[test]
    fn classic_gui_16_khung_dung_thu_tu() {
        let ks = khung_eq(Some("Classic"), None).unwrap();
        assert_eq!(ks.len(), 16);
        for (i, k) in ks.iter().enumerate() {
            assert_eq!(k.len(), 18);
            assert_eq!(&k[..8], &[0xFF, 0x04, 0x00, 0x0A, 0x00, 0x1D, 0x0E, 0x02]);
            assert_eq!(k[8], 16);
            assert_eq!(k[9], i as u8 + 1);
            assert_eq!(&k[10..12], &[0xFF, 0x2E]);
        }
        // 8 band cố định, giá trị đã đối chiếu với int() của Python
        let gain = |k: &Vec<u8>| i16::from_be_bytes([k[14], k[15]]);
        let q = |k: &Vec<u8>| u16::from_be_bytes([k[16], k[17]]);
        let hz = |k: &Vec<u8>| u16::from_be_bytes([k[12], k[13]]);
        let mong = [
            (60, -240, 5734),
            (180, 348, 2457),
            (690, -420, 5324),
            (1950, -48, 2048),
            (8400, 294, 3072),
            (12120, -462, 7372),
            (18000, -408, 7372),
            (43500, 96, 1228),
        ];
        for (i, (h, g, qq)) in mong.iter().enumerate() {
            assert_eq!((hz(&ks[i]), gain(&ks[i]), q(&ks[i])), (*h, *g, *qq), "band {}", i + 1);
        }
        // 8 band người dùng: 62 Hz đầu tiên, 8 kHz cuối, gain 0, Q 1,8
        assert_eq!(hz(&ks[8]), 186);
        assert_eq!(hz(&ks[15]), 24000);
        assert_eq!((gain(&ks[8]), q(&ks[8])), (0, 7372));
    }

    #[test]
    fn gain_tuy_chinh_va_gioi_han() {
        let ks = khung_eq(None, Some(&[1, -1, 0, 0, 0, 0, 0, 6])).unwrap();
        assert_eq!(i16::from_be_bytes([ks[8][14], ks[8][15]]), 60);
        assert_eq!(i16::from_be_bytes([ks[9][14], ks[9][15]]), -60);
        assert_eq!(i16::from_be_bytes([ks[15][14], ks[15][15]]), 360);
        assert!(khung_eq(None, Some(&[7, 0, 0, 0, 0, 0, 0, 0])).is_err());
        assert!(khung_eq(None, Some(&[0, 0, 0])).is_err());
        assert!(khung_eq(None, None).is_err());
        assert!(khung_eq(Some("Không có"), None).is_err());
    }

    #[test]
    fn kiem_gioi_han_truoc_khi_dung_khung() {
        let ok = BandJson { hz: 1000.0, q: 1.0, gain_db: 0.0 };
        assert!(khung_band(16, 1, -3.5, BandJson { hz: 19.0, ..ok }).is_err());
        assert!(khung_band(16, 1, -3.5, BandJson { hz: 20001.0, ..ok }).is_err());
        assert!(khung_band(16, 1, -3.5, BandJson { gain_db: 12.5, ..ok }).is_err());
        assert!(khung_band(16, 1, -3.5, BandJson { gain_db: -12.5, ..ok }).is_err());
        assert!(khung_band(16, 1, -3.5, BandJson { q: 0.05, ..ok }).is_err());
        assert!(khung_band(16, 1, -3.5, BandJson { q: 15.5, ..ok }).is_err());
        assert!(khung_band(16, 1, -3.5, ok).is_ok());
    }

    #[test]
    fn moi_preset_hop_le_va_co_ten_viet() {
        let ds = preset_hien_thi();
        assert_eq!(ds.len(), 12);
        for p in &ds {
            assert_eq!(p.gains.len(), 8);
            assert!(khung_eq(Some(&p.ma), None).is_ok(), "{}", p.ma);
            assert!(TEN_VIET.iter().any(|t| t.1 == p.ten), "thiếu tên Việt cho {}", p.ma);
        }
        assert_eq!(ds[0].ten, "Âm gốc (Classic)");
        assert_eq!(bands_nguoi_dung().len(), 8);
        assert_eq!(bands_nguoi_dung()[4].nhan, "1 kHz");
    }
}
