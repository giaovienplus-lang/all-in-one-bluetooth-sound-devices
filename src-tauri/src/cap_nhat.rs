//! Tự cập nhật bản portable (một file exe) từ GitHub Releases, có kiểm chữ ký số.
//!
//! Mỗi bản phát hành có `latest.json`:
//! `{"version":"1.0.1","ghiChu":"…","url":"https://…/AllInOneBluetoothSoundDevices.exe","sha256":"<hex>","chuKy":"<hex 64 byte r||s>"}`
//! `chuKy` là chữ ký ECDSA P-256 (SHA-256) trên chuỗi `AIO-CAP-NHAT|<version>|<sha256>`; khóa bí mật chỉ nằm ở máy
//! phát hành (`scripts/phat-hanh.ps1`), app chỉ có khóa công khai. Ký cả số phiên bản để không bị lừa về bản cũ.
//!
//! Luồng: kiểm sau khi mở 15 giây rồi 6 giờ một lần → bản mới hơn thì tải ngầm về `%LOCALAPPDATA%\<app>\cap-nhat`,
//! kiểm SHA-256 + chữ ký → báo giao diện. Người dùng bấm "Cập nhật ngay", hoặc lần mở app sau tự thay.
//! Thay exe: đổi tên exe đang chạy thành `<tên>.exe.cu`, chép bản mới vào đúng chỗ, mở bản mới với `--cho-pid`
//! (bản mới chờ bản cũ tắt hẳn rồi mới mở cửa sổ), bản mới xóa `.cu`.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Khóa công khai ECDSA P-256 (X||Y, hex) của người phát hành, do `scripts/tao-khoa.ps1` ghi ra.
/// Toàn số 0 nghĩa là chưa có khóa: app không nhận bản cập nhật nào. Đổi khóa thì các bản cũ không nhận bản mới nữa.
const KHOA_CONG_KHAI: &str = include_str!("../khoa-cap-nhat.pub");
const DIA_CHI: &str = "https://github.com/giaovienplus-lang/all-in-one-bluetooth-sound-devices/releases/latest/download/latest.json";
/// Đặt biến này để thử với máy chủ khác (chữ ký vẫn phải đúng).
const BIEN_THU: &str = "AIO_CAP_NHAT_URL";
const DAU_CHU_KY: &str = "AIO-CAP-NHAT";
const MA_APP: &str = "com.thuanthanthien.aiobluetooth";
const CHO_LAN_DAU: Duration = Duration::from_secs(15);
const CHU_KY_KIEM: Duration = Duration::from_secs(6 * 3600);
pub const CO_CHO_PID: &str = "--cho-pid";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BanMoi {
    pub version: String,
    #[serde(default)]
    pub ghi_chu: String,
    pub url: String,
    pub sha256: String,
    pub chu_ky: String,
}

/// Gửi giao diện: `san_sang` là bản mới đã tải và kiểm xong, chỉ chờ thay.
#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct TrangThaiCapNhat {
    pub hien_tai: String,
    pub dang_kiem: bool,
    pub san_sang: Option<BanMoi>,
    pub moi_nhat: bool,
    pub loi: Option<String>,
}

pub struct CapNhat(pub Mutex<TrangThaiCapNhat>);

fn hien_tai() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// "v1.2.10" → [1, 2, 10]; phần không phải số coi như 0.
fn so_phien_ban(v: &str) -> Vec<u32> {
    v.trim().trim_start_matches(['v', 'V']).split('.').map(|p| p.trim().parse().unwrap_or(0)).collect()
}

fn moi_hon(a: &str, b: &str) -> bool {
    let (mut x, mut y) = (so_phien_ban(a), so_phien_ban(b));
    let n = x.len().max(y.len());
    x.resize(n, 0);
    y.resize(n, 0);
    x.cmp(&y) == Ordering::Greater
}

fn tu_hex(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

fn ra_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn sha256(du_lieu: &[u8]) -> Option<[u8; 32]> {
    use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
    let mut ra = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, du_lieu, &mut ra) }.is_ok().then_some(ra)
}

