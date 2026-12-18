import { invoke } from "@tauri-apps/api/core";
import { useSyncExternalStore } from "react";

export type UngDungAm = { khoa: string; ten: string; muc: number; tatTieng: boolean; dangPhat: boolean };
/**
 * Một đầu ra âm thanh đang bật (loa, tai nghe, jack). `muc` 0–100; `macDinh`: Windows đang phát ra đây.
 * `loai` theo đường cắm; tai nghe Bluetooth cũng ra "jack" nên nhận Bluetooth theo tên trước.
 */
export type LoaAm = {
  id: string;
  ten: string;
  moTa: string;
  loai: "loa-may" | "jack" | "usb" | "hdmi" | "khac";
  muc: number;
  tatTieng: boolean;
  macDinh: boolean;
  ungDung: UngDungAm[];
};
export type Chinh = { muc?: number; tatTieng?: boolean };

/** Loại đầu ra Windows báo (tiếng Anh) → tiếng Việt. */
export function dichMoTa(moTa: string) {
  if (/headset/i.test(moTa)) return "Tai nghe có mic";
  if (/headphone/i.test(moTa)) return "Tai nghe";
  if (/speaker/i.test(moTa)) return "Loa";
  return moTa;
}

/** Tên dễ hiểu: loa trong máy là "Loa máy tính" thay vì tên chip âm thanh; thiết bị Bluetooth, USB giữ tên của nó. */
export const tenDeHieu = (l: LoaAm) => (l.loai === "loa-may" ? "Loa máy tính" : l.ten);

/** Tên cho đầu ra không qua Bluetooth: thêm "Tai nghe cắm dây" cho jack 3.5 mm. */
export const tenDauRa = (l: LoaAm) => (l.loai === "jack" ? "Tai nghe cắm dây" : tenDeHieu(l));

export const datLoaMacDinh = (id: string) => invoke<void>("dat_loa_mac_dinh", { id });
export const chinhLoa = (id: string, c: Chinh) => invoke<void>("chinh_am_luong_loa", { id, ...c });
export const chinhApp = (idLoa: string, khoa: string, c: Chinh) => invoke<void>("chinh_am_luong_app", { idLoa, khoa, ...c });

const CHU_KY = 1200;
let duLieu: LoaAm[] | null = null;
const nguoiNghe = new Set<() => void>();
let hen = 0;

const baoTin = () => nguoiNghe.forEach((f) => f());

/** Đọc lại danh sách đầu ra ngay (sau khi vừa đổi loa, kéo âm lượng...). */
export function docLaiAmLuong() {
  if (document.hidden) return;
  invoke<LoaAm[]>("lay_am_luong").then(
    (d) => {
      duLieu = d;
      baoTin();
    },
    () => {
      // lỗi ngay lần đầu thì coi như chưa thấy đầu ra nào, để màn hình vẫn hiện
      if (duLieu === null) {
        duLieu = [];
        baoTin();
      }
    },
  );
}

function dangKy(f: () => void) {
  nguoiNghe.add(f);
  if (nguoiNghe.size === 1) {
    docLaiAmLuong();
    hen = window.setInterval(docLaiAmLuong, CHU_KY);
    document.addEventListener("visibilitychange", docLaiAmLuong);
  }
  return () => {
    nguoiNghe.delete(f);
    if (nguoiNghe.size === 0) {
      window.clearInterval(hen);
      document.removeEventListener("visibilitychange", docLaiAmLuong);
    }
  };
}

/**
 * Các đầu ra âm thanh đang bật, đọc lại mỗi 1,2 s để theo kịp phím âm lượng và các app khác.
 * Mọi nơi dùng chung một vòng đọc; cửa sổ ẩn xuống khay thì thôi đọc.
 */
export function useAmLuong() {
  const ds = useSyncExternalStore(dangKy, () => duLieu);
  return { ds, docLai: docLaiAmLuong };
}
