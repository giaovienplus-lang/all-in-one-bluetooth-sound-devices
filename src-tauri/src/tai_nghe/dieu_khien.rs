//! Luồng nền: liệt kê tai nghe, chọn thiết bị và bộ điều khiển, đọc/gửi lệnh, tự kết nối lại.
//! Không biết byte của hãng nào: mọi khung do `hang::BoDieuKhien` dựng và giải mã.

use super::eq_luu::EqLuu;
use super::hang::{self, BenPin, BoDieuKhien, KieuEq, SuKien};
use super::{EqDaLuu, KetNoi, Lenh, ThongTinThietBi, TrangThai};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(windows)]
use super::ket_noi::{Kenh, KetQuaDoc, ThietBi, liet_ke};
#[cfg(windows)]
use std::sync::mpsc::RecvTimeoutError;
#[cfg(windows)]
use std::time::{Duration, Instant};

#[cfg(windows)]
const CHO_TAI_NGHE_CU: Duration = Duration::from_secs(15);
const CHO_TIM_LAI: Duration = Duration::from_secs(3);
#[cfg(windows)]
const CHU_KY_PIN: Duration = Duration::from_secs(60);
#[cfg(windows)]
const CHU_KY_DANH_SACH: Duration = Duration::from_secs(3);
#[cfg(windows)]
const CHO_DOC_LAI: Duration = Duration::from_millis(500);
#[cfg(windows)]
const CHO_IM: Duration = Duration::from_secs(2);
/// Tai nghe vừa nối hoặc vừa rớt kênh: âm thanh đã bật ổn định chừng này thì mới mở kênh điều khiển.
/// Mở sớm hơn thì kênh điều khiển và phần âm thanh tranh nhau, đo trên Buds Pro: âm thanh chậm đúng 20 giây.
#[cfg(windows)]
const AM_ON_DINH: Duration = Duration::from_millis(1500);
/// Âm thanh đứng yên không lên chừng này (vd tai nghe đang phát cho điện thoại) thì vẫn mở kênh để điều khiển được.
#[cfg(windows)]
const CHO_AM_DUNG_YEN: Duration = Duration::from_secs(15);
/// Dù trạng thái âm thanh còn nhảy, quá chừng này cũng mở kênh.
#[cfg(windows)]
const CHO_AM_TOI_DA: Duration = Duration::from_secs(40);
#[cfg(windows)]
const NHIP_CHO_AM: Duration = Duration::from_secs(1);
/// Trạng thái đầu ra đã có âm thanh (DEVICE_STATE_ACTIVE).
#[cfg(windows)]
const AM_BAT: u32 = 1;

/// Theo dõi đầu ra âm thanh của một thiết bị vừa nối để biết lúc nào mở kênh điều khiển.
#[cfg(windows)]
struct ChoAm {
    tu: Instant,
    /// Trạng thái lần xem trước (None: chưa xem) và lúc nó đổi sang trạng thái đó.
    trang_thai: Option<Option<u32>>,
    doi_luc: Instant,
}

#[cfg(windows)]
impl ChoAm {
    fn new(bay_gio: Instant) -> Self {
        ChoAm { tu: bay_gio, trang_thai: None, doi_luc: bay_gio }
    }

    /// Còn phải chờ không, với trạng thái đầu ra vừa đọc.
    fn con_cho(&mut self, s: Option<u32>, bay_gio: Instant) -> bool {
        if self.trang_thai != Some(s) {
            self.trang_thai = Some(s);
            self.doi_luc = bay_gio;
        }
        let yen = bay_gio.duration_since(self.doi_luc);
        let du = if s == Some(AM_BAT) { yen >= AM_ON_DINH } else { yen >= CHO_AM_DUNG_YEN };
        !du && bay_gio.duration_since(self.tu) < CHO_AM_TOI_DA
    }
}

#[derive(Clone)]
pub struct TaiNghe {
    pub trang_thai: Arc<Mutex<TrangThai>>,
    pub tx: Sender<Lenh>,
}

