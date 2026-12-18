import { useState } from "react";
import { ThongBao } from "../../dung-chung/ThongBao";
import { chuLoi, moCaiDatBluetooth, type TrangThai } from "../../dung-chung/tauri";
import { GuiThongTin } from "../bao-cao";
import { chuPin } from "../pin/xuLy";

/** Thông tin thiết bị, nút gửi thông tin (báo cáo thiết bị; `khongNutGui` khi màn đã có thẻ gửi) và nút mở Cài đặt Bluetooth. */
export function NhomThongTin({ tt, khongNutGui }: { tt: TrangThai; khongNutGui?: boolean }) {
  const [loi, setLoi] = useState<string | null>(null);
  const hang: [string, string][] = [["Tên", tt.ten ?? "Tai nghe"]];
  if (tt.diaChi) hang.push(["Địa chỉ", tt.diaChi]);
  if (tt.firmware) hang.push(["Phần mềm", tt.firmware]);
  if (tt.hang) hang.push(["Hãng", tt.hang]);
  if (tt.pinWindows !== null || tt.ketNoi === "chung-chung") hang.push(["Pin Windows báo", chuPin(tt.pinWindows)]);
  return (
    <>
      <div className="the nhom">
        {hang.map(([nhan, gia]) => (
          <div className="dong thong-tin-dong" key={nhan}>
            <span className="dong-tieu-de">{nhan}</span>
            <span className="gia-tri">{gia}</span>
          </div>
        ))}
      </div>
      {tt.diaChi && !khongNutGui && <GuiThongTin diaChi={tt.diaChi} />}
      <button type="button" className="nut to nut-bt" onClick={() => moCaiDatBluetooth().catch((e) => setLoi(chuLoi(e)))}>
        Mở Cài đặt Bluetooth
      </button>
      <ThongBao noiDung={loi} khiDong={() => setLoi(null)} />
    </>
  );
}
