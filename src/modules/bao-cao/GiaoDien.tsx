import { useEffect, useState } from "react";
import { BieuTuong, OBieuTuong } from "../../dung-chung/BieuTuong";
import { HopThoai } from "../../dung-chung/HopThoai";
import { chuLoi } from "../../dung-chung/tauri";
import { KenhTacGia } from "../cai-dat-app";
import { guiGithub, thuBaoCao, type BaoCao } from "./duLieu";

/** Nút "Gửi thông tin thiết bị" và hộp xem trước báo cáo; người dùng xem hết rồi mới gửi. */
export function GuiThongTin({ diaChi }: { diaChi: string }) {
  const [mo, setMo] = useState(false);
  return (
    <>
      <button type="button" className="nut to nut-bt" onClick={() => setMo(true)}>
        <BieuTuong ten="gui" size={18} />
        Gửi thông tin thiết bị
      </button>
      {mo && <HopBaoCao diaChi={diaChi} khiDong={() => setMo(false)} />}
    </>
  );
}

/**
 * Thẻ mời gửi thông tin thiết bị ở màn chính: thiết bị chưa có bộ điều khiển riêng (`chuaHoTro`) hoặc còn thiếu tính năng.
 * Bấm thì mở cùng hộp xem trước báo cáo như nút "Gửi thông tin thiết bị".
 */
export function YeuCauHoTro({ diaChi, chuaHoTro, phu }: { diaChi: string; chuaHoTro?: boolean; phu?: string }) {
  const [mo, setMo] = useState(false);
  return (
    <>
      <section className={`the yc-the${chuaHoTro ? " chua" : ""}`}>
        <OBieuTuong ten="gui" mau={chuaHoTro ? "orange" : "blue"} />
        <span className="yc-chu">
          <b>{chuaHoTro ? "Chưa hỗ trợ đầy đủ" : "Thiếu tính năng?"}</b>
          <span>{phu ?? (chuaHoTro ? "Gửi thông tin để được hỗ trợ ở bản sau." : "Bấm gửi để xin bổ sung.")}</span>
        </span>
        <button type="button" className={`nut yc-nut${chuaHoTro ? " chinh" : ""}`} onClick={() => setMo(true)}>
          Gửi thông tin
        </button>
      </section>
      {mo && <HopBaoCao diaChi={diaChi} khiDong={() => setMo(false)} />}
    </>
  );
}

function HopBaoCao({ diaChi, khiDong }: { diaChi: string; khiDong: () => void }) {
  const [bc, setBc] = useState<BaoCao | null>(null);
  const [loi, setLoi] = useState<string | null>(null);
  const [bao, setBao] = useState<string | null>(null);
  useEffect(() => {
    let con = true;
    thuBaoCao(diaChi).then(
      (b) => con && setBc(b),
      (e) => con && setLoi(chuLoi(e)),
    );
    return () => {
      con = false;
    };
  }, [diaChi]);

  const chep = () =>
    bc &&
    navigator.clipboard.writeText(`${bc.tieuDe}\n\n${bc.noiDung}`).then(
      () => setBao("Đã chép. Dán vào tin nhắn hoặc trang GitHub."),
      () => setBao("Không chép được. Bôi đen nội dung rồi bấm Ctrl+C."),
    );

  return (
    <HopThoai tieuDe="Gửi thông tin thiết bị" khiDong={khiDong}>
      {!bc && !loi && (
        <div className="bc-cho" role="status">
          <span className="bc-xoay" aria-hidden="true" />
          <b>Đang thu thông tin… khoảng 10 giây</b>
          <span>App chỉ đọc và nghe, không gửi lệnh nào tới thiết bị.</span>
        </div>
      )}
      {loi && <p className="bc-loi">{loi}</p>}
      {bc && (
        <>
          <p className="tb-goi-y">
            Đây là toàn bộ nội dung sẽ gửi. Địa chỉ Bluetooth đã che (chỉ giữ mã nhà sản xuất), không có tên máy tính hay tên bạn.
          </p>
          <pre className="bc-xem" tabIndex={0}>
            {`${bc.tieuDe}\n\n${bc.noiDung}`}
          </pre>
          {bao && (
            <p className="bc-bao" role="status">
              {bao}
            </p>
          )}
          <div className="hai-nut">
            <button type="button" className="nut to" onClick={chep}>
              Sao chép
            </button>
            <button type="button" className="nut chinh to" onClick={() => guiGithub(bc).catch((e) => setBao(chuLoi(e)))}>
              Gửi qua GitHub
            </button>
          </div>
          <p className="tb-goi-y">
            Gửi qua GitHub cần tài khoản GitHub (miễn phí). Không có tài khoản: bấm Sao chép rồi nhắn cho kênh Thuận Thân Thiện.
          </p>
          <div className="bc-kenh">
            <KenhTacGia />
          </div>
        </>
      )}
    </HopThoai>
  );
}
