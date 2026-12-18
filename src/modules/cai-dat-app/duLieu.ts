import { invoke } from "@tauri-apps/api/core";
import { useSyncExternalStore } from "react";

/** Chế độ giao diện người dùng chọn; "he-thong" thì theo Windows. Lưu trong localStorage. */
export type CheDoGiaoDien = "sang" | "toi" | "he-thong";

const KHOA = "giao-dien";
const toiCuaWindows = window.matchMedia("(prefers-color-scheme: dark)");

export function docCheDo(): CheDoGiaoDien {
  const v = localStorage.getItem(KHOA);
  return v === "sang" || v === "toi" ? v : "he-thong";
}

/** Gắn `data-giao-dien="sang|toi"` lên thẻ gốc; CSS chỉ cần đọc thuộc tính này. */
export function apDungGiaoDien(c: CheDoGiaoDien = docCheDo()) {
  const toi = c === "toi" || (c === "he-thong" && toiCuaWindows.matches);
  document.documentElement.dataset.giaoDien = toi ? "toi" : "sang";
  window.dispatchEvent(new Event(SU_KIEN));
}

const SU_KIEN = "doi-giao-dien";

/** Giao diện đang hiện ("sang" | "toi"), cập nhật mỗi lần đổi (kể cả khi Windows đổi lúc đang "Theo Windows"). */
export function useGiaoDienDangHien() {
  return useSyncExternalStore(
    (bao) => {
      window.addEventListener(SU_KIEN, bao);
      return () => window.removeEventListener(SU_KIEN, bao);
    },
    () => document.documentElement.dataset.giaoDien ?? "sang",
  );
}

export function datCheDo(c: CheDoGiaoDien) {
  localStorage.setItem(KHOA, c);
  apDungGiaoDien(c);
}

// Windows đổi sáng/tối lúc app đang mở thì đổi theo (chỉ khi người dùng chọn "Theo Windows")
toiCuaWindows.addEventListener("change", () => apDungGiaoDien());

/** Mở cùng Windows (chạy ẩn ở khay): Rust ghi/xóa mục khởi động của Windows cho chính file exe đang chạy. */
export const layKhoiDong = () => invoke<boolean>("lay_khoi_dong");
export const datKhoiDong = (bat: boolean) => invoke<void>("dat_khoi_dong", { bat });

/** Tùy chọn nhạc khi đổi thiết bị (Rust lưu và tự làm cả khi app ẩn ở khay). */
export type TuyChonNhac = { giuKhiChuyen: boolean; phatKhiNoi: boolean; dungKhiNgat: boolean };
export const layTuyChonNhac = () => invoke<TuyChonNhac>("lay_tuy_chon_nhac");
export const datTuyChonNhac = (tuyChon: TuyChonNhac) => invoke<void>("dat_tuy_chon_nhac", { tuyChon });
