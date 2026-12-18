//! Tìm tai nghe đã ghép và mở kênh RFCOMM (SPP) bằng Winsock. Mọi unsafe FFI nằm ở file này.

use std::mem::{size_of, zeroed};
use std::sync::Once;
use windows_sys::Win32::Devices::Bluetooth::{
    AF_BTH, BLUETOOTH_DEVICE_INFO, BLUETOOTH_DEVICE_SEARCH_PARAMS, BLUETOOTH_FIND_RADIO_PARAMS, BTHPROTO_RFCOMM, NS_BTH,
    BluetoothFindDeviceClose, BluetoothFindFirstDevice, BluetoothFindFirstRadio, BluetoothFindNextDevice, BluetoothFindNextRadio,
    BluetoothFindRadioClose, BluetoothGetDeviceInfo, SOCKADDR_BTH,
};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_ALLCLASSES, DIGCF_PRESENT, SP_DEVINFO_DATA, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
    SetupDiGetDeviceInstanceIdW, SetupDiGetDevicePropertyW,
};
use windows_sys::Win32::Devices::Properties::{DEVPROP_TYPE_BYTE, DEVPROPKEY};
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::System::Time::TzSpecificLocalTimeToSystemTime;
use windows_sys::Win32::Networking::WinSock::{
    SOCK_STREAM, SOCKADDR, SO_RCVTIMEO, SOL_SOCKET, WSADATA, WSAETIMEDOUT, WSAGetLastError,
    WSAStartup, closesocket, connect, recv, send, setsockopt, socket, LUP_RETURN_BLOB, WSALookupServiceBeginW, WSALookupServiceEnd,
    WSALookupServiceNextW, WSAQUERYSETW,
};
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::core::GUID;

#[derive(Debug, Clone)]
pub struct ThietBi {
    pub ten: String,
    pub dia_chi: u64,
    pub dang_noi: bool,
    pub pin_windows: Option<u8>,
    /// Loa (không phải tai nghe), theo lớp thiết bị Bluetooth.
    pub la_loa: bool,
    /// Lớp thiết bị Bluetooth (Class of Device).
    pub lop: u32,
    /// Lần cuối Windows dùng/thấy thiết bị (mili giây từ 1/1/1970), để xếp thiết bị dùng gần đây lên đầu.
    pub lan_dung: Option<i64>,
}

impl ThietBi {
    pub fn dia_chi_chu(&self) -> String {
        (0..6)
            .rev()
            .map(|i| format!("{:02X}", (self.dia_chi >> (i * 8)) & 0xFF))
            .collect::<Vec<_>>()
            .join(":")
    }
}

/// Lớp chính 0x04 (âm thanh/video) trong Class of Device.
fn la_am_thanh(cod: u32) -> bool {
    (cod >> 8) & 0x1F == 0x04
}

/// Giờ UTC của Windows → mili giây từ 1/1/1970; năm trước 1990 (chưa từng dùng) → None.
fn mili_giay(t: &SYSTEMTIME) -> Option<i64> {
    if t.wYear < 1990 {
        return None;
    }
    // số ngày từ 1/1/1970 theo lịch Gregory (thuật toán "days from civil")
    let (m, d) = (i64::from(t.wMonth), i64::from(t.wDay));
    let y = i64::from(t.wYear) - i64::from(m <= 2);
    let ky = y.div_euclid(400);
    let nam_ky = y - ky * 400;
    let ngay_nam = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let ngay = ky * 146_097 + nam_ky * 365 + nam_ky / 4 - nam_ky / 100 + ngay_nam - 719_468;
    Some(((ngay * 24 + i64::from(t.wHour)) * 60 + i64::from(t.wMinute)) * 60_000 + i64::from(t.wSecond) * 1000 + i64::from(t.wMilliseconds))
}

