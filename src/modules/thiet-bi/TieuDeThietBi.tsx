import { BieuTuong } from "../../dung-chung/BieuTuong";
import { useState } from "react";
import { chuLoi, ngatThietBi, type TrangThai } from "../../dung-chung/tauri";
import { ChonTaiNghe } from "./ChonTaiNghe";
import { HinhThietBi } from "./HinhThietBi";

/**
 * Hình tai nghe, tên, trạng thái nối; đang nối thì thêm nút "Đổi thiết bị phát" (tai nghe, loa Bluetooth, loa máy tính...).
 * `baoLoi` hiện thông báo ở cấp app, để còn thấy sau khi màn hình đổi vì vừa chuyển tai nghe.
 */
export function TieuDeThietBi({ tt, baoLoi }: { tt: TrangThai; baoLoi: (s: string) => void }) {
  const noi = tt.ketNoi === "da-ket-noi" || tt.ketNoi === "chung-chung";
  const [dangNgat, setDangNgat] = useState(false);
  const ngat = () => {
    if (!tt.diaChi) return;
    setDangNgat(true);
    ngatThietBi(tt.diaChi)
      .catch((e) => baoLoi(chuLoi(e)))
      .finally(() => setDangNgat(false));
  };
  return (
    <>
      <div className="dau-tren">
        <HinhThietBi laLoa={tt.thietBi.find((t) => t.diaChi === tt.diaChi)?.laLoa} />
        <div className="dau-chu">
          <div className="dau-hang1">
            <h1 className="ten" title={tt.ten ?? undefined}>
              {tt.ten ?? "Tai nghe"}
            </h1>
            {noi && tt.diaChi && (
              <button
                type="button"
                className="nut-ngat"
                disabled={dangNgat}
                aria-label={`Ngắt kết nối ${tt.ten ?? "thiết bị"}`}
                title="Ngắt kết nối (nối lại ở danh sách Thiết bị dùng gần đây)"
                onClick={ngat}
              >
                <BieuTuong ten="nguon" size={18} />
              </button>
            )}
          </div>
          <div className="dau-hang2">
            <span className={`vien mac-${noi ? "green" : "gray"}`}>
              <BieuTuong ten="lienKet" size={16} />
              {noi ? "Đã kết nối" : "Chưa kết nối"}
            </span>
            <ChonTaiNghe tt={tt} khiLoi={baoLoi} />
          </div>
        </div>
      </div>
    </>
  );
}
