import { useCallback, useState } from "react";

/** Kiểu EQ người dùng tự đặt tên và lưu lại, riêng cho từng tai nghe (theo địa chỉ). */
export interface KieuRieng {
  ten: string;
  gains: number[];
}

export const TIEN_TO = "rieng:";
export const DAI_TEN_TOI_DA = 30;

const khoa = (diaChi: string) => `eq-kieu-rieng:${diaChi}`;

function doc(diaChi: string): KieuRieng[] {
  try {
    const v: unknown = JSON.parse(localStorage.getItem(khoa(diaChi)) ?? "[]");
    if (!Array.isArray(v)) return [];
    return v.filter(
      (k): k is KieuRieng =>
        typeof k?.ten === "string" && Array.isArray(k.gains) && k.gains.every((g: unknown) => typeof g === "number"),
    );
  } catch {
    return [];
  }
}

/** Danh sách kiểu riêng của một tai nghe, kèm hàm lưu (ghi đè nếu trùng tên) và xóa. */
export function useKieuRieng(diaChi: string | null) {
  const [ds, setDs] = useState<KieuRieng[]>(() => (diaChi ? doc(diaChi) : []));
  const ghi = useCallback(
    (moi: KieuRieng[]) => {
      if (!diaChi) return;
      localStorage.setItem(khoa(diaChi), JSON.stringify(moi));
      setDs(moi);
    },
    [diaChi],
  );
  const luu = (k: KieuRieng) => ghi([...ds.filter((x) => x.ten !== k.ten), k].sort((a, b) => a.ten.localeCompare(b.ten, "vi")));
  const xoa = (ten: string) => ghi(ds.filter((x) => x.ten !== ten));
  /** Kiểu riêng trùng đường cong này (để hiện đúng tên khi đang dùng). */
  const timTheoCong = (gains: number[] | null | undefined) =>
    gains ? ds.find((k) => JSON.stringify(k.gains) === JSON.stringify(gains)) : undefined;
  return { ds, luu, xoa, timTheoCong };
}

export type KieuRiengDieuKhien = ReturnType<typeof useKieuRieng>;