/// Kiểm chữ ký ECDSA P-256 dạng r||s (64 byte) bằng bộ mã hóa có sẵn của Windows (CNG).
fn dung_chu_ky(khoa: &[u8], thong_diep: &[u8], chu_ky: &[u8]) -> bool {
    use windows::Win32::Security::Cryptography::{
        BCRYPT_ECCPUBLIC_BLOB, BCRYPT_ECDSA_P256_ALG_HANDLE, BCRYPT_ECDSA_PUBLIC_P256_MAGIC, BCRYPT_FLAGS, BCRYPT_KEY_HANDLE,
        BCryptDestroyKey, BCryptImportKeyPair, BCryptVerifySignature,
    };
    if khoa.len() != 64 || chu_ky.len() != 64 || khoa.iter().all(|&b| b == 0) {
        return false;
    }
    let Some(bam) = sha256(thong_diep) else { return false };
    let mut blob = Vec::with_capacity(72);
    blob.extend(BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes());
    blob.extend(32u32.to_le_bytes());
    blob.extend(khoa);
    let mut k = BCRYPT_KEY_HANDLE::default();
    unsafe {
        if BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, None, BCRYPT_ECCPUBLIC_BLOB, &mut k, &blob, 0).is_err() {
            return false;
        }
        let ok = BCryptVerifySignature(k, None, &bam, chu_ky, BCRYPT_FLAGS(0)).is_ok();
        let _ = BCryptDestroyKey(k);
        ok
    }
}

/// Bản phát hành có thật do mình ký: chữ ký đúng trên (phiên bản, sha256).
fn ban_hop_le(b: &BanMoi, khoa: &[u8]) -> bool {
    let thong_diep = format!("{DAU_CHU_KY}|{}|{}", b.version.trim(), b.sha256.trim().to_ascii_lowercase());
    tu_hex(&b.chu_ky).is_some_and(|ck| dung_chu_ky(khoa, thong_diep.as_bytes(), &ck))
}

fn khoa_cong_khai() -> Vec<u8> {
    tu_hex(KHOA_CONG_KHAI).unwrap_or_default()
}

/// Chỉ tải qua https; riêng máy này (127.0.0.1/localhost) cho http để thử.
fn dia_chi_duoc_phep(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://127.0.0.1") || url.starts_with("http://localhost")
}

fn tai_ve(url: &str, dich: &Path) -> Result<(), String> {
    use windows::Win32::System::Com::Urlmon::URLDownloadToFileW;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    use windows::core::HSTRING;
    if !dia_chi_duoc_phep(url) {
        return Err("Địa chỉ tải không an toàn.".into());
    }
    let _ = fs::remove_file(dich);
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        URLDownloadToFileW(None, &HSTRING::from(url), &HSTRING::from(dich.as_os_str()), 0, None)
    }
    .map_err(|_| "Không tải được bản cập nhật. Kiểm tra mạng rồi thử lại.".to_string())
}

fn thu_muc() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(MA_APP).join("cap-nhat"))
}

fn tep_san_sang() -> Option<(PathBuf, PathBuf)> {
    let t = thu_muc()?;
    Some((t.join("moi.json"), t.join("moi.exe")))
}

/// Bản đã tải sẵn, kiểm lại chữ ký và mã băm (tệp nằm ở thư mục người dùng ghi được nên không tin mặc định).
fn doc_san_sang(khoa: &[u8]) -> Option<BanMoi> {
    let (json, exe) = tep_san_sang()?;
    let b: BanMoi = serde_json::from_slice(&fs::read(json).ok()?).ok()?;
    if !moi_hon(&b.version, hien_tai()) || !ban_hop_le(&b, khoa) {
        return None;
    }
    let bam = sha256(&fs::read(exe).ok()?)?;
    (ra_hex(&bam) == b.sha256.trim().to_ascii_lowercase()).then_some(b)
}

fn xoa_san_sang() {
    if let Some((json, exe)) = tep_san_sang() {
        let _ = fs::remove_file(json);
        let _ = fs::remove_file(exe);
    }
}

/// Kiểm một lần: có bản mới hợp lệ thì tải về và kiểm; trả về bản sẵn sàng (nếu có).
fn kiem_va_tai() -> Result<Option<BanMoi>, String> {
    let khoa = khoa_cong_khai();
    if let Some(b) = doc_san_sang(&khoa) {
        return Ok(Some(b));
    }
    let t = thu_muc().ok_or("Không tìm thấy thư mục dữ liệu.")?;
    fs::create_dir_all(&t).map_err(|_| "Không tạo được thư mục cập nhật.".to_string())?;
    let goc = std::env::var(BIEN_THU).unwrap_or_else(|_| DIA_CHI.to_string());
    let tam_json = t.join("latest.json.tai");
    let gio = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    tai_ve(&format!("{goc}?t={gio}"), &tam_json)?;
    let b: BanMoi = serde_json::from_slice(&fs::read(&tam_json).unwrap_or_default()).map_err(|_| "Thông tin bản mới bị lỗi.".to_string())?;
    let _ = fs::remove_file(&tam_json);
    if !moi_hon(&b.version, hien_tai()) {
        return Ok(None);
    }
    if !ban_hop_le(&b, &khoa) {
        return Err("Bản mới không có chữ ký đúng của tác giả, app bỏ qua.".into());
    }
    let tam_exe = t.join("moi.exe.tai");
    tai_ve(&b.url, &tam_exe)?;
    let bam = fs::read(&tam_exe).ok().and_then(|d| sha256(&d)).map(|h| ra_hex(&h));
    if bam.as_deref() != Some(b.sha256.trim().to_ascii_lowercase().as_str()) {
        let _ = fs::remove_file(&tam_exe);
        return Err("Bản tải về bị hỏng (sai mã kiểm), app bỏ qua.".into());
    }
    let (json, exe) = tep_san_sang().ok_or("Không tìm thấy thư mục dữ liệu.")?;
    fs::rename(&tam_exe, &exe).map_err(|_| "Không lưu được bản cập nhật.".to_string())?;
    fs::write(&json, serde_json::to_vec(&b).unwrap_or_default()).map_err(|_| "Không lưu được bản cập nhật.".to_string())?;
    Ok(Some(b))
}

