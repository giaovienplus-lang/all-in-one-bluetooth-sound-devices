//! Chuyển thiết bị phát an toàn. Máy dùng chip Intel Smart Sound chỉ phát Bluetooth ra một thiết bị mỗi lúc,
//! và chip có thể treo (mất mọi đầu ra tới khi khởi động lại) khi thiết bị Bluetooth thứ hai nối vào lúc đang phát.
//! Nên mỗi lúc chỉ để một thiết bị Bluetooth có luồng phát. Mọi lần đổi, nối, ngắt đi theo thứ tự:
//! dừng nhạc → ngắt thiết bị Bluetooth cũ (kiểm đã mất thật) → đặt loa mặc định mới → chờ mở được luồng → phát tiếp theo tùy chọn.
//!
//! "Ngắt" là ngắt hẳn liên kết Bluetooth (như Cài đặt Windows): lệnh ngắt riêng phần âm thanh (KS ONESHOT_DISCONNECT)
//! bị bộ lọc Bluetooth của Intel SST nhận rồi bỏ qua (đo 18/12/2026 trên Buds Pro).

use crate::am_thanh::{self, DauRaBt};
use crate::nhac;
use crate::tai_nghe::{Lenh, TaiNghe};
use std::collections::HashSet;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Mỗi lúc một lần chuyển (người dùng bấm liên tiếp, vòng theo dõi tự chuyển).
static KHOA: Mutex<()> = Mutex::new(());
/// Thiết bị app vừa ngắt và lúc ngắt: tự nối lại trong lúc thiết bị khác đang phát thì ngắt lại (`ngat_lai`).
static VUA_NGAT: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());
/// Đo 18/12/2026: Buds Pro bị ngắt khi đang đeo có lúc tự nối lại sau ~3 s.
const GIU_NGAT: Duration = Duration::from_secs(60);

const CHO_NGAT: Duration = Duration::from_secs(6);
const CHO_NGAT_DU_PHONG: Duration = Duration::from_secs(4);
/// Sau khi dừng nhạc, chờ trình phát đóng luồng.
const CHO_DUNG: Duration = Duration::from_millis(400);
/// Loa mới đã mở được luồng: chờ chút rồi mới bảo trình phát phát tiếp.
const CHO_PHAT: Duration = Duration::from_millis(300);
/// Thiết bị mới nối trong lúc đang phát: chờ nó có âm thanh tới chừng này rồi mới ngắt thiết bị cũ.
const CHO_THIET_BI_MOI: Duration = Duration::from_secs(10);
const NHIP: Duration = Duration::from_millis(300);
const SU_KIEN_CANH_BAO: &str = "canh-bao-am-thanh";

/// Thiết bị Bluetooth ở một lần xem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bt {
    pub dia_chi: String,
    pub ten: String,
    /// Windows báo đang nối Bluetooth.
    pub noi: bool,
    pub dau_ra: DauRaBt,
}

