//! Âm lượng từng đầu ra (loa, tai nghe, jack) và từng ứng dụng đang dùng đầu ra đó, như Bộ trộn âm lượng của Windows.
//! Đọc/ghi qua WASAPI: IAudioEndpointVolume (cả thiết bị), ISimpleAudioVolume (từng phiên âm thanh của app).

use crate::am_thanh::{id_cua, loi};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Mutex;
use windows::Win32::Devices::FunctionDiscovery::{PKEY_Device_DeviceDesc, PKEY_DeviceInterface_FriendlyName};
use windows::Win32::Foundation::{CloseHandle, PROPERTYKEY, S_OK};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, AudioSessionStateExpired, DEVICE_STATE_ACTIVE, IAudioSessionControl2, IAudioSessionManager2, IMMDevice,
    IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, PKEY_AudioEndpoint_FormFactor, eMultimedia, eRender,
};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::System::Com::StructuredStorage::PropVariantClear;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, STGM_READ};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::System::Variant::{VT_LPWSTR, VT_UI4};
use windows::core::{HSTRING, Interface, PWSTR};

/// Một đầu ra âm thanh đang bật. `muc` 0–100.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LoaAm {
    pub id: String,
    pub ten: String,
    pub mo_ta: String,
    /// "loa-may" (loa gắn trong máy), "jack" (cắm dây 3.5 mm), "usb", "hdmi" hoặc "khac".
    /// Tai nghe Bluetooth đi qua bộ âm thanh của máy nên cũng ra "jack": giao diện nhận Bluetooth theo tên trước.
    pub loai: &'static str,
    pub muc: u8,
    pub tat_tieng: bool,
    pub mac_dinh: bool,
    pub ung_dung: Vec<UngDungAm>,
}

/// Một ứng dụng có âm thanh trên một đầu ra. `khoa`: đường dẫn tệp chạy, hoặc "he-thong" cho âm thanh hệ thống.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UngDungAm {
    pub khoa: String,
    pub ten: String,
    pub muc: u8,
    pub tat_tieng: bool,
    pub dang_phat: bool,
}

const KHOA_HE_THONG: &str = "he-thong";

/// Tên hiển thị của app theo đường dẫn tệp chạy, nhớ lại để lần đọc sau (mỗi 1–2 giây) khỏi mở tệp.
static TEN_APP: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// Mọi đầu ra đang bật, loa mặc định đứng đầu, kèm các app có âm thanh trên từng đầu ra.
pub fn lay() -> Result<Vec<LoaAm>, String> {
    trong_com(|| unsafe {
        let lk: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(loi)?;
        let id_mac_dinh = lk.GetDefaultAudioEndpoint(eRender, eMultimedia).ok().and_then(|d| id_cua(&d).ok());
        let ds = lk.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE).map_err(loi)?;
        let mut ra = Vec::new();
        for i in 0..ds.GetCount().unwrap_or(0) {
            let Ok(tb) = ds.Item(i) else { continue };
            let Ok(id) = id_cua(&tb) else { continue };
            let Ok(am) = tb.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) else { continue };
            ra.push(LoaAm {
                mac_dinh: id_mac_dinh.as_deref() == Some(id.as_str()),
                id,
                ten: doc_chu(&tb, &PKEY_DeviceInterface_FriendlyName).unwrap_or_else(|| "Thiết bị âm thanh".into()),
                mo_ta: doc_chu(&tb, &PKEY_Device_DeviceDesc).unwrap_or_default(),
                loai: phan_loai(&doc_chu(&tb, &PKEY_BO_AM_THANH).unwrap_or_default(), doc_so(&tb, &PKEY_AudioEndpoint_FormFactor)),
                muc: phan_tram(am.GetMasterVolumeLevelScalar().unwrap_or(0.0)),
                tat_tieng: am.GetMute().is_ok_and(|b| b.as_bool()),
                ung_dung: ung_dung(&tb),
            });
        }
        ra.sort_by_key(|l| !l.mac_dinh);
        Ok(ra)
    })
}

/// Đặt âm lượng (0–100) và/hoặc tắt tiếng cả một đầu ra.
pub fn chinh_loa(id: String, muc: Option<u8>, tat_tieng: Option<bool>) -> Result<(), String> {
    trong_com(move || unsafe {
        let am = thiet_bi(&id)?.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).map_err(loi_chinh)?;
        if let Some(m) = muc {
            am.SetMasterVolumeLevelScalar(f32::from(m.min(100)) / 100.0, std::ptr::null()).map_err(loi_chinh)?;
        }
        if let Some(t) = tat_tieng {
            am.SetMute(t, std::ptr::null()).map_err(loi_chinh)?;
        }
        Ok(())
    })
}

