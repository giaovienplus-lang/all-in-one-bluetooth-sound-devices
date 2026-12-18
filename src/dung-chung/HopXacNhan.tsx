import { useEffect, useRef } from "react";
import { laTrenCung } from "./laTrenCung";
import { NutVeTrangChu, useVeTrangChu } from "./VeTrangChu";

interface Props {
  tieuDe: string;
  noiDung: string;
  nutDongY: string;
  khiDongY: () => void;
  khiHuy: () => void;
}

export function HopXacNhan({ tieuDe, noiDung, nutDongY, khiDongY, khiHuy }: Props) {
  const goc = useRef<HTMLDivElement>(null);
  useVeTrangChu(khiHuy);
  useEffect(() => {
    const f = (e: KeyboardEvent) => e.key === "Escape" && laTrenCung(goc.current) && khiHuy();
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  }, [khiHuy]);
  return (
    <div className="phu" onMouseDown={(e) => e.target === e.currentTarget && khiHuy()}>
      <div className="hop xac-nhan" role="alertdialog" aria-modal="true" aria-label={tieuDe} ref={goc}>
        <div className="hop-dau nho">
          <h2>{tieuDe}</h2>
          <NutVeTrangChu gon />
        </div>
        <p>{noiDung}</p>
        <div className="hai-nut">
          <button type="button" className="nut" onClick={khiHuy}>
            Hủy
          </button>
          <button type="button" className="nut chinh" autoFocus onClick={khiDongY}>
            {nutDongY}
          </button>
        </div>
      </div>
    </div>
  );
}
