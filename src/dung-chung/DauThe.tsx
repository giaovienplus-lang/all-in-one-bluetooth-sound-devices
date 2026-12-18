import { BieuTuong, type TenBieuTuong } from "./BieuTuong";

/** Đầu thẻ: biểu tượng nhỏ, tên thẻ, chữ phụ (vd. "Đang đổi…") ở bên phải. */
export function DauThe({ bieuTuong, ten, phu }: { bieuTuong: TenBieuTuong; ten: string; phu?: string }) {
  return (
    <div className="the-dau">
      <BieuTuong ten={bieuTuong} size={20} />
      <span className="the-tieu-de">{ten}</span>
      <span className="the-phu" aria-live="polite">{phu}</span>
    </div>
  );
}
