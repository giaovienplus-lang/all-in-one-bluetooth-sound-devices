import { LogicalPosition, LogicalSize, getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect } from "react";

const RONG_TOI_THIEU = 380;
/** Chừa mép dưới màn hình (không đè thanh tác vụ). */
const CHUA_MEP = 8;

/**
 * Cửa sổ luôn thấy hết nội dung tới chân trang: đo chiều cao tự nhiên của trang, đặt làm chiều cao tối thiểu
 * (kéo nhỏ tới đó thì dừng); nội dung dài thêm mà cửa sổ đang thấp hơn thì kéo cửa sổ cao lên.
 * Nội dung cao hơn cả màn hình thì giới hạn bằng màn hình, phần dư cuộn được.
 */
export function useVuaNoiDung() {
  useEffect(() => {
    const cuaSo = getCurrentWindow();
    let khung = 0;
    let daDat = 0;
    const tinh = () => {
      cancelAnimationFrame(khung);
      khung = requestAnimationFrame(() => {
        const app = document.querySelector<HTMLElement>(".app");
        if (!app) return;
        // .app tự giãn bằng cửa sổ (để chân trang nằm đáy): bỏ giãn tạm thời để đo chiều cao thật
        const giu = app.style.minHeight;
        app.style.minHeight = "0";
        const can = Math.ceil(app.getBoundingClientRect().bottom + window.scrollY);
        app.style.minHeight = giu;
        const cao = Math.min(can, screen.availHeight - CHUA_MEP);
        if (cao === daDat) return;
        daDat = cao;
        cuaSo.setMinSize(new LogicalSize(RONG_TOI_THIEU, cao)).catch(() => {});
        if (window.innerHeight >= cao) return;
        cuaSo.setSize(new LogicalSize(window.innerWidth, cao)).catch(() => {});
        // cao lên mà lòi xuống dưới màn hình thì đẩy cửa sổ lên
        const day = (screen as Screen & { availTop?: number }).availTop ?? 0;
        if (window.screenY + cao > day + screen.availHeight - CHUA_MEP) {
          cuaSo.setPosition(new LogicalPosition(window.screenX, Math.max(day, day + screen.availHeight - CHUA_MEP - cao))).catch(() => {});
        }
      });
    };
    const nhin = new MutationObserver(tinh);
    nhin.observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["class"] });
    window.addEventListener("resize", tinh);
    document.fonts?.ready.then(tinh);
    tinh();
    return () => {
      cancelAnimationFrame(khung);
      nhin.disconnect();
      window.removeEventListener("resize", tinh);
    };
  }, []);
}
