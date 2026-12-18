import type { TrangThai } from "../../dung-chung/tauri";
import { YeuCauHoTro } from "../bao-cao";
import { NhomThongTin } from "./NhomThongTin";

/** Thiết bị chưa có bộ điều khiển riêng: thẻ mời gửi thông tin lên đầu, rồi thông tin chung do Windows báo. */
export function ThongTinChung({ tt }: { tt: TrangThai }) {
  return (
    <>
      {tt.diaChi && <YeuCauHoTro diaChi={tt.diaChi} chuaHoTro />}
      {tt.pinWindows === null && <p className="phu-de">Thiết bị này không báo pin cho Windows.</p>}
      <NhomThongTin tt={tt} khongNutGui />
    </>
  );
}