/// Giờ dùng/thấy thiết bị Bluetooth Windows ghi theo giờ máy (đo 18/12/2026: lệch đúng múi giờ +7): đổi sang UTC rồi tính.
fn mili_giay_gio_may(t: &SYSTEMTIME) -> Option<i64> {
    if t.wYear < 1990 {
        return None;
    }
    // SAFETY: con trỏ tới hai SYSTEMTIME hợp lệ; múi giờ null = múi giờ hiện tại của máy
    let mut utc: SYSTEMTIME = unsafe { zeroed() };
    if unsafe { TzSpecificLocalTimeToSystemTime(std::ptr::null(), t, &mut utc) } == 0 {
        return None;
    }
    mili_giay(&utc)
}

/// Lớp phụ của thiết bị âm thanh: 0x05 loa, 0x07 âm thanh di động, 0x08 âm thanh xe hơi, 0x0A dàn HiFi.
fn la_loa(cod: u32) -> bool {
    matches!((cod >> 2) & 0x3F, 0x05 | 0x07 | 0x08 | 0x0A)
}

fn guid_tu_u128(u: u128) -> GUID {
    GUID {
        data1: (u >> 96) as u32,
        data2: (u >> 80) as u16,
        data3: (u >> 64) as u16,
        data4: (u as u64).to_be_bytes(),
    }
}

/// Mọi thiết bị âm thanh Bluetooth đã ghép, kèm pin do Windows báo cho cái đang nối.
pub fn liet_ke() -> Vec<ThietBi> {
    let mut ds = liet_ke_nhanh();
    if ds.iter().any(|t| t.dang_noi) {
        let pin = pin_windows_theo_dia_chi();
        for t in ds.iter_mut().filter(|t| t.dang_noi) {
            t.pin_windows = pin.iter().find(|p| p.0 == t.dia_chi).map(|p| p.1);
        }
    }
    ds
}

/// Như `liet_ke` nhưng không đọc pin (nhanh, dùng cho vòng theo dõi dày).
pub fn liet_ke_nhanh() -> Vec<ThietBi> {
    let mut ds: Vec<ThietBi> = Vec::new();
    // SAFETY: các struct khởi tạo bằng 0 rồi điền dwSize đúng như tài liệu API; HANDLE tìm được đóng ở cuối.
    unsafe {
        let mut tim: BLUETOOTH_DEVICE_SEARCH_PARAMS = zeroed();
        tim.dwSize = size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32;
        tim.fReturnAuthenticated = 1;
        tim.fReturnRemembered = 1;
        tim.fReturnConnected = 1;
        tim.fReturnUnknown = 0;
        tim.fIssueInquiry = 0;
        let mut tt: BLUETOOTH_DEVICE_INFO = zeroed();
        tt.dwSize = size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
        let h = BluetoothFindFirstDevice(&tim, &mut tt);
        if h.is_null() {
            return ds;
        }
        loop {
            if la_am_thanh(tt.ulClassofDevice) {
                let n = tt.szName.iter().position(|c| *c == 0).unwrap_or(tt.szName.len());
                ds.push(ThietBi {
                    ten: String::from_utf16_lossy(&tt.szName[..n]),
                    dia_chi: tt.Address.Anonymous.ullLong,
                    dang_noi: tt.fConnected != 0,
                    pin_windows: None,
                    la_loa: la_loa(tt.ulClassofDevice),
                    lop: tt.ulClassofDevice,
                    lan_dung: mili_giay_gio_may(&tt.stLastUsed).max(mili_giay_gio_may(&tt.stLastSeen)),
                });
            }
            if BluetoothFindNextDevice(h, &mut tt) == 0 {
                break;
            }
        }
        BluetoothFindDeviceClose(h);
    }
    // dùng gần đây lên đầu
    ds.sort_by_key(|t| std::cmp::Reverse(t.lan_dung));
    ds
}

/// IOCTL_BTH_DISCONNECT_DEVICE (bthioctl.h): CTL_CODE(FILE_DEVICE_BLUETOOTH 0x41, 0x03, METHOD_BUFFERED, FILE_ANY_ACCESS).
const IOCTL_BTH_DISCONNECT_DEVICE: u32 = 0x0041_000C;