impl Bt {
    fn dang_phat(&self) -> bool {
        self.noi && !self.dau_ra.app.is_empty()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Viec {
    /// `den` vừa nối (hoặc vừa có âm thanh) trong lúc thiết bị Bluetooth khác đang phát: chuyển hẳn sang `den`.
    SangMoi { den: String },
    /// Có app phát vào thiết bị Bluetooth `ngat` trong lúc loa mặc định là thiết bị Bluetooth khác.
    BoGiu { ngat: String },
}

/// Quyết định ở mỗi nhịp theo dõi. `truoc` None (lần đầu, hoặc app đang tự chuyển): chỉ ghi nhớ.
/// `da_xu_ly`: thiết bị đã xử lý vụ bị app giữ, để mỗi lần xuất hiện chỉ xử lý một lần.
pub fn xet(truoc: Option<&[Bt]>, nay: &[Bt], da_xu_ly: &mut HashSet<String>) -> Option<Viec> {
    let md = nay.iter().find(|b| b.noi && b.dau_ra.mac_dinh && b.dau_ra.co_am).map(|b| b.dia_chi.clone());
    let bi_giu = |b: &Bt| md.as_ref().is_some_and(|m| *m != b.dia_chi) && b.dang_phat();
    da_xu_ly.retain(|a| nay.iter().any(|b| b.dia_chi == *a && bi_giu(b)));
    let Some(truoc) = truoc else {
        // vụ bị giữ có sẵn lúc mở app hoặc lúc app đang tự chuyển: không tự ngắt
        da_xu_ly.extend(nay.iter().filter(|b| bi_giu(b)).map(|b| b.dia_chi.clone()));
        return None;
    };
    for n in nay {
        let t = truoc.iter().find(|b| b.dia_chi == n.dia_chi);
        let vua_vao = (n.noi && !t.is_some_and(|t| t.noi)) || (n.noi && n.dau_ra.co_am && !t.is_some_and(|t| t.dau_ra.co_am));
        if vua_vao && nay.iter().any(|b| b.dia_chi != n.dia_chi && b.dang_phat()) {
            return Some(Viec::SangMoi { den: n.dia_chi.clone() });
        }
    }
    let a = nay.iter().find(|b| bi_giu(b) && !da_xu_ly.contains(&b.dia_chi))?;
    da_xu_ly.insert(a.dia_chi.clone());
    Some(Viec::BoGiu { ngat: a.dia_chi.clone() })
}

/// Thiết bị trong `vua_ngat` (app vừa ngắt) đã tự nối lại trong lúc thiết bị Bluetooth khác đang là loa phát (loa mặc
/// định, hoặc đang có app phát vào): ngắt nó lại ngay, trước khi nó kịp có âm thanh (thiết bị thứ hai vào lúc đang phát
/// làm chip treo), và không chuyển qua lại giữa hai thiết bị. Người gọi bỏ dấu sau khi ngắt lại: mỗi thiết bị một lần.
/// Xét theo trạng thái (không theo lúc vừa nối) để không lỡ khi nó nối lại đúng lúc vòng theo dõi đang im sau một lần chuyển.
pub fn ngat_lai(nay: &[Bt], vua_ngat: &[String]) -> Option<String> {
    let n = nay.iter().find(|n| n.noi && vua_ngat.contains(&n.dia_chi))?;
    let loa_khac = |b: &Bt| b.dia_chi != n.dia_chi && b.noi && ((b.dau_ra.mac_dinh && b.dau_ra.co_am) || b.dang_phat());
    nay.iter().any(loa_khac).then(|| n.dia_chi.clone())
}

fn nho_vua_ngat(dia_chi: &str, them: bool) {
    let mut v = VUA_NGAT.lock().unwrap_or_else(|e| e.into_inner());
    v.retain(|(a, t)| a != dia_chi && t.elapsed() < GIU_NGAT);
    if them {
        v.push((dia_chi.to_string(), Instant::now()));
    }
}

fn ds_vua_ngat() -> Vec<String> {
    VUA_NGAT.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|(_, t)| t.elapsed() < GIU_NGAT).map(|(a, _)| a.clone()).collect()
}

/// Các thiết bị Bluetooth cũ phải ngắt trước khi đổi sang `den`: đang là loa mặc định, đang có app phát,
/// hoặc được chỉ định trong `them`. Chỉ ngắt (không đổi loa, `doi` = false) thì chỉ ngắt thiết bị trong `them`.
pub fn can_ngat<'a>(ds: &'a [Bt], den: Option<&str>, them: &[String], doi: bool) -> Vec<&'a Bt> {
    ds.iter()
        .filter(|b| b.noi && Some(b.dia_chi.as_str()) != den)
        .filter(|b| them.contains(&b.dia_chi) || (doi && (b.dau_ra.mac_dinh || b.dang_phat())))
        .collect()
}

