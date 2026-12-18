import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useRef, useState } from "react";
import { BieuTuong } from "../../dung-chung/BieuTuong";
import { useTrangThai } from "../../dung-chung/useTrangThai";
import { Pin } from "../pin";
import { HinhThietBi } from "../thiet-bi";

const TU_DONG = 7000;
const AN_DAN = 260;

/** Popup "vừa kết nối" ở góc màn hình, kiểu AirPods trên iPhone: tên, hình, pin; tự đóng sau vài giây. */
export function ThongBaoKetNoi() {
  const [diaChi, setDiaChi] = useState(() => decodeURIComponent(location.hash.split("/")[1] ?? ""));
  const [dangDong, setDangDong] = useState(false);
  const [lan, setLan] = useState(0);
  const re = useRef(false);
  const the = useRef<HTMLDivElement>(null);
  const tt = useTrangThai();

  const dong = () => {
    setDangDong(true);
    window.setTimeout(() => getCurrentWindow().close(), AN_DAN);
  };

  // thiết bị khác vừa nối trong lúc popup còn mở: đổi sang thiết bị đó, đếm lại giờ
  useEffect(() => {
    const bo = listen<string>("thong-bao-moi", (e) => {
      setDiaChi(e.payload);
      setDangDong(false);
      setLan((l) => l + 1);
    });
    return () => void bo.then((f) => f());
  }, []);

  // tự đóng, trừ khi đang trỏ chuột vào
  useEffect(() => {
    const hen = window.setInterval(() => !re.current && dong(), TU_DONG);
    return () => window.clearInterval(hen);
  }, [lan]);

  // cửa sổ vừa khít nội dung (thẻ + lề 10 px mỗi phía), kể cả khi hàng pin hiện ra sau
  useEffect(() => {
    const el = the.current;
    if (!el) return;
    const ro = new ResizeObserver(() => invoke("dat_cao_thong_bao", { cao: el.offsetHeight + 20 }).catch(() => {}));
    ro.observe(el);
    return () => ro.disconnect();
  }, [lan]);

  const tb = tt?.thietBi.find((t) => t.diaChi === diaChi);
  const dieuKhien = tt?.diaChi === diaChi ? tt : null;
  const coPinTai = dieuKhien && (dieuKhien.pinTrai !== null || dieuKhien.pinPhai !== null);

  const moApp = () => {
    invoke("mo_cua_so_chinh").catch(() => {});
    dong();
  };

  return (
    <div
      className={`pkn-the${dangDong ? " dang-dong" : ""}`}
      key={lan}
      ref={the}
      onMouseEnter={() => (re.current = true)}
      onMouseLeave={() => (re.current = false)}
    >
      <button type="button" className="pkn-dong" aria-label="Đóng" title="Đóng" onClick={dong}>
        <BieuTuong ten="dong" size={18} />
      </button>
      <div className="pkn-ten">{tb?.ten ?? tt?.ten ?? "Thiết bị Bluetooth"}</div>
      <div className="pkn-trang-thai">
        <span className="pkn-cham" />
        Đã kết nối
      </div>
      <div className="pkn-hinh">
        <HinhThietBi laLoa={tb?.laLoa} size={84} />
      </div>
      {coPinTai ? (
        <Pin tt={dieuKhien} />
      ) : tb?.pinWindows != null ? (
        <div className="pkn-pin-mot">
          Pin <b>{tb.pinWindows}%</b>
        </div>
      ) : null}
      <button type="button" className="nut chinh pkn-mo" onClick={moApp}>
        Mở bảng điều khiển
      </button>
    </div>
  );
}
