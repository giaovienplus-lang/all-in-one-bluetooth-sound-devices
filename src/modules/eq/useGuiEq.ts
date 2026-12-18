import { useEffect, useRef, useState } from "react";
import { chuLoi, datEqTuyChinh, type TrangThai } from "../../dung-chung/tauri";
import { gionganNhau, type Cong } from "./xuLy";

const HAN_GUI_MS = 10000;

/** Gửi EQ tự chỉnh và chờ tới khi đường cong đã lưu khớp điều vừa gửi. */
export function useGuiEq(tt: TrangThai): GuiEq {
  const [dangGui, setDangGui] = useState<Cong | null>(null);
  const [loi, setLoi] = useState<string | null>(null);
  const han = useRef<number>(0);

  useEffect(() => {
    if (dangGui && gionganNhau(tt.eqDaLuu, dangGui)) {
      window.clearTimeout(han.current);
      setDangGui(null);
    }
  }, [tt.eqDaLuu, dangGui]);
  useEffect(() => () => window.clearTimeout(han.current), []);

  const gui = async (c: Cong) => {
    setLoi(null);
    setDangGui(c);
    window.clearTimeout(han.current);
    han.current = window.setTimeout(() => {
      setDangGui(null);
      setLoi("Tai nghe chưa nhận được EQ. Kiểm tra kết nối rồi thử lại.");
    }, HAN_GUI_MS);
    try {
      await (c.preset ? datEqTuyChinh(c.preset, null) : datEqTuyChinh(null, c.gains));
    } catch (e) {
      window.clearTimeout(han.current);
      setDangGui(null);
      setLoi(chuLoi(e));
    }
  };

  return { ban: dangGui !== null || tt.eqDangGui, loi, xoaLoi: () => setLoi(null), gui };
}

/** Cách gửi EQ tự chỉnh xuống tai nghe và chờ tai nghe nhận. */
export interface GuiEq {
  ban: boolean;
  loi: string | null;
  xoaLoi: () => void;
  gui: (c: Cong) => void | Promise<void>;
}