/// Đích của một lần chuyển.
enum Dich {
    /// Tai nghe/loa Bluetooth; `noi`: người dùng bấm Kết nối (nối phần âm thanh nếu chưa có).
    Bt { dia_chi: String, noi: bool },
    /// Loa máy tính, jack, USB (id đầu ra Windows).
    Loa(String),
    /// Không đổi loa, chỉ ngắt.
    GiuNguyen,
}

/// Chụp các thiết bị Bluetooth đã ghép cùng đầu ra âm thanh của chúng.
fn chup() -> Vec<Bt> {
    let ds = crate::tai_nghe::ket_noi::liet_ke_nhanh();
    let ten: Vec<String> = ds.iter().map(|t| t.ten.clone()).collect();
    let dr = am_thanh::trong_com(move || am_thanh::dau_ra_bt(&ten)).unwrap_or_default();
    ds.iter()
        .zip(dr.into_iter().chain(std::iter::repeat(DauRaBt::default())))
        .map(|(t, d)| Bt { dia_chi: t.dia_chi_chu(), ten: t.ten.clone(), noi: t.dang_noi, dau_ra: d })
        .collect()
}

/// In từng bước ra cửa sổ `tauri dev`, chỉ ở bản dev.
fn ghi(s: &str) {
    if cfg!(debug_assertions) {
        eprintln!("[chuyen] {s}");
    }
}

fn cho(mut xong: impl FnMut() -> bool, han: Duration) -> bool {
    let het = Instant::now() + han;
    loop {
        if xong() {
            return true;
        }
        if Instant::now() >= het {
            return false;
        }
        std::thread::sleep(NHIP);
    }
}

fn so_dia_chi(dia_chi: &str) -> Result<u64, String> {
    u64::from_str_radix(&dia_chi.replace(':', ""), 16).map_err(|_| "Địa chỉ thiết bị không hợp lệ.".to_string())
}

/// Ngắt hẳn thiết bị rồi kiểm lại tới khi Windows báo đã ngắt thật.
fn ngat_that(dia_chi: &str, ten: &str) -> Result<(), String> {
    use crate::tai_nghe::ket_noi;
    let a = so_dia_chi(dia_chi)?;
    let het_lien_ket = || ket_noi::dang_noi(a) == Some(false);
    let het_am = || am_thanh::trang_thai_am(ten) != Some(1);
    if het_lien_ket() && het_am() {
        return Ok(());
    }
    let t0 = Instant::now();
    let loi = ket_noi::ngat_lien_ket(a).err();
    ghi(&format!("ngắt liên kết {ten}: {loi:?}"));
    if cho(het_lien_ket, CHO_NGAT) {
        ghi(&format!("{ten} đã ngắt sau {} ms", t0.elapsed().as_millis()));
        // đầu ra âm thanh thường tắt theo ngay; chờ thêm cho chắc để loa mặc định không còn trỏ vào nó
        cho(het_am, Duration::from_secs(3));
        return Ok(());
    }
    // dự phòng: lệnh ngắt phần âm thanh như trong Cài đặt âm thanh (máy không có bộ lọc Intel thì nhận lệnh này)
    ghi(&format!("{ten} vẫn nối, thử lệnh ngắt âm thanh"));
    let _ = crate::ket_noi_am::ngat(ten);
    if cho(|| het_lien_ket() || het_am(), CHO_NGAT_DU_PHONG) {
        return Ok(());
    }
    Err(format!(
        "Windows chưa ngắt được \"{ten}\"{}. Ngắt trong Cài đặt Bluetooth của Windows.",
        loi.map(|e| format!(" ({e})")).unwrap_or_default()
    ))
}