/// Gọi `f` với từng bộ phát Bluetooth của máy cho tới khi nó trả về Some.
fn voi_radio<T>(mut f: impl FnMut(HANDLE) -> Option<T>) -> Option<T> {
    // SAFETY: mỗi HANDLE bộ phát được đóng ngay sau khi dùng; HANDLE tìm kiếm đóng ở cuối.
    unsafe {
        let tim = BLUETOOTH_FIND_RADIO_PARAMS { dwSize: size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32 };
        let mut radio: HANDLE = std::ptr::null_mut();
        let h = BluetoothFindFirstRadio(&tim, &mut radio);
        if h.is_null() {
            return None;
        }
        let kq = loop {
            let kq = f(radio);
            CloseHandle(radio);
            if kq.is_some() || BluetoothFindNextRadio(h, &mut radio) == 0 {
                break kq;
            }
        };
        BluetoothFindRadioClose(h);
        kq
    }
}

/// Windows còn báo thiết bị đang nối Bluetooth không; None nếu không đọc được.
pub fn dang_noi(dia_chi: u64) -> Option<bool> {
    voi_radio(|radio| {
        // SAFETY: struct khởi tạo bằng 0, điền dwSize và địa chỉ như tài liệu API.
        unsafe {
            let mut tt: BLUETOOTH_DEVICE_INFO = zeroed();
            tt.dwSize = size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
            tt.Address.Anonymous.ullLong = dia_chi;
            (BluetoothGetDeviceInfo(radio, &mut tt) == 0).then_some(tt.fConnected != 0)
        }
    })
}

/// Ngắt hẳn liên kết Bluetooth với thiết bị (mọi phần: âm thanh, gọi điện, điều khiển), như nút "Ngắt kết nối"
/// trong Cài đặt Bluetooth của Windows. Thiết bị vẫn ghép, nối lại được.
pub fn ngat_lien_ket(dia_chi: u64) -> Result<(), String> {
    let mut ma_loi = 0u32;
    let ok = voi_radio(|radio| {
        let mut tra = 0u32;
        // SAFETY: bộ đệm vào là địa chỉ 8 byte sống tới hết lời gọi; không có bộ đệm ra.
        let kq = unsafe {
            DeviceIoControl(radio, IOCTL_BTH_DISCONNECT_DEVICE, &dia_chi as *const u64 as _, 8, std::ptr::null_mut(), 0, &mut tra, std::ptr::null_mut())
        };
        if kq != 0 {
            Some(())
        } else {
            ma_loi = unsafe { GetLastError() };
            None
        }
    });
    ok.ok_or_else(|| if ma_loi == 0 { "Không thấy bộ Bluetooth của máy.".to_string() } else { format!("Windows không cho ngắt (mã {ma_loi}).") })
}

/// Pin do Windows báo: thuộc tính {104EA319-6EE2-4701-BD47-8DDBF425BBE5} pid 2 (kiểu byte) trên các nút thiết bị
/// BTHENUM/BTHLE mà mã nhận dạng chứa địa chỉ MAC. Trả về danh sách (địa chỉ, %), rỗng nếu Windows không có.
fn pin_windows_theo_dia_chi() -> Vec<(u64, u8)> {
    const KHOA: DEVPROPKEY = DEVPROPKEY {
        fmtid: GUID { data1: 0x104EA319, data2: 0x6EE2, data3: 0x4701, data4: [0xBD, 0x47, 0x8D, 0xDB, 0xF4, 0x25, 0xBB, 0xE5] },
        pid: 2,
    };
    let mut ra: Vec<(u64, u8)> = Vec::new();
    duyet_nut(|ds, info, id| {
        let mut kieu: u32 = 0;
        let mut v: u8 = 0;
        let mut can: u32 = 0;
        // SAFETY: ds/info hợp lệ trong lúc duyệt; bộ đệm 1 byte đúng kiểu DEVPROP_TYPE_BYTE.
        let ok = unsafe { SetupDiGetDevicePropertyW(ds, info, &KHOA, &mut kieu, &mut v, 1, &mut can, 0) };
        if ok == 0 || kieu != DEVPROP_TYPE_BYTE || v > 100 {
            return;
        }
        if let Some(mac) = mac_trong_id(id) {
            if !ra.iter().any(|r| r.0 == mac) {
                ra.push((mac, v));
            }
        }
    });
    ra
}

