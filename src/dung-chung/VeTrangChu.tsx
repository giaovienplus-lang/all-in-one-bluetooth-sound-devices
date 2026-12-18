import { useEffect } from "react";
import { BieuTuong } from "./BieuTuong";

const SU_KIEN = "ve-trang-chu";

/** Đóng mọi hộp thoại đang mở (kể cả hộp chồng lên nhau) và cuộn màn chính lên đầu. */
export function veTrangChu() {
  window.dispatchEvent(new Event(SU_KIEN));
  window.scrollTo({ top: 0, behavior: "smooth" });
}

/** Hộp thoại nào cũng gọi: bấm "Trang chủ" ở bất kỳ hộp nào thì hộp này đóng theo. */
export function useVeTrangChu(dong: () => void) {
  useEffect(() => {
    window.addEventListener(SU_KIEN, dong);
    return () => window.removeEventListener(SU_KIEN, dong);
  }, [dong]);
}

/** Nút về trang chủ; `gon`: chỉ hình ngôi nhà (dùng trong hộp nhỏ). */
export function NutVeTrangChu({ gon }: { gon?: boolean }) {
  return (
    <button type="button" className={gon ? "nut-vuong nut-nha-gon" : "nut nut-nha"} aria-label="Về trang chủ" title="Về trang chủ" onClick={veTrangChu}>
      <BieuTuong ten="nha" size={18} />
      {!gon && "Trang chủ"}
    </button>
  );
}
