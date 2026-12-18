//! Mở cùng Windows: một giá trị trong `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` trỏ tới chính file exe,
//! kèm cờ `--an` để chạy ẩn ở khay. Bản portable có thể bị chép đi chỗ khác: mỗi lần mở app thì sửa lại đường dẫn.

use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW};
use windows::core::{HSTRING, w};

const KHOA: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const TEN: windows::core::PCWSTR = w!("AllInOneBluetoothSoundDevices");
/// Cờ dòng lệnh: mở app mà không hiện cửa sổ.
pub const CO_AN: &str = "--an";

fn lenh_hien_tai() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\" {CO_AN}", exe.display()))
}

fn doc() -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut cb = (buf.len() * 2) as u32;
    let kq = unsafe { RegGetValueW(HKEY_CURRENT_USER, KHOA, TEN, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut cb)) };
    if kq.is_err() {
        return None;
    }
    let n = (cb as usize / 2).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..n]).trim_end_matches('\0').to_string())
}

fn ghi(lenh: &str) -> Result<(), String> {
    let chu: Vec<u16> = lenh.encode_utf16().chain([0]).collect();
    let kq = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, KHOA, TEN, REG_SZ.0, Some(chu.as_ptr().cast()), (chu.len() * 2) as u32) };
    if kq.is_err() { Err("Windows không cho bật mở cùng Windows.".into()) } else { Ok(()) }
}

pub fn dang_bat() -> bool {
    doc().is_some()
}

pub fn dat(bat: bool) -> Result<(), String> {
    if bat {
        ghi(&lenh_hien_tai().ok_or("Không tìm thấy file chạy của app.")?)
    } else {
        let kq = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KHOA, TEN) };
        // chưa bật thì coi như đã tắt
        if kq.is_err() && dang_bat() { Err("Windows không cho tắt mở cùng Windows.".into()) } else { Ok(()) }
    }
}

/// Lần chạy đầu tiên thì bật sẵn mở cùng Windows; tệp đánh dấu ghi lại là đã bật một lần,
/// để người dùng tắt rồi thì không tự bật lại. Bản dev bỏ qua (exe dev cần máy chủ Vite).
pub fn bat_lan_dau(danh_dau: Option<std::path::PathBuf>) {
    let Some(p) = danh_dau else { return };
    if cfg!(debug_assertions) || p.exists() {
        return;
    }
    if !dang_bat() && dat(true).is_err() {
        return;
    }
    if let Some(cha) = p.parent() {
        let _ = std::fs::create_dir_all(cha);
    }
    let _ = std::fs::write(p, "");
}

/// Đang bật mà exe đã bị chép/chuyển đi chỗ khác thì trỏ lại vào exe đang chạy.
pub fn lam_moi_duong_dan() {
    if let (Some(cu), Some(moi)) = (doc(), lenh_hien_tai())
        && cu != moi
    {
        let _ = ghi(&moi);
    }
}

#[allow(dead_code)]
fn _kieu(_: HSTRING) {}