/// Duyệt các nút thiết bị BTHENUM/BTHLE đang có, gọi `f` với mã nhận dạng (chữ hoa).
fn duyet_nut(mut f: impl FnMut(isize, &SP_DEVINFO_DATA, &str)) {
    for nguon in ["BTHENUM", "BTHLE"] {
        let ten_nguon: Vec<u16> = nguon.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: danh sách thiết bị được tạo, duyệt bằng chỉ số rồi hủy ở cuối; mọi bộ đệm có kích thước khai báo đúng.
        unsafe {
            let ds = SetupDiGetClassDevsW(std::ptr::null(), ten_nguon.as_ptr(), std::ptr::null_mut(), DIGCF_ALLCLASSES | DIGCF_PRESENT);
            if ds == -1 || ds == 0 {
                continue;
            }
            let mut i = 0;
            loop {
                let mut info: SP_DEVINFO_DATA = zeroed();
                info.cbSize = size_of::<SP_DEVINFO_DATA>() as u32;
                if SetupDiEnumDeviceInfo(ds, i, &mut info) == 0 {
                    break;
                }
                i += 1;
                let mut id = [0u16; 512];
                if SetupDiGetDeviceInstanceIdW(ds, &info, id.as_mut_ptr(), id.len() as u32, std::ptr::null_mut()) == 0 {
                    continue;
                }
                let n = id.iter().position(|c| *c == 0).unwrap_or(id.len());
                f(ds, &info, &String::from_utf16_lossy(&id[..n]).to_uppercase());
            }
            SetupDiDestroyDeviceInfoList(ds);
        }
    }
}

/// Phần mã phần cứng trong mã nhận dạng các nút của thiết bị, ví dụ "VID&0001009E_PID&400A" hoặc "LOCALMFG&005D".
pub(crate) fn ma_phan_cung(dia_chi: u64) -> Vec<String> {
    let mut ra: Vec<String> = Vec::new();
    duyet_nut(|_, _, id| {
        if mac_trong_id(id) != Some(dia_chi) {
            return;
        }
        // BTHENUM\{uuid dịch vụ}_VID&..._PID&...\... : lấy đoạn sau "}_" tới dấu "\"
        let Some(dau) = id.find("}_") else { return };
        let ma = id[dau + 2..].split('\\').next().unwrap_or("").to_string();
        if !ma.is_empty() && !ra.contains(&ma) {
            ra.push(ma);
        }
    });
    ra
}

/// Các bản ghi dịch vụ (SDP) thô của thiết bị, Windows lấy từ bộ nhớ đệm lúc ghép hoặc hỏi thiết bị.
pub(crate) fn ban_ghi_sdp(dia_chi: u64) -> Result<Vec<Vec<u8>>, String> {
    khoi_dong_winsock();
    let mut l2cap = guid_tu_u128(0x0000_0100_0000_1000_8000_0080_5F9B_34FB);
    let chu: String = (0..6).rev().map(|i| format!("{:02X}", (dia_chi >> (i * 8)) & 0xFF)).collect::<Vec<_>>().join(":");
    let ngu_canh: Vec<u16> = format!("({chu})").encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: cấu trúc truy vấn và bộ đệm sống tới hết hàm; đóng truy vấn ở cuối.
    unsafe {
        let mut q: WSAQUERYSETW = zeroed();
        q.dwSize = size_of::<WSAQUERYSETW>() as u32;
        q.lpServiceClassId = &mut l2cap;
        q.dwNameSpace = NS_BTH;
        q.lpszContext = ngu_canh.as_ptr() as *mut u16;
        let mut h: HANDLE = std::ptr::null_mut();
        if WSALookupServiceBeginW(&q, LUP_RETURN_BLOB, &mut h) != 0 {
            return Err(format!("Windows không đọc được dịch vụ Bluetooth (mã {}).", WSAGetLastError()));
        }
        let mut ra = Vec::new();
        let mut buf = vec![0u64; 8192];
        loop {
            let mut dai = (buf.len() * 8) as u32;
            let kq = buf.as_mut_ptr() as *mut WSAQUERYSETW;
            if WSALookupServiceNextW(h, LUP_RETURN_BLOB, &mut dai, kq) != 0 {
                break;
            }
            let b = (*kq).lpBlob;
            if !b.is_null() && !(*b).pBlobData.is_null() {
                ra.push(std::slice::from_raw_parts((*b).pBlobData, (*b).cbSize as usize).to_vec());
            }
        }
        WSALookupServiceEnd(h);
        Ok(ra)
    }
}

