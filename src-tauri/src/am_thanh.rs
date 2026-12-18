//! Đổi đầu ra âm thanh mặc định của Windows sang tai nghe vừa chọn.
//! Windows không có API công khai cho việc này; dùng giao diện COM IPolicyConfig (cách các app đổi loa vẫn dùng).
//!
//! Đo trên máy này (18/12/2026): Bluetooth chỉ phát ra một tai nghe mỗi lúc. App nào còn phát vào tai nghe cũ
//! (ví dụ UltraViewer giữ luồng mở liên tục) thì tai nghe mới không mở được luồng phát (`0x8889000F`),
//! trình duyệt báo "Lỗi tái tạo âm thanh". Vì vậy: đổi loa, chờ app chuyển theo, kiểm tai nghe mới;
//! không phát được thì trả loa cũ và nói rõ app nào đang giữ.
#![allow(non_snake_case)]

use std::time::{Duration, Instant};
use windows::Win32::Devices::FunctionDiscovery::PKEY_DeviceInterface_FriendlyName;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AudioSessionStateActive, DEVICE_STATE, DEVICE_STATE_ACTIVE, DEVICE_STATEMASK_ALL, ERole, IAudioClient,
    IAudioRenderClient, IAudioSessionControl2, IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole,
    eMultimedia, eRender,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantClear;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, STGM_READ};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::System::Variant::VT_LPWSTR;
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, IUnknown_Vtbl, Interface, PCWSTR, PWSTR, interface};

const CLSID_POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

/// Sau khi đổi loa, thử mở luồng phát vào loa mới tới chừng này (nhạc đã dừng trước khi đổi nên thường được ngay).
const CHO_PHAT_DUOC: Duration = Duration::from_secs(3);
/// Chờ Windows nối phần âm thanh sau lệnh Kết nối. Đo 18/12/2026: Buds Pro có lúc mất ~20 s mới có âm thanh.
const CHO_NOI_AM: Duration = Duration::from_secs(30);

/// Chỉ thứ tự hàm là quan trọng: SetDefaultEndpoint là hàm thứ 11 sau IUnknown. Các hàm trước không gọi tới.
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn GetMixFormat(&self) -> HRESULT;
    fn GetDeviceFormat(&self) -> HRESULT;
    fn ResetDeviceFormat(&self) -> HRESULT;
    fn SetDeviceFormat(&self) -> HRESULT;
    fn GetProcessingPeriod(&self) -> HRESULT;
    fn SetProcessingPeriod(&self) -> HRESULT;
    fn GetShareMode(&self) -> HRESULT;
    fn SetShareMode(&self) -> HRESULT;
    fn GetPropertyValue(&self) -> HRESULT;
    fn SetPropertyValue(&self) -> HRESULT;
    fn SetDefaultEndpoint(&self, id: PCWSTR, vai_tro: ERole) -> HRESULT;
}

/// Đặt loa mặc định (nhạc, video, hệ thống) là đầu ra "Headphones" của tai nghe có tên Bluetooth `ten`
/// (đầu ra "Hands-Free" có tên khác nên không bị chọn). `bluetooth`: tên mọi tai nghe/loa Bluetooth đã ghép,
/// để tìm app đang giữ một tai nghe khác.
pub fn dat_mac_dinh(ten: &str, bluetooth: Vec<String>) -> Result<(), String> {
    let ten = ten.to_string();
    // luồng riêng để khởi tạo COM kiểu MTA, không đụng luồng giao diện
    std::thread::spawn(move || unsafe {
        let khoi_tao = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let kq = dat(&ten, &bluetooth);
        if khoi_tao {
            CoUninitialize();
        }
        kq
    })
    .join()
    .unwrap_or_else(|_| Err("Lỗi khi đổi loa của Windows.".into()))
}