/// Đặt âm lượng và/hoặc tắt tiếng một app trên một đầu ra (mọi phiên âm thanh của app đó).
pub fn chinh_app(id_loa: String, khoa: String, muc: Option<u8>, tat_tieng: Option<bool>) -> Result<(), String> {
    trong_com(move || unsafe {
        let mut co = false;
        for (k, phien) in cac_phien(&thiet_bi(&id_loa)?) {
            let Ok(am) = phien.cast::<ISimpleAudioVolume>() else { continue };
            if k != khoa {
                continue;
            }
            co = true;
            if let Some(m) = muc {
                am.SetMasterVolume(f32::from(m.min(100)) / 100.0, std::ptr::null()).map_err(loi_chinh)?;
            }
            if let Some(t) = tat_tieng {
                am.SetMute(t, std::ptr::null()).map_err(loi_chinh)?;
            }
        }
        if co { Ok(()) } else { Err("Ứng dụng này vừa đóng hoặc đã ngừng phát âm thanh.".into()) }
    })
}

/// Chạy `f` trong luồng riêng có COM (MTA), không đụng luồng giao diện.
fn trong_com<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    std::thread::spawn(move || unsafe {
        let khoi_tao = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let kq = f();
        if khoi_tao {
            CoUninitialize();
        }
        kq
    })
    .join()
    .unwrap_or_else(|_| Err("Lỗi khi đọc âm lượng của Windows.".into()))
}

fn loi_chinh(e: windows::core::Error) -> String {
    format!("Không chỉnh được âm lượng ({}).", loi(e))
}

fn phan_tram(x: f32) -> u8 {
    (x * 100.0).round().clamp(0.0, 100.0) as u8
}

unsafe fn thiet_bi(id: &str) -> Result<IMMDevice, String> {
    unsafe {
        let lk: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(loi)?;
        lk.GetDevice(&HSTRING::from(id)).map_err(|_| "Thiết bị này vừa ngắt kết nối.".to_string())
    }
}

/// Mã thiết bị phần cứng chứa đầu ra ("{1}.USB\\VID_…", "{1}.INTELAUDIO\\…"): cho biết đầu ra cắm qua USB hay nằm trong máy.
const PKEY_BO_AM_THANH: PROPERTYKEY =
    PROPERTYKEY { fmtid: windows::core::GUID::from_u128(0xb3f8fa53_0004_438e_9003_51a46e139bfc), pid: 2 };

/// Phân loại đầu ra theo đường cắm và kiểu Windows ghi (EndpointFormFactor: 1 loa, 2 line, 3 tai nghe, 5 tai nghe có mic, 9 HDMI).
fn phan_loai(bo: &str, kieu: Option<u32>) -> &'static str {
    let bo = bo.to_ascii_uppercase();
    if bo.contains(".USB\\") || bo.starts_with("USB\\") {
        return "usb";
    }
    match kieu {
        Some(1) => "loa-may",
        Some(2 | 3 | 5) => "jack",
        Some(9) => "hdmi",
        _ => "khac",
    }
}

unsafe fn doc_so(tb: &IMMDevice, khoa: &PROPERTYKEY) -> Option<u32> {
    unsafe {
        let kho = tb.OpenPropertyStore(STGM_READ).ok()?;
        let mut v = kho.GetValue(khoa).ok()?;
        let n = (v.Anonymous.Anonymous.vt == VT_UI4).then(|| v.Anonymous.Anonymous.Anonymous.ulVal);
        let _ = PropVariantClear(&mut v);
        n
    }
}

pub(crate) unsafe fn doc_chu(tb: &IMMDevice, khoa: &PROPERTYKEY) -> Option<String> {
    unsafe {
        let kho = tb.OpenPropertyStore(STGM_READ).ok()?;
        let mut v = kho.GetValue(khoa).ok()?;
        let s = if v.Anonymous.Anonymous.vt == VT_LPWSTR { v.Anonymous.Anonymous.Anonymous.pwszVal.to_string().ok() } else { None };
        let _ = PropVariantClear(&mut v);
        s
    }
}

/// Các app (gộp theo tệp chạy) có phiên âm thanh chưa đóng trên đầu ra `tb`; app đang phát đứng đầu.
unsafe fn ung_dung(tb: &IMMDevice) -> Vec<UngDungAm> {
    let mut ra: Vec<UngDungAm> = Vec::new();
    unsafe {
        for (khoa, phien) in cac_phien(tb) {
            let Ok(am) = phien.cast::<ISimpleAudioVolume>() else { continue };
            let dang_phat = phien.GetState().ok() == Some(AudioSessionStateActive);
            if let Some(u) = ra.iter_mut().find(|u| u.khoa == khoa) {
                u.dang_phat |= dang_phat;
                continue;
            }
            ra.push(UngDungAm {
                ten: ten_hien_thi(&khoa),
                muc: phan_tram(am.GetMasterVolume().unwrap_or(0.0)),
                tat_tieng: am.GetMute().is_ok_and(|b| b.as_bool()),
                dang_phat,
                khoa,
            });
        }
    }
    ra.sort_by_key(|u| (!u.dang_phat, u.khoa == KHOA_HE_THONG, u.ten.to_lowercase()));
    ra
}