/// Thiết bị có khai dịch vụ `uuid` không, tìm trong bộ đệm SDP Windows lưu ở Registry
/// (`BTHPORT\Parameters\Devices\<địa chỉ>\CachedServices`). Chỉ đọc máy, không hỏi thiết bị nên gọi thường xuyên được.
pub(crate) fn sdp_co_uuid(dia_chi: u64, uuid: u128) -> bool {
    use windows::Win32::Foundation::ERROR_NO_MORE_ITEMS;
    use windows::Win32::System::Registry::{HKEY, HKEY_LOCAL_MACHINE, KEY_READ, RegCloseKey, RegEnumValueW, RegOpenKeyExW};
    let khoa = windows::core::HSTRING::from(format!(r"SYSTEM\CurrentControlSet\Services\BTHPORT\Parameters\Devices\{dia_chi:012x}\CachedServices"));
    // UUID 128 bit nằm trong bản ghi SDP theo thứ tự big-endian
    let can = uuid.to_be_bytes();
    let mut h = HKEY::default();
    let mut co = false;
    // SAFETY: khóa mở ở đây được đóng trước khi ra; bộ đệm tên và dữ liệu sống suốt vòng lặp.
    unsafe {
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, &khoa, None, KEY_READ, &mut h).is_err() {
            return false;
        }
        let mut du_lieu = vec![0u8; 16 * 1024];
        for i in 0..256 {
            let mut ten = [0u16; 64];
            let mut dai_ten = ten.len() as u32;
            let mut dai = du_lieu.len() as u32;
            let kq = RegEnumValueW(h, i, Some(windows::core::PWSTR(ten.as_mut_ptr())), &mut dai_ten, None, None, Some(du_lieu.as_mut_ptr()), Some(&mut dai));
            if kq == ERROR_NO_MORE_ITEMS {
                break;
            }
            if kq.is_ok() && du_lieu[..dai as usize].windows(16).any(|w| w == can) {
                co = true;
                break;
            }
        }
        let _ = RegCloseKey(h);
    }
    co
}

/// Tìm 12 chữ số hex liền nhau trong mã nhận dạng thiết bị và đọc thành địa chỉ.
fn mac_trong_id(id: &str) -> Option<u64> {
    // phần đầu chứa GUID dịch vụ (cũng có đoạn 12 chữ số hex), MAC nằm ở đoạn cuối
    let b = id.rsplit('\\').next()?.as_bytes();
    let mut i = 0;
    while i + 12 <= b.len() {
        let w = &b[i..i + 12];
        let truoc_ok = i == 0 || !b[i - 1].is_ascii_hexdigit();
        let sau_ok = i + 12 == b.len() || !b[i + 12].is_ascii_hexdigit();
        if truoc_ok && sau_ok && w.iter().all(u8::is_ascii_hexdigit) {
            return u64::from_str_radix(std::str::from_utf8(w).ok()?, 16).ok();
        }
        i += 1;
    }
    None
}

pub enum KetQuaDoc {
    DuLieu(usize),
    HetGio,
    Dong,
}

pub struct Kenh {
    s: usize,
}