/// Làm một lần chuyển theo đúng thứ tự an toàn. `phat_tiep(đang phát trước)`: có cho nhạc phát tiếp không.
/// Trả về tên các app vẫn phát vào thiết bị cũ sau khi đã dừng nhạc (không dừng được, bị cắt khi ngắt thiết bị).
fn chuyen(tn: &TaiNghe, dich: Dich, them_ngat: &[String], dang_phat_truoc: Option<bool>, phat_tiep: impl FnOnce(bool) -> bool) -> Result<Vec<String>, String> {
    let _k = KHOA.lock().unwrap_or_else(|e| e.into_inner());
    let _g = nhac::bat_dau_chuyen();
    let ds = chup();
    let den = match &dich {
        Dich::Bt { dia_chi, .. } => Some(dia_chi.as_str()),
        _ => None,
    };
    // người dùng chọn lại thiết bị vừa ngắt: thôi chặn nó
    if let Some(d) = den {
        nho_vua_ngat(d, false);
    }
    let dich_bt = match den {
        Some(d) => Some(ds.iter().find(|b| b.dia_chi == d).ok_or("Không thấy thiết bị này nữa.")?),
        None => None,
    };
    let cu = can_ngat(&ds, den, them_ngat, !matches!(dich, Dich::GiuNguyen));
    // chỉ ngắt: dừng nhạc khi nhạc đang ra chính thiết bị đó; đổi loa: luôn dừng trước khi đổi
    let can_dung = !matches!(dich, Dich::GiuNguyen) || cu.iter().any(|b| b.dau_ra.mac_dinh || b.dang_phat());
    ghi(&format!("bắt đầu: đến {den:?}, ngắt {:?}", cu.iter().map(|b| b.ten.as_str()).collect::<Vec<_>>()));
    let dang_nay = can_dung && nhac::dang_phat();
    if dang_nay {
        nhac::tam_dung();
        std::thread::sleep(CHO_DUNG);
    }
    let dang_phat = dang_phat_truoc.unwrap_or(dang_nay);
    let mut con_phat: Vec<String> = Vec::new();
    if !cu.is_empty() {
        for a in chup().into_iter().filter(|b| cu.iter().any(|c| c.dia_chi == b.dia_chi)).flat_map(|b| b.dau_ra.app) {
            if !con_phat.contains(&a) {
                con_phat.push(a);
            }
        }
    }
    for b in &cu {
        // đóng kênh điều khiển trước, app không tự mở lại cho tới khi Windows báo đã ngắt
        let _ = tn.gui(Lenh::Ngat(b.dia_chi.clone()));
        if let Err(e) = ngat_that(&b.dia_chi, &b.ten).inspect(|_| nho_vua_ngat(&b.dia_chi, true)) {
            let _ = tn.gui(Lenh::BoChan(b.dia_chi.clone()));
            if dang_phat {
                nhac::phat_tiep();
            }
            return Err(e);
        }
    }
    let kq = match (&dich, dich_bt) {
        (Dich::Bt { dia_chi, noi }, Some(b)) => {
            let kq = (|| {
                if *noi {
                    tn.gui(Lenh::Noi(dia_chi.clone()))?;
                }
                // chưa có âm thanh (đã ngắt, vừa lấy khỏi hộp...): nối phần âm thanh một lần; gửi lại giữa chừng làm thiết bị nối lại từ đầu
                if !b.dau_ra.co_am {
                    let kq = crate::ket_noi_am::noi(&b.ten);
                    ghi(&format!("nối phần âm thanh {}: {kq:?}", b.ten));
                    if *noi {
                        kq?;
                    }
                }
                // chờ có đầu ra, đổi loa, chờ mở được luồng
                am_thanh::dat_mac_dinh(&b.ten, ds.iter().map(|x| x.ten.clone()).collect())
            })();
            if !*noi {
                // đổi loa xong mới chuyển kênh điều khiển, để hai việc không tranh sóng Bluetooth
                tn.gui(Lenh::ChonThietBi(dia_chi.clone()))?;
            }
            kq
        }
        (Dich::Loa(id), _) => am_thanh::dat_mac_dinh_id(id.clone()),
        _ => {
            am_thanh::cho_mac_dinh_phat_duoc();
            Ok(())
        }
    };
    ghi(&format!("đổi loa: {kq:?}, đang phát trước {dang_phat}, app không dừng {con_phat:?}"));
    match kq {
        Ok(()) => {
            if phat_tiep(dang_phat) {
                ghi("phát tiếp");
                std::thread::sleep(CHO_PHAT);
                nhac::phat_tiep();
            }
            Ok(con_phat)
        }
        Err(e) => {
            // chưa ngắt gì thì nhạc vẫn ra loa cũ: phát tiếp. Đã ngắt thiết bị cũ, hoặc người dùng bấm Kết nối (muốn nghe ở
            // thiết bị mới) thì để dừng: tránh phát ra loa máy tính, rồi Windows tự chuyển sang thiết bị mới giữa lúc đang phát
            if dang_phat && cu.is_empty() && !matches!(dich, Dich::Bt { noi: true, .. }) {
                nhac::phat_tiep();
            }
            Err(e)
        }
    }
}

