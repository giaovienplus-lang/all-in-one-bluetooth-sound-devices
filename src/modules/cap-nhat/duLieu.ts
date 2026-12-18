import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";

export type BanMoi = { version: string; ghiChu: string; url: string; sha256: string; chuKy: string };
/** `sanSang`: bản mới đã tải và kiểm chữ ký xong, chỉ chờ thay. */
export type TrangThaiCapNhat = { hienTai: string; dangKiem: boolean; sanSang: BanMoi | null; moiNhat: boolean; loi: string | null };

export const kiemCapNhat = () => invoke<void>("kiem_cap_nhat");
/** Thay bằng bản mới rồi mở lại app (app hiện tại tự thoát). */
export const capNhatNgay = () => invoke<void>("cap_nhat_ngay");

/** Trạng thái cập nhật, tự đổi theo sự kiện "cap-nhat" từ Rust (vòng kiểm nền 6 giờ/lần hoặc bấm Kiểm tra). */
export function useCapNhat() {
  const [tt, setTt] = useState<TrangThaiCapNhat | null>(null);
  useEffect(() => {
    let huy = false;
    let boNghe: (() => void) | undefined;
    listen<TrangThaiCapNhat>("cap-nhat", (e) => setTt(e.payload)).then((f) => (huy ? f() : (boNghe = f)));
    invoke<TrangThaiCapNhat>("lay_cap_nhat").then((t) => !huy && setTt(t), () => {});
    return () => {
      huy = true;
      boNghe?.();
    };
  }, []);
  return tt;
}