/// Đổi exe đang chạy sang bản mới; lỗi thì trả lại như cũ. Trả về đường dẫn exe (để mở lại).
fn thay_exe(moi: &Path) -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|_| "Không tìm thấy file app.".to_string())?;
    let cu = PathBuf::from(format!("{}.cu", exe.display()));
    let _ = fs::remove_file(&cu);
    fs::rename(&exe, &cu).map_err(|_| "Không thay được file app (thư mục không cho ghi). Tải bản mới trên trang GitHub của app.".to_string())?;
    if fs::copy(moi, &exe).is_err() {
        let _ = fs::rename(&cu, &exe);
        return Err("Không chép được bản mới, app giữ nguyên bản cũ.".into());
    }
    xoa_san_sang();
    Ok(exe)
}

/// Mở bản mới, bảo nó chờ tiến trình này tắt hẳn; giữ cờ chạy ẩn nếu đang chạy ẩn.
fn mo_ban_moi(exe: &Path, an: bool) -> Result<(), String> {
    let mut lenh = std::process::Command::new(exe);
    lenh.arg(CO_CHO_PID).arg(std::process::id().to_string());
    if an {
        lenh.arg(crate::khoi_dong::CO_AN);
    }
    lenh.spawn().map(|_| ()).map_err(|_| "Không mở được bản mới.".to_string())
}

/// Bản chạy thử (debug) không tự kiểm, không tự thay, trừ khi đặt biến `AIO_CAP_NHAT_URL`.
fn tu_dong() -> bool {
    !cfg!(debug_assertions) || std::env::var_os(BIEN_THU).is_some()
}

/// Gọi đầu tiên khi app mở, trước khi tạo cửa sổ:
/// - được bản cũ mở sau khi cập nhật thì chờ bản cũ tắt hẳn (để WebView2 và khóa một-bản-chạy được nhả), xóa exe cũ;
/// - còn bản mới đã tải xong mà chưa thay (người dùng chưa bấm) thì thay luôn, mở bản mới và thoát tiến trình này.
pub fn sau_khi_mo() {
    let args: Vec<String> = std::env::args().collect();
    let cho = args.iter().position(|a| a == CO_CHO_PID).and_then(|i| args.get(i + 1)).and_then(|p| p.parse::<u32>().ok());
    if let Some(pid) = cho {
        cho_tien_trinh(pid);
    }
    if let Ok(exe) = std::env::current_exe() {
        let cu = PathBuf::from(format!("{}.cu", exe.display()));
        for _ in 0..if cho.is_some() { 10 } else { 1 } {
            if !cu.exists() || fs::remove_file(&cu).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    }
    if tu_dong()
        && doc_san_sang(&khoa_cong_khai()).is_some()
        && let Some((_, exe_moi)) = tep_san_sang()
    {
        let an = args.iter().any(|a| a == crate::khoi_dong::CO_AN);
        if thay_exe(&exe_moi).and_then(|exe| mo_ban_moi(&exe, an)).is_ok() {
            std::process::exit(0);
        }
    }
}

fn cho_tien_trinh(pid: u32) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            let _ = WaitForSingleObject(h, 15_000);
            let _ = CloseHandle(h);
        }
    }
    // tiến trình WebView2 của bản cũ tắt sau bản cũ một chút
    std::thread::sleep(Duration::from_millis(1500));
}

fn bao(app: &AppHandle, sua: impl FnOnce(&mut TrangThaiCapNhat)) {
    let tt = {
        let cn = app.state::<CapNhat>();
        let mut t = cn.0.lock().unwrap();
        sua(&mut t);
        t.clone()
    };
    let _ = app.emit("cap-nhat", tt);
}

