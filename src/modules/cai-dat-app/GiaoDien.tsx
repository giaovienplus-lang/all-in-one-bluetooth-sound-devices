import { getVersion } from "@tauri-apps/api/app";
import { useEffect, useState } from "react";
import { BieuTuong } from "../../dung-chung/BieuTuong";
import { CongTac } from "../../dung-chung/CongTac";
import { chuLoi } from "../../dung-chung/tauri";
import { MucCapNhat } from "../cap-nhat";
import {
  datCheDo,
  datKhoiDong,
  datTuyChonNhac,
  docCheDo,
  layKhoiDong,
  layTuyChonNhac,
  useGiaoDienDangHien,
  type CheDoGiaoDien,
  type TuyChonNhac,
} from "./duLieu";
import { BanQuyen, KenhTacGia } from "./KenhTacGia";

const CAC_CHE_DO: { id: CheDoGiaoDien; ten: string }[] = [
  { id: "sang", ten: "Sáng" },
  { id: "toi", ten: "Tối" },
  { id: "he-thong", ten: "Theo Windows" },
];

/** Nút mặt trời/mặt trăng trên thanh tiêu đề: bấm một lần đổi sáng ↔ tối. */
function NutSangToi() {
  const toi = useGiaoDienDangHien() === "toi";
  const nhan = toi ? "Chuyển sang giao diện sáng" : "Chuyển sang giao diện tối";
  return (
    <button type="button" className="ttd-nut" aria-label={nhan} title={nhan} onClick={() => datCheDo(toi ? "sang" : "toi")}>
      <BieuTuong ten={toi ? "matTroi" : "trang"} size={18} />
    </button>
  );
}

/** Công tắc "Mở cùng Windows": đọc lại từ Windows mỗi lần mở hộp (người dùng có thể tắt trong Task Manager). */
function MoCungWindows() {
  const [bat, setBat] = useState<boolean | null>(null);
  const [cho, setCho] = useState(false);
  const [loi, setLoi] = useState<string | null>(null);
  useEffect(() => {
    layKhoiDong().then(setBat, () => setBat(false));
  }, []);
  const doi = (moi: boolean) => {
    setCho(true);
    setLoi(null);
    datKhoiDong(moi)
      .then(() => setBat(moi), (e) => setLoi(chuLoi(e)))
      .finally(() => setCho(false));
  };
  return (
    <section>
      <h3 className="nhom-ten">Khởi động</h3>
      <div className="the nhom">
        <div className="dong">
          <div className="dong-chu">
            <div className="dong-tieu-de">Mở cùng Windows</div>
            <div className="dong-phu">{loi ?? "Chạy ẩn ở khay, bấm biểu tượng để mở"}</div>
          </div>
          <CongTac nhan="Mở cùng Windows" bat={bat} cho={cho} khiDoi={doi} />
        </div>
      </div>
    </section>
  );
}

const DONG_NHAC: { khoa: keyof TuyChonNhac; ten: string; phu: string }[] = [
  { khoa: "giuKhiChuyen", ten: "Giữ nhạc khi chuyển thiết bị", phu: "Đang nghe thì phát tiếp ở thiết bị mới" },
  { khoa: "phatKhiNoi", ten: "Tự phát nhạc khi kết nối", phu: "Vừa nối thì phát tiếp bài đang dừng" },
  { khoa: "dungKhiNgat", ten: "Tự dừng nhạc khi ngắt", phu: "Không để nhạc phát ra loa máy tính" },
];