/// Người dùng chọn tai nghe/loa Bluetooth (`noi` = false) hoặc bấm Kết nối (`noi` = true).
pub fn sang_bt(tn: &TaiNghe, dia_chi: String, noi: bool) -> Result<(), String> {
    chuyen(tn, Dich::Bt { dia_chi, noi }, &[], None, |p| {
        let t = nhac::tuy_chon();
        (p && t.giu_khi_chuyen) || (noi && t.phat_khi_noi)
    })
    .map(|_| ())
}

/// Người dùng chọn loa máy tính, jack, USB.
pub fn sang_loa(tn: &TaiNghe, id: String) -> Result<(), String> {
    chuyen(tn, Dich::Loa(id), &[], None, |p| p && nhac::tuy_chon().giu_khi_chuyen).map(|_| ())
}

/// Người dùng bấm Ngắt.
pub fn ngat(tn: &TaiNghe, dia_chi: String) -> Result<(), String> {
    chuyen(tn, Dich::GiuNguyen, &[dia_chi], None, |p| p && !nhac::tuy_chon().dung_khi_ngat).map(|_| ())
}

/// Làm việc vòng theo dõi đã quyết; trả về lời cảnh báo cần hiện (nếu có).
fn lam(tn: &TaiNghe, nay: &[Bt], viec: Viec) -> Option<String> {
    let ten = |a: &str| nay.iter().find(|b| b.dia_chi == a).map(|b| b.ten.clone()).unwrap_or_else(|| a.to_string());
    match viec {
        Viec::SangMoi { den } => {
            let ten_moi = ten(&den);
            let cu: Vec<String> = nay.iter().filter(|b| b.dia_chi != den && b.noi && (b.dang_phat() || b.dau_ra.mac_dinh)).map(|b| b.dia_chi.clone()).collect();
            let p = {
                let _g = nhac::bat_dau_chuyen();
                let p = nhac::dang_phat();
                if p {
                    nhac::tam_dung();
                    std::thread::sleep(CHO_DUNG);
                }
                p
            };
            // dừng rồi mà vẫn có app phát ra thiết bị cũ (app không có nút dừng của Windows): ngắt thiết bị cũ ngay,
            // trước khi thiết bị mới kịp có âm thanh
            let mut bi_cat = Vec::new();
            let da_ngat_cu = chup().iter().any(|b| b.dia_chi != den && b.dang_phat());
            if da_ngat_cu {
                match chuyen(tn, Dich::GiuNguyen, &cu, Some(p), |_| false) {
                    Ok(app) => bi_cat = app,
                    Err(e) => return Some(format!("\"{ten_moi}\" vừa kết nối trong lúc đang phát nên nhạc đã dừng. {e}")),
                }
            }
            // chờ thiết bị mới tự có âm thanh (không gửi lệnh nối: gửi giữa chừng làm nó nối lại từ đầu)
            let co_am = {
                let _g = nhac::bat_dau_chuyen();
                cho(|| chup().iter().any(|b| b.dia_chi == den && b.dau_ra.co_am), CHO_THIET_BI_MOI)
            };
            if !co_am {
                if !da_ngat_cu {
                    // thiết bị cũ vẫn còn: nghe tiếp như cũ
                    if p {
                        nhac::phat_tiep();
                    }
                    return None;
                }
                return Some(format!(
                    "\"{ten_moi}\" vừa kết nối trong lúc đang phát nên nhạc đã dừng, nhưng \"{ten_moi}\" chưa có âm thanh. Chọn thiết bị muốn nghe ở \"Đổi thiết bị phát\"."
                ));
            }
            match chuyen(tn, Dich::Bt { dia_chi: den, noi: false }, &cu, Some(p), |p| p && nhac::tuy_chon().giu_khi_chuyen) {
                Ok(app) => {
                    bi_cat.extend(app.into_iter().filter(|a| !bi_cat.contains(a)).collect::<Vec<_>>());
                    (!bi_cat.is_empty()).then(|| {
                        format!(
                            "Đã chuyển sang \"{ten_moi}\". {} không dừng được nên bị cắt tiếng ở thiết bị cũ (máy này chỉ phát ra một thiết bị Bluetooth mỗi lúc).",
                            bi_cat.join(", ")
                        )
                    })
                }
                Err(e) => Some(format!("\"{ten_moi}\" vừa kết nối trong lúc đang phát nên nhạc đã dừng. {e}")),
            }
        }
        Viec::BoGiu { ngat } => {
            let ten_ngat = ten(&ngat);
            let app = nay.iter().find(|b| b.dia_chi == ngat).map(|b| b.dau_ra.app.join(", ")).unwrap_or_default();
            match chuyen(tn, Dich::GiuNguyen, std::slice::from_ref(&ngat), None, |p| p && nhac::tuy_chon().giu_khi_chuyen) {
                Ok(_) => Some(format!(
                    "{app} đang phát vào \"{ten_ngat}\" trong lúc loa đang chọn là thiết bị Bluetooth khác. Máy này chỉ phát ra một thiết bị Bluetooth mỗi lúc nên đã ngắt \"{ten_ngat}\"."
                )),
                Err(e) => Some(format!("{app} đang giữ âm thanh ở \"{ten_ngat}\", loa đang chọn sẽ không phát được. Tắt {app} hoặc đổi loa trong {app}. {e}")),
            }
        }
    }
}