/// Đặt loa mặc định theo id đầu ra (loa máy tính, jack, USB...): đầu ra không qua Bluetooth nên không vướng giới hạn một luồng.
pub fn dat_mac_dinh_id(id: String) -> Result<(), String> {
    trong_com(move || unsafe {
        dat_loa(&id)?;
        // chờ loa mới nhận luồng rồi mới để nhạc phát tiếp
        let lk: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(loi)?;
        let h = HSTRING::from(id.as_str());
        if let Ok(tb) = lk.GetDevice(PCWSTR(h.as_ptr())) {
            cho_phat_duoc(&tb, CHO_PHAT_DUOC);
        }
        Ok(())
    })
    .unwrap_or_else(|| Err("Lỗi khi đổi loa của Windows.".into()))
}

/// Chờ loa mặc định hiện tại mở được luồng phát (tối đa 3 giây), để nhạc phát tiếp không báo lỗi.
pub fn cho_mac_dinh_phat_duoc() -> bool {
    trong_com(|| unsafe {
        CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .and_then(|lk| lk.GetDefaultAudioEndpoint(eRender, eMultimedia))
            .is_ok_and(|tb| cho_phat_duoc(&tb, CHO_PHAT_DUOC))
    })
    .unwrap_or(false)
}

/// Chạy `f` trên luồng riêng đã khởi tạo COM kiểu MTA (luồng lệnh Tauri không chắc có COM).
pub(crate) fn trong_com<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    std::thread::spawn(move || {
        // SAFETY: khởi tạo và hủy COM trên chính luồng này.
        let khoi_tao = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        let kq = f();
        if khoi_tao {
            unsafe { CoUninitialize() };
        }
        kq
    })
    .join()
    .ok()
}

/// Đầu ra của một thiết bị Bluetooth ở một lần xem.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DauRaBt {
    /// Đầu ra phát nhạc (mang đúng tên Bluetooth) đang bật.
    pub co_am: bool,
    /// Loa mặc định là một đầu ra của thiết bị này.
    pub mac_dinh: bool,
    /// App đang có luồng phát vào thiết bị (mọi đầu ra mang tên nó, kể cả bản Hands-Free).
    pub app: Vec<String>,
}

/// Đầu ra của từng thiết bị Bluetooth tên `ten` (cùng thứ tự). Gọi trên luồng đã khởi tạo COM.
pub fn dau_ra_bt(ten: &[String]) -> Vec<DauRaBt> {
    let mut ra = vec![DauRaBt::default(); ten.len()];
    unsafe {
        let Ok(lk) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return ra };
        let id_md = lk.GetDefaultAudioEndpoint(eRender, eMultimedia).ok().and_then(|d| id_cua(&d).ok());
        for (tb, t) in cac_loa(&lk) {
            let Some(i) = ten.iter().position(|x| *x == t).or_else(|| ten.iter().position(|x| t.starts_with(&format!("{x} ")))) else {
                continue;
            };
            if ten[i] == t {
                ra[i].co_am = true;
            }
            if id_md.is_some() && id_cua(&tb).ok() == id_md {
                ra[i].mac_dinh = true;
            }
            ra[i].app.extend(app_tren(&tb));
        }
    }
    ra
}

/// Tên giao diện của loa mặc định hiện tại (với tai nghe Bluetooth là đúng tên Bluetooth).
pub fn ten_loa_mac_dinh() -> Option<String> {
    std::thread::spawn(|| unsafe {
        let khoi_tao = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let ten = (|| {
            let lk: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let id = id_cua(&lk.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?).ok()?;
            cac_loa(&lk).into_iter().find(|(tb, _)| id_cua(tb).ok().as_deref() == Some(id.as_str())).map(|(_, t)| t)
        })();
        if khoi_tao {
            CoUninitialize();
        }
        ten
    })
    .join()
    .ok()
    .flatten()
}

