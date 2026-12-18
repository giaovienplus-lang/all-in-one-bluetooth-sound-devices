import { useEffect, useState } from "react";
import { langNghe, layTrangThai, type TrangThai } from "./tauri";

export function useTrangThai(): TrangThai | null {
  const [tt, setTt] = useState<TrangThai | null>(null);
  useEffect(() => {
    let huy = false;
    let bo: (() => void) | undefined;
    langNghe(setTt).then((f) => (huy ? f() : (bo = f)));
    layTrangThai().then((t) => !huy && setTt(t)).catch(() => {});
    return () => {
      huy = true;
      bo?.();
    };
  }, []);
  return tt;
}