impl TaiNghe {
    pub fn gui(&self, l: Lenh) -> Result<(), String> {
        if l.la_lenh_tai_nghe() {
            let (ten, dia_chi) = {
                let tt = self.trang_thai.lock().unwrap();
                if tt.ket_noi != KetNoi::DaKetNoi || tt.kha_nang.is_none() {
                    return Err("Tai nghe chưa kết nối. Bấm Kết nối lại rồi thử lần nữa.".into());
                }
                if tt.kha_nang.as_ref().is_some_and(|k| k.chi_doc) {
                    return Err(hang::CHUA_THU.into());
                }
                let dia_chi = tt.dia_chi.as_deref().and_then(|a| u64::from_str_radix(&a.replace(':', ""), 16).ok()).unwrap_or(0);
                (tt.ten.clone().unwrap_or_default(), dia_chi)
            };
            // dựng thử bằng bộ điều khiển mới để từ chối lệnh sai ngay tại cửa
            let bo = hang::nhan_dien(&ten, dia_chi).ok_or("Chưa hỗ trợ tai nghe này.")?;
            bo.kiem_tra(&l)?;
        }
        self.tx.send(l).map_err(|_| "Luồng điều khiển đã dừng.".to_string())
    }
}

pub fn khoi_dong(app: AppHandle) -> TaiNghe {
    let (tx, rx) = channel();
    let tt = Arc::new(Mutex::new(TrangThai::default()));
    let tn = TaiNghe { trang_thai: tt.clone(), tx };
    #[cfg(windows)]
    {
        let tep_eq = app.path().app_data_dir().ok().map(|d| d.join("eq.json"));
        std::thread::spawn(move || chay(app, tt, rx, EqLuu::new(tep_eq)));
    }
    #[cfg(not(windows))]
    {
        let _ = (app, rx);
    }
    tn
}

fn bao(app: &AppHandle, tt: &Arc<Mutex<TrangThai>>) {
    let b = tt.lock().unwrap().clone();
    let _ = app.emit("trang-thai", &b);
    crate::khay::cap_nhat(app, &b);
    crate::thong_bao::xet(app, &b);
}

/// Sửa trạng thái; chỉ báo ra giao diện và khay khi có thay đổi thật.
fn sua(app: &AppHandle, tt: &Arc<Mutex<TrangThai>>, f: impl FnOnce(&mut TrangThai)) {
    let doi = {
        let mut t = tt.lock().unwrap();
        let cu = t.clone();
        f(&mut t);
        *t != cu
    };
    if doi {
        bao(app, tt);
    }
}

/// Xóa dữ liệu của phiên cũ nhưng giữ danh sách thiết bị.
fn lam_moi(app: &AppHandle, tt: &Arc<Mutex<TrangThai>>) {
    sua(app, tt, |t| {
        let ds = std::mem::take(&mut t.thiet_bi);
        *t = TrangThai { ket_noi: KetNoi::DangTim, thiet_bi: ds, ..Default::default() };
    });
}

#[cfg(windows)]
fn thong_tin(ds: &[ThietBi]) -> Vec<ThongTinThietBi> {
    ds.iter()
        .map(|t| ThongTinThietBi {
            ten: t.ten.clone(),
            dia_chi: t.dia_chi_chu(),
            dang_noi: t.dang_noi,
            pin_windows: t.pin_windows,
            co_bo_dieu_khien: hang::nhan_dien(&t.ten, t.dia_chi).is_some(),
            la_loa: t.la_loa,
            lan_dung: t.lan_dung,
        })
        .collect()
}

/// Người dùng đã chọn và đang nối thì theo lựa chọn; không thì cái đang nối có bộ điều khiển, rồi cái đang nối đầu tiên.
#[cfg(windows)]
fn chon<'a>(ds: &'a [ThietBi], uu_tien: &Option<String>) -> Option<&'a ThietBi> {
    if let Some(a) = uu_tien {
        if let Some(t) = ds.iter().find(|t| t.dang_noi && t.dia_chi_chu() == *a) {
            return Some(t);
        }
    }
    ds.iter().filter(|t| t.dang_noi).find(|t| hang::nhan_dien(&t.ten, t.dia_chi).is_some()).or_else(|| ds.iter().find(|t| t.dang_noi))
}

#[cfg(windows)]
enum KetThuc {
    /// Kênh đóng hoặc luồng gửi lệnh đã ngắt.
    Dong,
    /// Người dùng bấm Kết nối lại.
    Lai,
    /// Người dùng chọn tai nghe khác.
    Chon(String),
    /// Người dùng ngắt tai nghe đang dùng.
    Ngat,
}