/// (khóa app, phiên) cho mọi phiên chưa hết hạn trên đầu ra, bỏ phiên của chính app này.
unsafe fn cac_phien(tb: &IMMDevice) -> Vec<(String, IAudioSessionControl2)> {
    let mut ra = Vec::new();
    let cua_minh = std::process::id();
    unsafe {
        let Ok(ql) = tb.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { return ra };
        let Ok(ds) = ql.GetSessionEnumerator() else { return ra };
        for j in 0..ds.GetCount().unwrap_or(0) {
            let Ok(phien) = ds.GetSession(j).and_then(|p| p.cast::<IAudioSessionControl2>()) else { continue };
            if phien.GetState().ok() == Some(AudioSessionStateExpired) {
                continue;
            }
            let khoa = if phien.IsSystemSoundsSession() == S_OK {
                KHOA_HE_THONG.to_string()
            } else {
                let pid = phien.GetProcessId().unwrap_or(0);
                if pid == 0 || pid == cua_minh {
                    continue;
                }
                let Some(d) = duong_dan(pid) else { continue };
                d
            };
            ra.push((khoa, phien));
        }
    }
    ra
}

fn duong_dan(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 520];
        let mut dai = buf.len() as u32;
        let kq = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut dai);
        let _ = CloseHandle(h);
        kq.ok()?;
        Some(String::from_utf16_lossy(&buf[..dai as usize]))
    }
}

fn ten_hien_thi(khoa: &str) -> String {
    if khoa == KHOA_HE_THONG {
        return "Âm thanh hệ thống".into();
    }
    let mut bo = TEN_APP.lock().unwrap();
    bo.get_or_insert_with(HashMap::new)
        .entry(khoa.to_string())
        .or_insert_with(|| {
            mo_ta_tep(khoa).unwrap_or_else(|| {
                let t = khoa.rsplit('\\').next().unwrap_or(khoa);
                t.strip_suffix(".exe").unwrap_or(t).to_string()
            })
        })
        .clone()
}

/// "Mô tả tệp" trong thông tin phiên bản của tệp chạy, ví dụ msedge.exe → "Microsoft Edge".
fn mo_ta_tep(duong: &str) -> Option<String> {
    unsafe {
        let h = HSTRING::from(duong);
        let co = GetFileVersionInfoSizeW(&h, None);
        if co == 0 {
            return None;
        }
        let mut buf = vec![0u8; co as usize];
        GetFileVersionInfoW(&h, None, co, buf.as_mut_ptr().cast()).ok()?;
        let mut p = std::ptr::null_mut();
        let mut dai = 0u32;
        if !VerQueryValueW(buf.as_ptr().cast(), &HSTRING::from("\\VarFileInfo\\Translation"), &mut p, &mut dai).as_bool() || dai < 4 {
            return None;
        }
        let (ngon_ngu, trang_ma) = (*(p as *const u16), *(p as *const u16).add(1));
        let khoa = HSTRING::from(format!("\\StringFileInfo\\{ngon_ngu:04x}{trang_ma:04x}\\FileDescription"));
        if !VerQueryValueW(buf.as_ptr().cast(), &khoa, &mut p, &mut dai).as_bool() || dai == 0 {
            return None;
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, dai as usize));
        let s = s.trim_end_matches('\0').trim().to_string();
        (!s.is_empty()).then_some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phan_loai_dau_ra() {
        assert_eq!(phan_loai(r"{1}.USB\VID_0D8C&PID_0014&MI_00\7&1", Some(1)), "usb");
        assert_eq!(phan_loai(r"{1}.SOUNDWIRE\SDCA_06&AGGREGATEDSPEAKER\7&1", Some(1)), "loa-may");
        assert_eq!(phan_loai(r"{1}.SOUNDWIRE\SDCA_06&DYNAMICENUMSPEAKER0\8&3", Some(5)), "jack");
        assert_eq!(phan_loai(r"{1}.HDAUDIO\FUNC_01&VEN_8086", Some(9)), "hdmi");
        assert_eq!(phan_loai("", None), "khac");
    }

    #[test]
    fn doi_phan_tram() {
        assert_eq!(phan_tram(0.0), 0);
        assert_eq!(phan_tram(0.625), 63);
        assert_eq!(phan_tram(1.2), 100);
        assert_eq!(phan_tram(-0.1), 0);
    }

    /// Chạy tay (chỉ đọc): `cargo test kiem_am_luong -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn kiem_am_luong() {
        for l in lay().unwrap() {
            println!("{}{} [{} | {}] {}%{}", if l.mac_dinh { "* " } else { "  " }, l.ten, l.mo_ta, l.loai, l.muc, if l.tat_tieng { " (tat tieng)" } else { "" });
            for u in l.ung_dung {
                println!("      {} {}%{}{}", u.ten, u.muc, if u.dang_phat { " dang phat" } else { "" }, if u.tat_tieng { " (tat tieng)" } else { "" });
            }
        }
    }
}
