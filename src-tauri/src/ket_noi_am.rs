//! Ngắt và nối lại thiết bị âm thanh Bluetooth, như nút "Kết nối"/"Ngắt kết nối" trong Cài đặt âm thanh của Windows:
//! gửi KSPROPERTY_ONESHOT_DISCONNECT / RECONNECT (bộ KSPROPSETID_BtAudio) tới bộ lọc âm thanh Bluetooth
//! của từng đầu ra mang tên thiết bị (bản "Headphones" và bản "Hands-Free").
//!
//! Máy có Intel Smart Sound (Bluetooth offload): đầu ra đang có âm thanh nối vào bộ lọc của Intel
//! (`intelaudio#…\intcbttoporender_…`), bộ lọc này nhận ONESHOT_DISCONNECT, trả Ok mà không ngắt gì (đo 18/12/2026).
//! Vì vậy nút Ngắt dùng `ket_noi::ngat_lien_ket` (ngắt hẳn liên kết), chỉ dùng `ngat` ở đây làm dự phòng.
//! Đầu ra đã rút thì nối vào bộ lọc Bluetooth gốc (`bthenum#…\src`), nên `noi` (RECONNECT) vẫn chạy.

use crate::am_luong::doc_chu;
use crate::am_thanh::loi;
use windows::Win32::Devices::FunctionDiscovery::PKEY_DeviceInterface_FriendlyName;
use windows::Win32::Media::Audio::{
    DEVICE_STATE, DEVICE_STATE_ACTIVE, DEVICE_STATE_UNPLUGGED, IDeviceTopology, IMMDevice, IMMDeviceEnumerator, IPart, MMDeviceEnumerator,
    eRender,
};
use windows::Win32::Media::KernelStreaming::{
    IKsControl, KSIDENTIFIER, KSIDENTIFIER_0, KSIDENTIFIER_0_0, KSPROPERTY_ONESHOT_DISCONNECT, KSPROPERTY_ONESHOT_RECONNECT,
    KSPROPERTY_TYPE_GET, KSPROPSETID_BtAudio,
};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::core::{Interface, PCWSTR};

pub fn ngat(ten: &str) -> Result<(), String> {
    gui(ten, KSPROPERTY_ONESHOT_DISCONNECT.0 as u32)
        .map_err(|e| e.unwrap_or_else(|| format!("Không tìm thấy phần âm thanh của \"{ten}\" để ngắt. Ngắt trong Cài đặt Bluetooth của Windows.")))
}

pub fn noi(ten: &str) -> Result<(), String> {
    // vừa ngắt xong, Windows mất vài giây dựng lại đầu ra "đã rút" của thiết bị: chưa thấy thì thử lại
    let het = std::time::Instant::now() + std::time::Duration::from_secs(6);
    loop {
        match gui(ten, KSPROPERTY_ONESHOT_RECONNECT.0 as u32) {
            Err(None) if std::time::Instant::now() < het => std::thread::sleep(std::time::Duration::from_millis(500)),
            kq => {
                return kq.map_err(|e| {
                    e.unwrap_or_else(|| format!("\"{ten}\" chưa có phần âm thanh trong Windows (có thể chưa ghép xong). Kết nối trong Cài đặt Bluetooth của Windows."))
                });
            }
        }
    }
}

