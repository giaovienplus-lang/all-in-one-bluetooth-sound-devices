import { getCurrentWindow } from "@tauri-apps/api/window";
import type { ReactNode } from "react";
import { BieuTuong } from "./BieuTuong";

/** Thanh tiêu đề tự vẽ thay khung Windows: kéo để di chuyển cửa sổ, nút thu nhỏ và ẩn xuống khay; `nutThem` đứng trước hai nút đó. */
export function ThanhTieuDe({ nutThem }: { nutThem?: ReactNode }) {
  const cuaSo = getCurrentWindow();
  return (
    <div className="thanh-tieu-de" data-tauri-drag-region>
      <span className="ttd-ten" data-tauri-drag-region>
        All In One Bluetooth Sound Devices
      </span>
      {nutThem}
      <button type="button" className="ttd-nut" aria-label="Thu nhỏ" title="Thu nhỏ" onClick={() => cuaSo.minimize()}>
        <BieuTuong ten="thuNho" size={18} />
      </button>
      <button
        type="button"
        className="ttd-nut ttd-dong"
        aria-label="Ẩn xuống khay"
        title="Ẩn xuống khay (vẫn chạy ở góc phải thanh tác vụ)"
        onClick={() => cuaSo.close()}
      >
        <BieuTuong ten="dong" size={18} />
      </button>
    </div>
  );
}