unsafe fn dat(ten: &str, bluetooth: &[String]) -> Result<(), String> {
    unsafe {
        let lk: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(loi)?;
        let tim = || cac_loa(&lk).into_iter().find(|(_, t)| t == ten).map(|(d, _)| d);
        let dich = match tim() {
            Some(d) => d,
            None => {
                // chưa có đầu ra (người gọi đã gửi lệnh nối phần âm thanh): chờ Windows nối xong
                let han = Instant::now() + CHO_NOI_AM;
                loop {
                    if let Some(d) = tim() {
                        break d;
                    }
                    if Instant::now() >= han {
                        return Err(format!(
                            "Máy tính chưa nối được phần âm thanh của \"{ten}\" (tai nghe có thể đang trong hộp sạc hoặc đang phát cho điện thoại). \
                             Lấy tai nghe ra đeo, chờ vài giây rồi thử lại."
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(300));
                }
            }
        };
        let id_dich = id_cua(&dich)?;
        let id_cu = lk.GetDefaultAudioEndpoint(eRender, eMultimedia).ok().and_then(|d| id_cua(&d).ok());
        if id_cu.as_deref() == Some(id_dich.as_str()) {
            return Ok(());
        }
        // app đang phát vào một tai nghe Bluetooth khác mà không phải loa mặc định: app đó không đi theo loa mặc định,
        // đổi loa xong nó vẫn giữ Bluetooth nên tai nghe mới sẽ không phát được
        let bo_qua = [id_dich.as_str(), id_cu.as_deref().unwrap_or("")];
        let giu = app_dang_giu(&lk, bluetooth, &bo_qua);
        if !giu.is_empty() {
            return Err(bao_bi_giu(ten, &giu));
        }
        dat_loa(&id_dich)?;
        if cho_phat_duoc(&dich, CHO_PHAT_DUOC) {
            return Ok(());
        }
        // tai nghe mới chưa phát được: trả loa cũ (nếu còn) để nhạc đang nghe không mất
        if let Some(id) = id_cu.as_deref().filter(|id| dang_bat_id(id)) {
            let _ = dat_loa(id);
        }
        let giu = app_dang_giu(&lk, bluetooth, &[id_dich.as_str()]);
        Err(if giu.is_empty() {
            format!(
                "\"{ten}\" đang nối nhưng chưa nhận phát nhạc từ máy tính, nên vẫn giữ loa cũ. \
                 Lấy tai nghe ra khỏi hộp sạc rồi thử lại. Nếu tai nghe đang nối cả điện thoại: \
                 bật \"Nối cùng lúc 2 máy\" hoặc ngắt điện thoại."
            )
        } else {
            bao_bi_giu(ten, &giu)
        })
    }
}

fn bao_bi_giu(ten: &str, giu: &[(String, String)]) -> String {
    let mut app: Vec<&str> = giu.iter().map(|(a, _)| a.as_str()).collect();
    app.dedup();
    let app = app.join(", ");
    let loa = &giu[0].1;
    format!(
        "Chưa chuyển được sang \"{ten}\": {app} đang giữ âm thanh ở \"{loa}\". Máy này chỉ phát ra một tai nghe Bluetooth mỗi lúc. \
         Tắt {app} (hoặc đổi loa trong {app}) rồi chuyển lại."
    )
}

/// Loa mặc định (đa phương tiện) của Windows: (id, tên giao diện, còn bật). Gọi trên luồng đã khởi tạo COM.
pub fn loa_mac_dinh() -> Option<(String, String, bool)> {
    unsafe {
        let lk: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let tb = lk.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
        let id = id_cua(&tb).ok()?;
        let ten = crate::am_luong::doc_chu(&tb, &PKEY_DeviceInterface_FriendlyName).unwrap_or_default();
        Some((id, ten, tb.GetState().is_ok_and(|s| s == DEVICE_STATE_ACTIVE)))
    }
}

/// Đầu ra `id` còn bật không. Gọi trên luồng đã khởi tạo COM.
pub fn dang_bat_id(id: &str) -> bool {
    unsafe {
        let Ok(lk) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return false };
        let h = HSTRING::from(id);
        lk.GetDevice(PCWSTR(h.as_ptr())).and_then(|tb| tb.GetState()).is_ok_and(|s| s == DEVICE_STATE_ACTIVE)
    }
}

/// Trạng thái đầu ra mang đúng tên Bluetooth `ten`: 1 đã có âm thanh, 8 nối Bluetooth nhưng chưa nối âm thanh,
/// 4 không có mặt; nhiều đầu ra trùng tên thì lấy trạng thái tốt nhất; None nếu Windows không có đầu ra nào mang tên đó.
pub fn trang_thai_am(ten: &str) -> Option<u32> {
    let ten = ten.to_string();
    std::thread::spawn(move || unsafe {
        let khoi_tao = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let kq = (|| {
            let lk: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let ds = lk.EnumAudioEndpoints(eRender, DEVICE_STATE(DEVICE_STATEMASK_ALL)).ok()?;
            let hang = |s: u32| match s {
                1 => 3,
                8 => 2,
                4 => 1,
                _ => 0,
            };
            let mut tot: Option<u32> = None;
            for i in 0..ds.GetCount().unwrap_or(0) {
                let Ok(tb) = ds.Item(i) else { continue };
                if crate::am_luong::doc_chu(&tb, &PKEY_DeviceInterface_FriendlyName).as_deref() != Some(ten.as_str()) {
                    continue;
                }
                let Ok(s) = tb.GetState() else { continue };
                if tot.is_none_or(|t| hang(s.0) > hang(t)) {
                    tot = Some(s.0);
                }
            }
            tot
        })();
        if khoi_tao {
            CoUninitialize();
        }
        kq
    })
    .join()
    .ok()
    .flatten()
}

pub(crate) fn loi(e: windows::core::Error) -> String {
    format!("mã {:#010X}", e.code().0 as u32)
}

/// Các đầu ra đang bật, kèm tên giao diện (với tai nghe Bluetooth là đúng tên Bluetooth).
unsafe fn cac_loa(lk: &IMMDeviceEnumerator) -> Vec<(IMMDevice, String)> {
    let mut ra = Vec::new();
    unsafe {
        let Ok(ds) = lk.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else { return ra };
        for i in 0..ds.GetCount().unwrap_or(0) {
            let Ok(tb) = ds.Item(i) else { continue };
            let Ok(kho) = tb.OpenPropertyStore(STGM_READ) else { continue };
            let Ok(mut v) = kho.GetValue(&PKEY_DeviceInterface_FriendlyName) else { continue };
            let ten = if v.Anonymous.Anonymous.vt == VT_LPWSTR {
                v.Anonymous.Anonymous.Anonymous.pwszVal.to_string().ok()
            } else {
                None
            };
            let _ = PropVariantClear(&mut v);
            if let Some(ten) = ten {
                ra.push((tb, ten));
            }
        }
    }
    ra
}

pub(crate) unsafe fn id_cua(tb: &IMMDevice) -> Result<String, String> {
    unsafe {
        let id = tb.GetId().map_err(loi)?;
        let s = id.to_string().unwrap_or_default();
        CoTaskMemFree(Some(id.0 as _));
        Ok(s)
    }
}

unsafe fn dat_loa(id: &str) -> Result<(), String> {
    unsafe {
        let h = HSTRING::from(id);
        let pc: IPolicyConfig = CoCreateInstance(&CLSID_POLICY_CONFIG, None, CLSCTX_ALL).map_err(loi)?;
        for vai_tro in [eMultimedia, eConsole] {
            pc.SetDefaultEndpoint(PCWSTR(h.as_ptr()), vai_tro).ok().map_err(|e| format!("Không đổi được loa của Windows ({}).", loi(e)))?;
        }
        Ok(())
    }
}

/// (tên app, tên tai nghe) cho mỗi app đang phát vào một tai nghe Bluetooth, trừ các loa có id trong `bo_qua`.
unsafe fn app_dang_giu(lk: &IMMDeviceEnumerator, bluetooth: &[String], bo_qua: &[&str]) -> Vec<(String, String)> {
    let mut ra = Vec::new();
    unsafe {
        for (tb, ten) in cac_loa(lk) {
            if !bluetooth.iter().any(|b| *b == ten) || id_cua(&tb).is_ok_and(|id| bo_qua.contains(&id.as_str())) {
                continue;
            }
            ra.extend(app_tren(&tb).into_iter().map(|a| (a, ten.clone())));
        }
    }
    ra
}

/// Tên các app (trừ chính app này) đang có luồng phát chạy trên đầu ra `tb`.
unsafe fn app_tren(tb: &IMMDevice) -> Vec<String> {
    let mut ra = Vec::new();
    let cua_minh = std::process::id();
    unsafe {
        let Ok(ql) = tb.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { return ra };
        let Ok(ds) = ql.GetSessionEnumerator() else { return ra };
        for j in 0..ds.GetCount().unwrap_or(0) {
            let Ok(phien) = ds.GetSession(j) else { continue };
            if phien.GetState().ok() != Some(AudioSessionStateActive) {
                continue;
            }
            let pid = phien.cast::<IAudioSessionControl2>().and_then(|c| c.GetProcessId()).unwrap_or(0);
            if pid != 0 && pid != cua_minh {
                let ten = ten_app(pid);
                if !ra.contains(&ten) {
                    ra.push(ten);
                }
            }
        }
    }
    ra
}

/// Tên tệp chạy của tiến trình (bỏ đuôi .exe), ví dụ "UltraViewer_Desktop".
fn ten_app(pid: u32) -> String {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return format!("app #{pid}") };
        let mut buf = [0u16; 520];
        let mut dai = buf.len() as u32;
        let kq = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut dai);
        let _ = CloseHandle(h);
        if kq.is_err() {
            return format!("app #{pid}");
        }
        let duong = String::from_utf16_lossy(&buf[..dai as usize]);
        let ten = duong.rsplit('\\').next().unwrap_or(&duong);
        ten.strip_suffix(".exe").unwrap_or(ten).to_string()
    }
}