/// Gửi thuộc tính tới mọi đầu ra của thiết bị. Lỗi `None`: không có đầu ra nào mang tên đó.
fn gui(ten: &str, id: u32) -> Result<(), Option<String>> {
    let ten = ten.to_string();
    std::thread::spawn(move || unsafe {
        let khoi_tao = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let kq = (|| {
            let lk: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|e| Some(loi(e)))?;
            // thiết bị đã ngắt thì đầu ra ở trạng thái "đã rút" (unplugged), vẫn nối lại được
            let ds = lk.EnumAudioEndpoints(eRender, DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0)).map_err(|e| Some(loi(e)))?;
            let mut thay = false;
            let mut loi_cuoi = None;
            for i in 0..ds.GetCount().unwrap_or(0) {
                let Ok(tb) = ds.Item(i) else { continue };
                let Some(t) = doc_chu(&tb, &PKEY_DeviceInterface_FriendlyName) else { continue };
                if t != ten && !t.starts_with(&format!("{ten} ")) {
                    continue;
                }
                thay = true;
                let p = KSIDENTIFIER {
                    Anonymous: KSIDENTIFIER_0 { Anonymous: KSIDENTIFIER_0_0 { Set: KSPROPSETID_BtAudio, Id: id, Flags: KSPROPERTY_TYPE_GET } },
                };
                let mut n = 0u32;
                if let Err(e) = ks_cua(&lk, &tb)
                    .and_then(|ks| ks.KsProperty(&p, std::mem::size_of::<KSIDENTIFIER>() as u32, std::ptr::null_mut(), 0, &mut n))
                {
                    loi_cuoi = Some(format!("Windows không cho đổi kết nối của \"{ten}\" ({}).", loi(e)));
                } else {
                    loi_cuoi = None;
                }
            }
            match (thay, loi_cuoi) {
                (false, _) => Err(None),
                (true, Some(e)) => Err(Some(e)),
                (true, None) => Ok(()),
            }
        })();
        if khoi_tao {
            CoUninitialize();
        }
        kq
    })
    .join()
    .unwrap_or_else(|_| Err(Some("Lỗi khi đổi kết nối Bluetooth.".into())))
}

/// Đầu ra → bộ nối → phần ở phía bên kia (bộ lọc Bluetooth) → điều khiển KS của bộ lọc đó.
unsafe fn ks_cua(lk: &IMMDeviceEnumerator, tb: &IMMDevice) -> windows::core::Result<IKsControl> {
    unsafe {
        let topo: IDeviceTopology = tb.Activate(CLSCTX_ALL, None)?;
        let phan: IPart = topo.GetConnector(0)?.GetConnectedTo()?.cast()?;
        let id = phan.GetTopologyObject()?.GetDeviceId()?;
        let loc = lk.GetDevice(PCWSTR(id.0));
        CoTaskMemFree(Some(id.0 as _));
        loc?.Activate(CLSCTX_ALL, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chạy tay (chỉ đọc, không ngắt gì): `cargo test kiem_ks -- --ignored --nocapture`.
    /// In từng đầu ra: trạng thái, bộ lọc nó nối vào, bộ lọc có nhận lệnh ngắt không (chỉ hỏi BASICSUPPORT).
    #[test]
    #[ignore]
    fn kiem_ks() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let lk: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
            let ds = lk.EnumAudioEndpoints(eRender, DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0)).unwrap();
            for i in 0..ds.GetCount().unwrap() {
                let tb = ds.Item(i).unwrap();
                let ten = doc_chu(&tb, &PKEY_DeviceInterface_FriendlyName).unwrap_or_default();
                let loc = (|| -> windows::core::Result<String> {
                    let topo: IDeviceTopology = tb.Activate(CLSCTX_ALL, None)?;
                    let phan: IPart = topo.GetConnector(0)?.GetConnectedTo()?.cast()?;
                    Ok(phan.GetTopologyObject()?.GetDeviceId()?.to_string().unwrap_or_default())
                })();
                // BASICSUPPORT chỉ hỏi bộ lọc có nhận thuộc tính không, không làm gì
                let ho_tro = ks_cua(&lk, &tb).map(|ks| {
                    let p = KSIDENTIFIER {
                        Anonymous: KSIDENTIFIER_0 {
                            Anonymous: KSIDENTIFIER_0_0 {
                                Set: KSPROPSETID_BtAudio,
                                Id: KSPROPERTY_ONESHOT_DISCONNECT.0 as u32,
                                Flags: windows::Win32::Media::KernelStreaming::KSPROPERTY_TYPE_BASICSUPPORT,
                            },
                        },
                    };
                    let mut buf = [0u8; 64];
                    let mut n = 0u32;
                    ks.KsProperty(&p, std::mem::size_of::<KSIDENTIFIER>() as u32, buf.as_mut_ptr() as _, 64, &mut n).map(|_| n)
                });
                println!("{ten}: trang thai {:?}\n  loc {loc:?}\n  KS ngat {ho_tro:?}", tb.GetState().map(|s| s.0));
            }
        }
    }
}
