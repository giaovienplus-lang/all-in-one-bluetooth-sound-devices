import type { Mau } from "../../dung-chung/BieuTuong";

export const chuPin = (p: number | null) => (p === null ? "—" : `${p}%`);

/** Xanh lá > 40%, vàng từ 21 đến 40%, đỏ từ 20% trở xuống. */
export function mauPin(p: number | null): Mau {
  if (p === null) return "gray";
  if (p <= 20) return "red";
  if (p <= 40) return "yellow";
  return "green";
}