fn khoi_dong_winsock() {
    static MOT_LAN: Once = Once::new();
    MOT_LAN.call_once(|| unsafe {
        let mut d: WSADATA = zeroed();
        WSAStartup(0x0202, &mut d);
    });
}

impl Kenh {
    pub fn mo(dia_chi: u64, uuid: u128) -> Result<Kenh, String> {
        khoi_dong_winsock();
        // SAFETY: socket/connect/setsockopt gọi đúng chữ ký; socket được đóng trong Drop.
        unsafe {
            let s = socket(AF_BTH as i32, SOCK_STREAM, BTHPROTO_RFCOMM as i32);
            if s == usize::MAX {
                return Err(format!("Không tạo được kênh Bluetooth (mã {}).", WSAGetLastError()));
            }
            let kenh = Kenh { s };
            let ms: u32 = 250;
            setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, &ms as *const u32 as *const u8, 4);
            let dia = SOCKADDR_BTH { addressFamily: AF_BTH, btAddr: dia_chi, serviceClassId: guid_tu_u128(uuid), port: 0 };
            let r = connect(s, &dia as *const SOCKADDR_BTH as *const SOCKADDR, size_of::<SOCKADDR_BTH>() as i32);
            if r != 0 {
                return Err(format!("Không mở được cổng điều khiển của tai nghe (mã {}).", WSAGetLastError()));
            }
            Ok(kenh)
        }
    }

    pub fn doc(&self, buf: &mut [u8]) -> KetQuaDoc {
        // SAFETY: buf hợp lệ trong suốt lời gọi.
        let n = unsafe { recv(self.s, buf.as_mut_ptr(), buf.len() as i32, 0) };
        if n > 0 {
            KetQuaDoc::DuLieu(n as usize)
        } else if n < 0 && unsafe { WSAGetLastError() } == WSAETIMEDOUT {
            KetQuaDoc::HetGio
        } else {
            KetQuaDoc::Dong
        }
    }

    pub fn ghi(&self, byte: &[u8]) -> Result<(), String> {
        // SAFETY: byte hợp lệ trong suốt lời gọi.
        let n = unsafe { send(self.s, byte.as_ptr(), byte.len() as i32, 0) };
        if n == byte.len() as i32 { Ok(()) } else { Err("Mất kết nối khi gửi lệnh.".into()) }
    }
}