/** Ba công tắc nhạc khi đổi thiết bị; đổi là lưu ngay. */
function TuyChonNhacMuc() {
  const [tc, setTc] = useState<TuyChonNhac | null>(null);
  const [cho, setCho] = useState(false);
  const [loi, setLoi] = useState<string | null>(null);
  useEffect(() => {
    layTuyChonNhac().then(setTc, (e) => setLoi(chuLoi(e)));
  }, []);
  const doi = (khoa: keyof TuyChonNhac, bat: boolean) => {
    if (!tc) return;
    const moi = { ...tc, [khoa]: bat };
    setCho(true);
    setLoi(null);
    datTuyChonNhac(moi)
      .then(() => setTc(moi), (e) => setLoi(chuLoi(e)))
      .finally(() => setCho(false));
  };
  return (
    <section>
      <h3 className="nhom-ten">Nhạc khi đổi thiết bị</h3>
      <div className="the nhom">
        {DONG_NHAC.map((d) => (
          <div className="dong" key={d.khoa}>
            <div className="dong-chu">
              <div className="dong-tieu-de">{d.ten}</div>
              <div className="dong-phu">{d.phu}</div>
            </div>
            <CongTac nhan={d.ten} bat={tc ? tc[d.khoa] : null} cho={cho} khiDoi={(b) => doi(d.khoa, b)} />
          </div>
        ))}
      </div>
      {loi && <p className="dong-phu">{loi}</p>}
    </section>
  );
}

const SU_KIEN_MO = "mo-cai-dat";

/** Mở hộp Cài đặt duy nhất của app (hộp nằm ở `cai-dat-khac`, gom cả phần tai nghe). */
export const moCaiDat = () => window.dispatchEvent(new Event(SU_KIEN_MO));

/** Hộp Cài đặt đang mở không; nút ⋯ và nút Cài đặt ở màn chính cùng mở một hộp. */
export function useMoCaiDat(): [boolean, (mo: boolean) => void] {
  const [mo, setMo] = useState(false);
  useEffect(() => {
    const bat = () => setMo(true);
    window.addEventListener(SU_KIEN_MO, bat);
    return () => window.removeEventListener(SU_KIEN_MO, bat);
  }, []);
  return [mo, setMo];
}

/** Nút trên thanh tiêu đề: sáng/tối và nút ⋯ mở Cài đặt; dùng được cả khi chưa nối tai nghe. */
export function CaiDatApp() {
  return (
    <>
      <NutSangToi />
      <button type="button" className="ttd-nut" aria-label="Cài đặt" title="Cài đặt" onClick={moCaiDat}>
        <BieuTuong ten="them" size={18} />
      </button>
    </>
  );
}

/** Phần chung của hộp Cài đặt: nhạc, giao diện, khởi động, cập nhật, giới thiệu. */
export function MucCaiDatApp() {
  const [cheDo, setCheDo] = useState<CheDoGiaoDien>(docCheDo);
  const [banSo, setBanSo] = useState("");
  useEffect(() => {
    getVersion().then(setBanSo, () => {});
  }, []);
  const chon = (c: CheDoGiaoDien) => {
    datCheDo(c);
    setCheDo(c);
  };
  return (
    <>
      <TuyChonNhacMuc />
      <section>
        <h3 className="nhom-ten">Giao diện</h3>
        <div className="phan-doan" role="radiogroup" aria-label="Giao diện">
          {CAC_CHE_DO.map((c) => (
            <button key={c.id} type="button" role="radio" aria-checked={cheDo === c.id} onClick={() => chon(c.id)}>
              {c.ten}
            </button>
          ))}
        </div>
      </section>
      <MoCungWindows />
      <MucCapNhat />
      <section>
        <h3 className="nhom-ten">Giới thiệu</h3>
        <div className="the nhom gioi-thieu">
          <b>All In One Bluetooth Sound Devices</b>
          {banSo && <span>Phiên bản {banSo}</span>}
          <span>Điều khiển tai nghe, loa Bluetooth và đầu ra âm thanh trên Windows.</span>
          <BanQuyen />
          <span>Xem thêm mẹo và cập nhật trên trang web thuanthanthien.pages.dev (bấm dòng bản quyền ở trên) và kênh:</span>
          <KenhTacGia />
          <span>Phần mềm mã nguồn mở theo giấy phép GPL-3.0.</span>
        </div>
      </section>
    </>
  );
}
