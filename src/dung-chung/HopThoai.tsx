import { useEffect, useRef, type ReactNode } from "react";
import { BieuTuong } from "./BieuTuong";
import { laTrenCung } from "./laTrenCung";
import { NutVeTrangChu, useVeTrangChu } from "./VeTrangChu";

interface Props {
  tieuDe: string;
  khiDong: () => void;
  children: ReactNode;
}

/** Hộp thoại trượt từ dưới lên; Esc hoặc bấm nền để đóng, nút Trang chủ đóng hết mọi hộp. */
export function HopThoai({ tieuDe, khiDong, children }: Props) {
  const goc = useRef<HTMLDivElement>(null);
  useVeTrangChu(khiDong);
  useEffect(() => {
    const f = (e: KeyboardEvent) => e.key === "Escape" && laTrenCung(goc.current) && khiDong();
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  }, [khiDong]);
  return (
    <div className="phu" onMouseDown={(e) => e.target === e.currentTarget && khiDong()}>
      <div className="hop" role="dialog" aria-modal="true" aria-label={tieuDe} ref={goc}>
        <div className="hop-dau">
          <h2>{tieuDe}</h2>
          <NutVeTrangChu />
          <button type="button" className="nut-vuong" aria-label="Đóng" title="Đóng" onClick={khiDong}>
            <BieuTuong ten="dong" />
          </button>
        </div>
        {children}
      </div>
    </div>
  );
}