#[cfg(windows)]
fn chay(app: AppHandle, tt: Arc<Mutex<TrangThai>>, rx: Receiver<Lenh>, kho: EqLuu) {
    let mut xoa_cu = true;
    let mut uu_tien: Option<String> = None;
    // lúc mở app: ưu tiên tai nghe đang là loa mặc định, để phần điều khiển khớp với tai nghe đang phát tiếng
    let loa_luc_mo = crate::am_thanh::ten_loa_mac_dinh();
    // tai nghe đang dùng vừa rớt kênh (vd đổi LDAC, nối 2 máy): chờ nó nối lại trước khi chuyển sang tai nghe khác
    let mut rot_luc: Option<Instant> = None;
    // thiết bị người dùng vừa ngắt: coi như chưa nối cho tới khi Windows báo đã ngắt hẳn (sau đó nối lại cách nào cũng được)
    let mut ngat_tay: HashSet<String> = HashSet::new();
    // thiết bị vừa nối / vừa rớt kênh đang chờ âm thanh ổn định; danh sách đang nối lần trước (None lúc mở app)
    let mut cho_am: HashMap<String, ChoAm> = HashMap::new();
    let mut noi_truoc: Option<HashSet<String>> = None;
    loop {
        let mut nhip = CHO_TIM_LAI;
        // chỉ xóa dữ liệu cũ lúc mở app và sau mỗi phiên kết nối, để màn chờ không nháy mỗi lần tìm lại
        if xoa_cu {
            lam_moi(&app, &tt);
            xoa_cu = false;
        }
        let mut ds = liet_ke();
        ngat_tay.retain(|a| ds.iter().any(|t| t.dang_noi && t.dia_chi_chu() == *a));
        for t in ds.iter_mut().filter(|t| ngat_tay.contains(&t.dia_chi_chu())) {
            t.dang_noi = false;
        }
        let noi_nay: HashSet<String> = ds.iter().filter(|t| t.dang_noi).map(|t| t.dia_chi_chu()).collect();
        if let Some(cu) = &noi_truoc {
            for a in noi_nay.difference(cu) {
                cho_am.insert(a.clone(), ChoAm::new(Instant::now()));
            }
        }
        cho_am.retain(|a, _| noi_nay.contains(a));
        noi_truoc = Some(noi_nay);
        if uu_tien.is_none() {
            uu_tien = loa_luc_mo.as_ref().and_then(|n| ds.iter().find(|t| t.dang_noi && t.ten == *n)).map(|t| t.dia_chi_chu());
        }
        let tt_ds = thong_tin(&ds);
        let dang_cho = rot_luc.is_some_and(|m| m.elapsed() < CHO_TAI_NGHE_CU);
        match chon(&ds, &uu_tien).filter(|t| !dang_cho || uu_tien.as_deref() == Some(t.dia_chi_chu().as_str())) {
            None => sua(&app, &tt, |t| {
                t.thiet_bi = tt_ds;
                t.ket_noi = KetNoi::KhongThay;
                t.kha_nang = None;
                t.hang = None;
                t.pin_windows = None;
                t.dia_chi = None;
                t.ten = ds.iter().find(|d| hang::nhan_dien(&d.ten, d.dia_chi).is_some()).map(|d| d.ten.clone());
                t.loi = Some(if ds.is_empty() {
                    "Chưa có tai nghe Bluetooth nào được ghép với máy này. Ghép tai nghe trong Cài đặt Bluetooth của Windows.".into()
                } else {
                    "Tai nghe đã ghép nhưng chưa kết nối với máy này. Mở hộp tai nghe hoặc bấm kết nối trong Cài đặt Bluetooth của Windows.".into()
                });
            }),
            Some(tb) => match hang::nhan_dien(&tb.ten, tb.dia_chi) {
                None => sua(&app, &tt, |t| {
                    t.thiet_bi = tt_ds;
                    t.ket_noi = KetNoi::ChungChung;
                    t.ten = Some(tb.ten.clone());
                    t.dia_chi = Some(tb.dia_chi_chu());
                    t.hang = None;
                    t.kha_nang = None;
                    t.pin_windows = tb.pin_windows;
                    t.loi = None;
                }),
                Some(mut bo) => {
                    sua(&app, &tt, |t| {
                        t.thiet_bi = tt_ds;
                        if t.ket_noi != KetNoi::Loi {
                            t.ket_noi = KetNoi::DangKetNoi;
                        }
                        t.ten = Some(tb.ten.clone());
                        t.dia_chi = Some(tb.dia_chi_chu());
                    });
                    let ma = tb.dia_chi_chu();
                    let cho = cho_am.get_mut(&ma).is_some_and(|c| c.con_cho(crate::am_thanh::trang_thai_am(&tb.ten), Instant::now()));
                    if cho {
                        nhip = NHIP_CHO_AM;
                    } else {
                    cho_am.remove(&ma);
                    let uuid = bo.chon_uuid(&crate::bao_cao::uuid_dich_vu(tb.dia_chi));
                    match Kenh::mo(tb.dia_chi, uuid) {
                        Ok(kenh) => {
                            // nhớ tai nghe đang dùng để lần nối lại không nhảy sang tai nghe khác
                            uu_tien = Some(tb.dia_chi_chu());
                            sua(&app, &tt, |t| {
                                t.ket_noi = KetNoi::DaKetNoi;
                                t.hang = Some(bo.ten_hang().to_string());
                                t.kha_nang = Some(bo.kha_nang());
                                t.pin_windows = tb.pin_windows;
                                t.loi = None;
                            });
                            xoa_cu = true;
                            match phien(&app, &tt, &kenh, &rx, bo.as_mut(), tb, &kho, &mut ngat_tay) {
                                KetThuc::Lai => continue,
                                KetThuc::Ngat => {
                                    ngat_tay.insert(tb.dia_chi_chu());
                                    continue;
                                }
                                KetThuc::Chon(a) => {
                                    uu_tien = Some(a);
                                    continue;
                                }
                                KetThuc::Dong => {
                                    rot_luc = Some(Instant::now());
                                    // kênh rớt (vào hộp, đổi LDAC...): lần nối lại cũng chờ âm thanh lên trước
                                    cho_am.insert(ma.clone(), ChoAm::new(Instant::now()));
                                }
                            }
                        }
                        Err(e) => sua(&app, &tt, |t| {
                            t.ket_noi = KetNoi::Loi;
                            t.loi = Some(format!("{e} Nếu đang mở app của hãng tai nghe thì đóng lại, rồi bấm Kết nối lại."));
                        }),
                    }
                    }
                }
            },
        }
        // chờ rồi tìm lại; bấm Kết nối lại hoặc chọn tai nghe thì làm ngay
        match rx.recv_timeout(nhip) {
            Ok(Lenh::ChonThietBi(a)) => {
                uu_tien = Some(a);
                xoa_cu = true;
            }
            Ok(Lenh::Ngat(a)) => {
                // thiết bị đang dùng bị ngắt hẳn trước khi kênh kịp đóng gọn: không chờ nó nối lại
                if uu_tien.as_deref() == Some(a.as_str()) {
                    rot_luc = None;
                }
                ngat_tay.insert(a);
            }
            Ok(Lenh::BoChan(a)) => {
                ngat_tay.remove(&a);
            }
            Ok(Lenh::Noi(a)) => {
                ngat_tay.remove(&a);
                uu_tien = Some(a);
                xoa_cu = true;
            }
            Ok(_) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Phiên làm việc với một tai nghe đã mở kênh.
#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
fn phien(
    app: &AppHandle,
    tt: &Arc<Mutex<TrangThai>>,
    kenh: &Kenh,
    rx: &Receiver<Lenh>,
    bo: &mut dyn BoDieuKhien,
    tb: &ThietBi,
    kho: &EqLuu,
    ngat_tay: &mut HashSet<String>,
) -> KetThuc {
    let dia_chi = tb.dia_chi_chu();
    let mut buf = [0u8; 512];
    let cach = bo.cach_ghi();
    let mut lan_ghi = Instant::now() - cach;
    let mut cho: Vec<(Instant, Vec<u8>)> = Vec::new();

    let ghi = |b: &[u8], lan_ghi: &mut Instant| -> bool {
        let doi = (*lan_ghi + cach).saturating_duration_since(Instant::now());
        std::thread::sleep(doi);
        *lan_ghi = Instant::now();
        nhat_ky("=>", b);
        kenh.ghi(b).is_ok()
    };

    for f in bo.get_ban_dau() {
        if !ghi(&f, &mut lan_ghi) {
            return KetThuc::Dong;
        }
    }

    // tai nghe không cho đọc EQ: gửi lại đường cong đã áp dụng qua app, khi đã biết mẫu (SoundPEATS biết sau khi đọc firmware)
    let mut cho_gui_eq = true;

    let mut ky_pin = Instant::now() + CHU_KY_PIN;
    let mut ky_ds = Instant::now() + CHU_KY_DANH_SACH;
    let mut han_im = Some(Instant::now() + CHO_IM);

    loop {
        match kenh.doc(&mut buf) {
            KetQuaDoc::DuLieu(n) => {
                han_im = None;
                nhat_ky("<=", &buf[..n]);
                let ks = bo.tach(&buf[..n]);
                if !ks.is_empty() {
                    // khả năng có thể đổi theo điều tai nghe báo (mẫu, tính năng có trả lời)
                    let kn = bo.kha_nang();
                    sua(app, tt, |t| {
                        ks.iter().for_each(|k| ap_dung(t, k));
                        t.kha_nang = Some(kn);
                    });
                }
            }
            KetQuaDoc::HetGio => {}
            KetQuaDoc::Dong => {
                nhat_ky("kênh đóng", &[]);
                return KetThuc::Dong;
            }
        }

        if cho_gui_eq && bo.cho_ghi() && matches!(bo.kha_nang().eq, KieuEq::TuyChinh { .. }) {
            cho_gui_eq = false;
            if let Some(luu) = kho.doc(&dia_chi) {
                let l = Lenh::EqTuyChinh { preset: luu.preset.clone(), gains: luu.gains.clone() };
                if !gui_eq(app, tt, &*bo, &l, &luu, &ghi, &mut lan_ghi, None) {
                    return KetThuc::Dong;
                }
            }
        }

        if han_im.is_some_and(|h| Instant::now() >= h) {
            han_im = None;
            for f in bo.goi_khi_im() {
                if !ghi(&f, &mut lan_ghi) {
                    return KetThuc::Dong;
                }
            }
        }

        while let Ok(l) = rx.try_recv() {
            match &l {
                Lenh::KetNoiLai => return KetThuc::Lai,
                Lenh::Ngat(a) => {
                    if *a == dia_chi {
                        return KetThuc::Ngat;
                    }
                    ngat_tay.insert(a.clone());
                    continue;
                }
                Lenh::BoChan(a) => {
                    ngat_tay.remove(a);
                    continue;
                }
                Lenh::Noi(a) => {
                    if *a == dia_chi {
                        continue;
                    }
                    ngat_tay.remove(a);
                    return KetThuc::Chon(a.clone());
                }
                Lenh::ChonThietBi(a) => {
                    if *a != dia_chi {
                        return KetThuc::Chon(a.clone());
                    }
                    continue;
                }
                _ if l.la_lenh_tai_nghe() && !bo.cho_ghi() => {
                    sua(app, tt, |t| t.loi = Some(hang::CHUA_THU.into()));
                    continue;
                }
                Lenh::EqTuyChinh { preset, gains } => {
                    let luu = EqDaLuu { preset: preset.clone(), gains: gains.clone() };
                    if !gui_eq(app, tt, &*bo, &l, &luu, &ghi, &mut lan_ghi, Some((kho, &dia_chi))) {
                        return KetThuc::Dong;
                    }
                    continue;
                }
                _ => {}
            }
            match bo.dung_lenh(&l) {
                Ok(khung) => {
                    for f in khung {
                        if !ghi(&f, &mut lan_ghi) {
                            return KetThuc::Dong;
                        }
                    }
                    for f in bo.doc_lai(&l) {
                        cho.push((Instant::now() + CHO_DOC_LAI, f));
                    }
                }
                Err(e) => sua(app, tt, |t| t.loi = Some(e)),
            }
        }

        let bay_gio = Instant::now();
        let den_han: Vec<Vec<u8>> = cho.iter().filter(|c| c.0 <= bay_gio).map(|c| c.1.clone()).collect();
        cho.retain(|c| c.0 > bay_gio);
        for f in den_han {
            if !ghi(&f, &mut lan_ghi) {
                return KetThuc::Dong;
            }
        }

        if bay_gio >= ky_pin {
            ky_pin = bay_gio + CHU_KY_PIN;
            for f in bo.get_pin() {
                if !ghi(&f, &mut lan_ghi) {
                    return KetThuc::Dong;
                }
            }
        }

        // cập nhật danh sách để ô chọn tai nghe thấy thiết bị mới nối
        if bay_gio >= ky_ds {
            ky_ds = bay_gio + CHU_KY_DANH_SACH;
            let ds = liet_ke();
            let tt_ds = thong_tin(&ds);
            sua(app, tt, |t| t.thiet_bi = tt_ds);
        }
    }
}

/// Gửi 16 khung EQ, báo "đang gửi", rồi lưu và cập nhật đường cong đã áp dụng. Trả về false nếu mất kênh.
#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
fn gui_eq(
    app: &AppHandle,
    tt: &Arc<Mutex<TrangThai>>,
    bo: &dyn BoDieuKhien,
    l: &Lenh,
    luu: &EqDaLuu,
    ghi: &dyn Fn(&[u8], &mut Instant) -> bool,
    lan_ghi: &mut Instant,
    luu_vao: Option<(&EqLuu, &str)>,
) -> bool {
    let khung = match bo.dung_lenh(l) {
        Ok(k) => k,
        Err(e) => {
            sua(app, tt, |t| t.loi = Some(e));
            return true;
        }
    };
    sua(app, tt, |t| t.eq_dang_gui = true);
    for f in &khung {
        if !ghi(f, lan_ghi) {
            sua(app, tt, |t| t.eq_dang_gui = false);
            return false;
        }
    }
    // Âm gốc không cần nhớ: xóa mục đã lưu
    let la_goc = luu.preset.as_deref() == Some("Classic");
    if let Some((kho, dia_chi)) = luu_vao {
        if let Err(e) = kho.ghi(dia_chi, if la_goc { None } else { Some(luu) }) {
            sua(app, tt, |t| t.loi = Some(e));
        }
    }
    let da_luu = luu.clone();
    sua(app, tt, |t| {
        t.eq_dang_gui = false;
        t.eq_da_luu = Some(da_luu);
    });
    true
}

/// In khung gửi/nhận ra cửa sổ lệnh, chỉ ở bản dev.
#[cfg(windows)]
/// 40 khung gửi/nhận gần nhất của tai nghe đang điều khiển, cho báo cáo thiết bị.
static KHUNG_GAN_DAY: Mutex<std::collections::VecDeque<String>> = Mutex::new(std::collections::VecDeque::new());

fn nhat_ky(huong: &str, b: &[u8]) {
    let dong = format!("{huong} {}", b.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" "));
    if cfg!(debug_assertions) {
        eprintln!("[tai-nghe] {dong}");
    }
    let mut ds = KHUNG_GAN_DAY.lock().unwrap();
    if ds.len() >= 40 {
        ds.pop_front();
    }
    ds.push_back(dong);
}

pub(crate) fn khung_gan_day() -> Vec<String> {
    KHUNG_GAN_DAY.lock().unwrap().iter().cloned().collect()
}

fn ap_dung(t: &mut TrangThai, k: &SuKien) {
    match k {
        SuKien::Firmware(s) => t.firmware = Some(s.clone()),
        SuKien::Pin { ben, phan_tram } => match ben {
            BenPin::Trai => t.pin_trai = *phan_tram,
            BenPin::Phai => t.pin_phai = *phan_tram,
            BenPin::Hop => t.pin_hop = *phan_tram,
        },
        SuKien::CheDo { khoa, bat } => t.che_do.dat(khoa, *bat),
        SuKien::Phim(v) => t.phim = v.clone(),
        SuKien::ChongOn(m) => t.chong_on = Some(*m),
        SuKien::MucChongOn { che_do, muc } => {
            t.muc_chong_on.retain(|(c, _)| c != che_do);
            t.muc_chong_on.push((*che_do, *muc));
            t.muc_chong_on.sort();
        }
        SuKien::EqPreset(p) => t.eq_preset = Some(*p),
        SuKien::Den { bat, do_sang, hieu_ung } => t.den = Some(super::TrangThaiDen { bat: *bat, do_sang: *do_sang, hieu_ung: *hieu_ung }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ap_dung_su_kien() {
        let mut t = TrangThai::default();
        ap_dung(&mut t, &SuKien::Pin { ben: BenPin::Hop, phan_tram: Some(40) });
        ap_dung(&mut t, &SuKien::ChongOn(2));
        ap_dung(&mut t, &SuKien::CheDo { khoa: "khoa_cam_ung", bat: true });
        assert_eq!((t.pin_hop, t.chong_on, t.che_do.khoa_cam_ung), (Some(40), Some(2), Some(true)));
    }

    #[test]
    fn lenh_ngoai_danh_sach_bi_tu_choi_o_cua() {
        let (tx, _rx) = channel();
        let tt = Arc::new(Mutex::new(TrangThai {
            ket_noi: KetNoi::DaKetNoi,
            ten: Some("SOUNDPEATS Air6 HS".into()),
            kha_nang: hang::nhan_dien("SOUNDPEATS Air6 HS", 0).map(|b| b.kha_nang()),
            ..Default::default()
        }));
        let tn = TaiNghe { trang_thai: tt, tx };
        assert!(tn.gui(Lenh::CheDo("khoi_phuc_goc".into(), true)).is_err());
        assert!(tn.gui(Lenh::ChongOn(3)).is_err());
        assert!(tn.gui(Lenh::EqTuyChinh { preset: None, gains: Some(vec![9, 0, 0, 0, 0, 0, 0, 0]) }).is_err());
        assert!(tn.gui(Lenh::EqTuyChinh { preset: Some("Classic".into()), gains: None }).is_ok());
        assert!(tn.gui(Lenh::KetNoiLai).is_ok());
    }

    #[test]
    #[cfg(windows)]
    fn cho_am_on_dinh_roi_moi_mo_kenh() {
        let t0 = Instant::now();
        let s = Duration::from_millis;
        let mut c = ChoAm::new(t0);
        // vừa nối: đầu ra còn "chưa nối âm thanh"
        assert!(c.con_cho(Some(8), t0));
        assert!(c.con_cho(Some(8), t0 + s(5000)));
        // âm thanh lên: chờ thêm 1,5 s cho ổn định
        assert!(c.con_cho(Some(AM_BAT), t0 + s(6000)));
        assert!(c.con_cho(Some(AM_BAT), t0 + s(7000)));
        assert!(!c.con_cho(Some(AM_BAT), t0 + s(7600)));
        // âm thanh không lên (đang phát cho điện thoại): đứng yên 15 s thì mở kênh
        let mut c = ChoAm::new(t0);
        assert!(c.con_cho(Some(8), t0));
        assert!(!c.con_cho(Some(8), t0 + s(15_000)));
        // trạng thái nhảy liên tục: quá 40 s vẫn mở
        let mut c = ChoAm::new(t0);
        for i in 0..39 {
            assert!(c.con_cho(Some(if i % 2 == 0 { 8 } else { 4 }), t0 + s(i * 1000)));
        }
        assert!(!c.con_cho(Some(8), t0 + s(40_000)));
    }

    #[test]
    fn mau_chua_thu_khong_cho_doi_cai_dat() {
        let (tx, _rx) = channel();
        let ten = "Galaxy Buds2 Pro (1A2B)";
        let tt = Arc::new(Mutex::new(TrangThai {
            ket_noi: KetNoi::DaKetNoi,
            ten: Some(ten.into()),
            kha_nang: hang::nhan_dien(ten, 0).map(|b| b.kha_nang()),
            ..Default::default()
        }));
        let tn = TaiNghe { trang_thai: tt, tx };
        assert_eq!(tn.gui(Lenh::ChongOn(1)).unwrap_err(), hang::CHUA_THU);
        assert!(tn.gui(Lenh::EqPreset(1)).is_err());
        assert!(tn.gui(Lenh::KetNoiLai).is_ok());
    }
}