/// Vòng nền: mỗi 300 ms xem các thiết bị Bluetooth; thiết bị thứ hai vào trong lúc đang phát, hoặc app giữ thiết bị
/// Bluetooth không phải loa mặc định, thì dừng nhạc và chuyển theo thứ tự an toàn. Lỗi, app không dừng được: hiện cảnh báo.
pub fn theo_doi(app: tauri::AppHandle, tn: TaiNghe) {
    use tauri::Emitter;
    std::thread::spawn(move || {
        let mut truoc: Option<Vec<Bt>> = None;
        let mut da_xu_ly = HashSet::new();
        loop {
            std::thread::sleep(NHIP);
            let nay = chup();
            // đang có lần chuyển chạy (giữ KHOA) thì để nó làm xong
            let khoa = KHOA.try_lock();
            if let Some(a) = khoa.as_ref().ok().and_then(|_| ngat_lai(&nay, &ds_vua_ngat())) {
                let _g = nhac::bat_dau_chuyen();
                // chỉ ngắt lại một lần: nó còn tự nối nữa thì thôi chặn, để vòng theo dõi xử lý như thiết bị mới vào
                nho_vua_ngat(&a, false);
                let ten = nay.iter().find(|b| b.dia_chi == a).map(|b| b.ten.clone()).unwrap_or_default();
                let _ = tn.gui(Lenh::Ngat(a.clone()));
                let kq = ngat_that(&a, &ten);
                ghi(&format!("{ten} tự nối lại lúc thiết bị khác đang là loa phát, ngắt lại một lần: {kq:?}"));
                if kq.is_err() {
                    let _ = tn.gui(Lenh::BoChan(a));
                }
                drop(khoa);
                truoc = Some(chup());
                continue;
            }
            drop(khoa);
            let viec = xet(truoc.as_deref().filter(|_| !nhac::dang_chuyen()), &nay, &mut da_xu_ly);
            if let Some(v) = viec {
                ghi(&format!("tự xử lý: {v:?}"));
                if let Some(bao) = lam(&tn, &nay, v) {
                    let _ = app.emit(SU_KIEN_CANH_BAO, bao);
                    crate::khay::hien_cua_so(&app);
                }
                // những gì đổi trong lúc chuyển đã được xử lý: lấy mốc mới
                truoc = Some(chup());
                continue;
            }
            truoc = Some(nay);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bt(dia_chi: &str, noi: bool, co_am: bool, mac_dinh: bool, app: &[&str]) -> Bt {
        Bt {
            dia_chi: dia_chi.into(),
            ten: dia_chi.into(),
            noi,
            dau_ra: DauRaBt { co_am, mac_dinh, app: app.iter().map(|s| s.to_string()).collect() },
        }
    }

    #[test]
    fn thiet_bi_thu_hai_vao_luc_dang_phat_thi_chuyen_sang_no() {
        let mut x = HashSet::new();
        let buds = bt("buds", true, true, true, &["msedge"]);
        let truoc = [buds.clone(), bt("boom", false, false, false, &[])];
        // Boom vừa nối Bluetooth (chưa có âm thanh) trong lúc Buds đang phát
        let nay = [buds.clone(), bt("boom", true, false, false, &[])];
        assert_eq!(xet(Some(&truoc), &nay, &mut x), Some(Viec::SangMoi { den: "boom".into() }));
        // đã nối từ trước, giờ mới có âm thanh: cũng tính là vừa vào
        let truoc = [buds.clone(), bt("boom", true, false, false, &[])];
        let nay = [buds.clone(), bt("boom", true, true, false, &[])];
        assert_eq!(xet(Some(&truoc), &nay, &mut x), Some(Viec::SangMoi { den: "boom".into() }));
    }

    #[test]
    fn khong_ai_phat_thi_de_yen() {
        let mut x = HashSet::new();
        let truoc = [bt("buds", true, true, true, &[]), bt("boom", false, false, false, &[])];
        let nay = [bt("buds", true, true, true, &[]), bt("boom", true, true, false, &[])];
        assert_eq!(xet(Some(&truoc), &nay, &mut x), None);
        // chính thiết bị đang phát vào hộp rồi ra lại: không phải thiết bị thứ hai
        let truoc = [bt("buds", false, false, false, &[])];
        let nay = [bt("buds", true, true, true, &["msedge"])];
        assert_eq!(xet(Some(&truoc), &nay, &mut x), None);
    }

    #[test]
    fn lan_dau_chi_ghi_nho() {
        let mut x = HashSet::new();
        let nay = [bt("buds", true, true, false, &["UltraViewer_Desktop"]), bt("boom", true, true, true, &[])];
        assert_eq!(xet(None, &nay, &mut x), None);
        // vụ bị giữ có sẵn lúc mở app không tự ngắt ở nhịp sau
        assert_eq!(xet(Some(&nay), &nay, &mut x), None);
    }

    #[test]
    fn app_giu_thiet_bi_khong_phai_mac_dinh_chi_xu_ly_mot_lan() {
        let mut x = HashSet::new();
        let truoc = [bt("buds", true, true, false, &[]), bt("boom", true, true, true, &[])];
        let nay = [bt("buds", true, true, false, &["UltraViewer_Desktop"]), bt("boom", true, true, true, &[])];
        assert_eq!(xet(Some(&truoc), &nay, &mut x), Some(Viec::BoGiu { ngat: "buds".into() }));
        assert_eq!(xet(Some(&nay), &nay, &mut x), None);
        // app thôi giữ rồi giữ lại: là lần xuất hiện mới
        assert_eq!(xet(Some(&nay), &truoc, &mut x), None);
        assert_eq!(xet(Some(&truoc), &nay, &mut x), Some(Viec::BoGiu { ngat: "buds".into() }));
        // loa mặc định là loa máy tính: app phát ra tai nghe theo lựa chọn riêng của nó là hợp lệ
        let mut x = HashSet::new();
        let nay = [bt("buds", true, true, false, &["Discord"]), bt("boom", true, true, false, &[])];
        assert_eq!(xet(Some(&nay), &nay, &mut x), None);
    }

    #[test]
    fn chon_dung_thiet_bi_cu_de_ngat() {
        let ds = [
            bt("buds", true, true, true, &[]),
            bt("air6", true, true, false, &["UltraViewer_Desktop"]),
            bt("boom", true, true, false, &[]),
            bt("cu", false, false, false, &[]),
        ];
        let ten = |v: Vec<&Bt>| v.into_iter().map(|b| b.dia_chi.clone()).collect::<Vec<_>>();
        // đổi sang Boom: ngắt loa mặc định (Buds) và thiết bị đang có app phát (Air6), không đụng Boom
        assert_eq!(ten(can_ngat(&ds, Some("boom"), &[], true)), ["buds", "air6"]);
        // đổi sang loa máy tính
        assert_eq!(ten(can_ngat(&ds, None, &[], true)), ["buds", "air6"]);
        // bấm Ngắt Boom: chỉ ngắt Boom
        assert_eq!(ten(can_ngat(&ds, None, &["boom".into()], false)), ["boom"]);
        // thiết bị không còn nối thì không cần ngắt
        assert!(can_ngat(&ds, None, &["cu".into()], false).is_empty());
    }

    #[test]
    fn thiet_bi_vua_ngat_tu_noi_lai_luc_dang_phat_thi_ngat_lai() {
        let vua = ["buds".to_string()];
        let nay = [bt("buds", true, false, false, &[]), bt("boom", true, true, true, &["msedge"])];
        assert_eq!(ngat_lai(&nay, &vua), Some("buds".into()));
        // đã kịp có âm thanh cũng ngắt lại
        let nay_am = [bt("buds", true, true, false, &[]), bt("boom", true, true, true, &["msedge"])];
        assert_eq!(ngat_lai(&nay_am, &vua), Some("buds".into()));
        // Boom là loa mặc định nhưng nhạc đang dừng: vẫn ngắt lại, giữ đúng thiết bị người dùng đang dùng
        let nay_dung = [bt("buds", true, false, false, &[]), bt("boom", true, true, true, &[])];
        assert_eq!(ngat_lai(&nay_dung, &vua), Some("buds".into()));
        // loa phát là loa máy tính, không thiết bị Bluetooth nào khác đang phát: để yên
        let nay_im = [bt("buds", true, false, false, &[]), bt("boom", true, true, false, &[])];
        assert_eq!(ngat_lai(&nay_im, &vua), None);
        // thiết bị không do app vừa ngắt: để `xet` lo (chuyển sang nó)
        assert_eq!(ngat_lai(&nay, &[]), None);
        // chưa nối lại thì thôi
        let chua = [bt("buds", false, false, false, &[]), bt("boom", true, true, true, &["msedge"])];
        assert_eq!(ngat_lai(&chua, &vua), None);
    }

    #[test]
    fn dau_vua_ngat_ghi_roi_xoa() {
        let a = "00:00:00:00:00:01";
        nho_vua_ngat(a, true);
        assert!(ds_vua_ngat().iter().any(|x| x == a));
        // ngắt lại một lần (hoặc người dùng chọn lại thiết bị) thì bỏ dấu
        nho_vua_ngat(a, false);
        assert!(!ds_vua_ngat().iter().any(|x| x == a));
    }

    #[test]
    fn doc_dia_chi() {
        assert_eq!(so_dia_chi("0A:1B:2C:3D:4E:5F"), Ok(0x0A1B2C3D4E5F));
        assert!(so_dia_chi("xx").is_err());
    }
}