/// Kiểm ngay (nút "Kiểm tra bản mới" hoặc vòng nền). Chạy trong luồng riêng, kết quả báo qua sự kiện "cap-nhat".
pub fn kiem(app: &AppHandle) {
    {
        let cn = app.state::<CapNhat>();
        let mut t = cn.0.lock().unwrap();
        if t.dang_kiem {
            return;
        }
        t.dang_kiem = true;
    }
    bao(app, |_| {});
    let app = app.clone();
    std::thread::spawn(move || {
        let kq = kiem_va_tai();
        bao(&app, |t| {
            t.dang_kiem = false;
            match kq {
                Ok(b) => {
                    t.moi_nhat = b.is_none();
                    t.san_sang = b;
                    t.loi = None;
                }
                Err(e) => t.loi = Some(e),
            }
        });
    });
}

/// Khởi tạo lúc mở app (sau `sau_khi_mo`): nhớ trạng thái, chạy vòng kiểm nền (bản phát hành).
pub fn khoi_tao(app: &AppHandle) {
    let san_sang = doc_san_sang(&khoa_cong_khai());
    app.manage(CapNhat(Mutex::new(TrangThaiCapNhat { hien_tai: hien_tai().into(), san_sang, ..Default::default() })));
    if !tu_dong() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(CHO_LAN_DAU);
        loop {
            kiem(&app);
            std::thread::sleep(CHU_KY_KIEM);
        }
    });
}

/// Người dùng bấm "Cập nhật ngay": thay exe, mở bản mới, thoát bản này.
pub fn ap_dung(app: &AppHandle) -> Result<(), String> {
    doc_san_sang(&khoa_cong_khai()).ok_or("Chưa có bản mới tải xong. Bấm Kiểm tra bản mới.")?;
    let (_, exe_moi) = tep_san_sang().ok_or("Không tìm thấy bản cập nhật.")?;
    let exe = thay_exe(&exe_moi)?;
    let an = app.get_webview_window("main").is_some_and(|w| !w.is_visible().unwrap_or(true));
    mo_ban_moi(&exe, an)?;
    app.exit(0);
    Ok(())
}

pub fn trang_thai(app: &AppHandle) -> TrangThaiCapNhat {
    app.state::<CapNhat>().0.lock().unwrap().clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_sanh_phien_ban() {
        assert!(moi_hon("1.0.1", "1.0.0"));
        assert!(moi_hon("v1.10.0", "1.9.9"));
        assert!(moi_hon("2.0", "1.9.9"));
        assert!(!moi_hon("1.0.0", "1.0.0"));
        assert!(!moi_hon("1.0", "1.0.0"));
        assert!(!moi_hon("0.9.9", "1.0.0"));
    }

    #[test]
    fn doi_hex() {
        assert_eq!(tu_hex("00ff10"), Some(vec![0, 255, 16]));
        assert_eq!(tu_hex("0"), None);
        assert_eq!(tu_hex("zz"), None);
        assert_eq!(ra_hex(&[0, 255, 16]), "00ff10");
    }

    #[test]
    fn bam_sha256() {
        // SHA-256("abc")
        assert_eq!(ra_hex(&sha256(b"abc").unwrap()), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn chi_tai_dia_chi_an_toan() {
        assert!(dia_chi_duoc_phep("https://github.com/x"));
        assert!(dia_chi_duoc_phep("http://127.0.0.1:8765/latest.json"));
        assert!(!dia_chi_duoc_phep("http://example.com/a.exe"));
        assert!(!dia_chi_duoc_phep("file:///C:/a.exe"));
    }

    /// Cặp khóa thử (không dùng phát hành) và chữ ký tạo bằng .NET ECDsa.SignData (SHA-256, dạng r||s).
    #[test]
    fn kiem_chu_ky() {
        let khoa = tu_hex(KHOA_THU).unwrap();
        let b = BanMoi {
            version: "9.9.9".into(),
            ghi_chu: String::new(),
            url: "https://example.com/a.exe".into(),
            sha256: SHA_THU.into(),
            chu_ky: CHU_KY_THU.into(),
        };
        assert!(ban_hop_le(&b, &khoa));
        // đổi phiên bản hay mã băm thì chữ ký không còn đúng
        assert!(!ban_hop_le(&BanMoi { version: "9.9.8".into(), ..b.clone() }, &khoa));
        assert!(!ban_hop_le(&BanMoi { sha256: "00".repeat(32), ..b.clone() }, &khoa));
        // khóa rỗng (chưa đặt khóa thật) thì không nhận gì
        assert!(!ban_hop_le(&b, &[0u8; 64]));
    }

    const KHOA_THU: &str = "de6b920ddd228d6bca027f5691e3155ee0a76108a428d6efa2a95c8684a3df15dc881cb76c233dace935732f85bdaf45a240748abf838ccd2fcf49165470b135";
    const SHA_THU: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    const CHU_KY_THU: &str = "e8b05669aaebcd5482857e81a738db3e21dfa6a0b5bb48dcbb107b68169d76ba221a0a332a259a630a5fc9e5dbb84af26decf8c2223f177196aa786560d40a4d";
}