/// Thử mở luồng phát vào loa mỗi 300 ms cho tới khi được hoặc hết `han`.
unsafe fn cho_phat_duoc(tb: &IMMDevice, han: Duration) -> bool {
    let het = Instant::now() + han;
    loop {
        if unsafe { thu_mo(tb) }.is_ok() {
            return true;
        }
        if Instant::now() >= het {
            return false;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// Mở thử một luồng phát im lặng vào loa rồi đóng ngay: lỗi nghĩa là loa chưa phát được.
unsafe fn thu_mo(tb: &IMMDevice) -> Result<(), String> {
    unsafe {
        let client: IAudioClient = tb.Activate(CLSCTX_ALL, None).map_err(loi)?;
        let dang = client.GetMixFormat().map_err(loi)?;
        let kq = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 2_000_000, 0, dang, None);
        CoTaskMemFree(Some(dang as _));
        kq.map_err(loi)?;
        let co = client.GetBufferSize().map_err(loi)?;
        let render: IAudioRenderClient = client.GetService().map_err(loi)?;
        render.GetBuffer(co).map_err(loi)?;
        render.ReleaseBuffer(co, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32).map_err(loi)?;
        client.Start().map_err(loi)?;
        let _ = client.Stop();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chạy tay (chỉ đọc, không đổi loa): `cargo test kiem_loa -- --ignored --nocapture`.
    /// In loa nào mở được luồng phát và app nào đang giữ tai nghe Bluetooth.
    #[test]
    #[ignore]
    fn kiem_loa() {
        let bt: Vec<String> = crate::tai_nghe::ket_noi::liet_ke().into_iter().map(|t| t.ten).collect();
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let lk: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
            for (tb, ten) in cac_loa(&lk) {
                if bt.contains(&ten) {
                    println!("{ten}: mo luong phat {:?}", thu_mo(&tb));
                }
            }
            println!("app dang giu: {:?}", app_dang_giu(&lk, &bt, &[]));
            println!("loa mac dinh: {:?}", ten_loa_mac_dinh());
        }
    }
}