impl Drop for Kenh {
    fn drop(&mut self) {
        // SAFETY: socket do Kenh sở hữu, chỉ đóng một lần.
        unsafe {
            closesocket(self.s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tai_nghe::hang;
    use std::time::{Duration, Instant};

    #[test]
    fn doi_gio_windows() {
        let gio = |y, mo, d, h, mi, s| SYSTEMTIME { wYear: y, wMonth: mo, wDayOfWeek: 0, wDay: d, wHour: h, wMinute: mi, wSecond: s, wMilliseconds: 0 };
        assert_eq!(mili_giay(&gio(2026, 12, 18, 12, 30, 15)), Some(1_797_597_015_000));
        assert_eq!(mili_giay(&gio(2000, 2, 29, 0, 0, 0)), Some(951_782_400_000));
        assert_eq!(mili_giay(&gio(1601, 1, 1, 0, 0, 0)), None);
    }

    #[test]
    fn phan_biet_loa_tai_nghe() {
        // lớp chính 0x04 (âm thanh), lớp phụ đặt ở bit 2–7
        let cod = |phu: u32| 0x24_0000 | (0x04 << 8) | (phu << 2);
        assert!(la_loa(cod(0x05)) && la_loa(cod(0x07)) && la_loa(cod(0x0A)));
        assert!(!la_loa(cod(0x01)) && !la_loa(cod(0x06)));
        assert!(la_am_thanh(cod(0x06)));
    }

    #[test]
    fn mac_trong_ma_thiet_bi() {
        assert_eq!(mac_trong_id("BTHENUM\\DEV_2852E0A1B2C3\\7&2F6E3E92&0&BLUETOOTHDEVICE_2852E0A1B2C3"), Some(0x2852E0A1B2C3));
        assert_eq!(mac_trong_id("BTHENUM\\{0000110B}_VID&0001005D_PID&0300\\7&1&0&2852E0A1B2C3_C00000000"), Some(0x2852E0A1B2C3));
        assert_eq!(mac_trong_id("BTHENUM\\{0000111E-0000-1000-8000-00805F9B34FB}_HCIBYPASS_LOCALMFG&0002\\7&978AA77&0&2852E0A1B2C3_C00000000"), Some(0x2852E0A1B2C3));
        assert_eq!(mac_trong_id("USB\\VID_1234"), None);
    }

    #[test]
    fn guid_spp() {
        let g = guid_tu_u128(hang::UUID_SPP);
        assert_eq!((g.data1, g.data2, g.data3), (0x1101, 0, 0x1000));
        assert_eq!(g.data4, [0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB]);
    }

    #[test]
    fn am_thanh_la_lop_04() {
        assert!(la_am_thanh(0x0020_0404));
        assert!(!la_am_thanh(0x0000_0104));
    }

    /// Cần Bluetooth bật. Chỉ liệt kê, không kết nối, không gửi gì.
    #[test]
    #[ignore]
    fn that_liet_ke_thiet_bi() {
        let ds = liet_ke();
        for t in &ds {
            println!("{} nối={} loa={} pin Windows={:?} dùng={:?}", t.ten, t.dang_noi, t.la_loa, t.pin_windows, t.lan_dung);
        }
        assert!(!ds.is_empty(), "không thấy thiết bị âm thanh nào đã ghép");
    }

    /// NGẮT THẬT thiết bị có địa chỉ trong biến AIO_NGAT (12 chữ số hex), rồi theo dõi trạng thái nối 8 giây:
    /// `$env:AIO_NGAT="0A1B2C3D4E5F"; cargo test thu_ngat_lien_ket -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn thu_ngat_lien_ket() {
        let a = u64::from_str_radix(&std::env::var("AIO_NGAT").expect("thiếu AIO_NGAT"), 16).unwrap();
        println!("trước: nối={:?}", dang_noi(a));
        let t0 = Instant::now();
        println!("ngắt: {:?}", ngat_lien_ket(a));
        while t0.elapsed() < Duration::from_secs(8) {
            println!("{:>5} ms: nối={:?}", t0.elapsed().as_millis(), dang_noi(a));
            std::thread::sleep(Duration::from_millis(500));
        }
    }

    /// Cần tai nghe SoundPEATS thật đang nối. Chỉ gửi GET, không gửi SET.
    #[test]
    #[ignore]
    fn that_chi_gui_get() {
        let tb = liet_ke().into_iter().find(|t| t.ten.to_uppercase().starts_with("SOUNDPEATS")).expect("không thấy tai nghe SoundPEATS đã ghép");
        println!("thiết bị: {} {} đang nối={}", tb.ten, tb.dia_chi_chu(), tb.dang_noi);
        assert!(tb.dang_noi, "tai nghe chưa nối với máy");
        let mut bo = hang::nhan_dien(&tb.ten, tb.dia_chi).expect("bộ điều khiển");
        let kenh = Kenh::mo(tb.dia_chi, bo.uuid()).expect("mở kênh");
        for k in bo.get_ban_dau().iter().take(4) {
            kenh.ghi(k).unwrap();
            std::thread::sleep(Duration::from_millis(60));
        }
        let mut buf = [0u8; 256];
        let het = Instant::now() + Duration::from_secs(3);
        let mut gap = Vec::new();
        while Instant::now() < het {
            match kenh.doc(&mut buf) {
                KetQuaDoc::DuLieu(n) => {
                    let ks = bo.tach(&buf[..n]);
                    println!("{ks:?}");
                    gap.extend(ks);
                }
                KetQuaDoc::HetGio => {}
                KetQuaDoc::Dong => panic!("kênh bị đóng"),
            }
        }
        assert!(gap.len() >= 3, "nhận được {} trả lời", gap.len());
    }
}
