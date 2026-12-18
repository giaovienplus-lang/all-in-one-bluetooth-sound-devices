import { useCallback, useEffect, useRef, useState } from "react";
import { chuLoi } from "./tauri";

const HAN_MS = 6000;

/**
 * Giữ trạng thái "đang đổi" cho từng khóa cho tới khi giá trị đọc lại từ tai nghe khớp giá trị muốn đặt.
 * Hết hạn mà chưa khớp thì báo lỗi.
 */
export function useDangDoi<T extends string | number | boolean>(
  doc: (khoa: string) => T | null | undefined,
  dangNoi: boolean,
  baoHetHan = "Tai nghe chưa xác nhận thay đổi. Thử lại, hoặc đóng mở hộp tai nghe rồi bấm Kết nối lại.",
) {
  const [cho, setCho] = useState<Record<string, T>>({});
  const [bao, setBao] = useState<string | null>(null);
  const han = useRef<Record<string, number>>({});

  const bo = useCallback((khoa: string) => {
    window.clearTimeout(han.current[khoa]);
    delete han.current[khoa];
    setCho((c) => {
      if (!(khoa in c)) return c;
      const n = { ...c };
      delete n[khoa];
      return n;
    });
  }, []);

  useEffect(() => {
    for (const k of Object.keys(cho)) if (!dangNoi || doc(k) === cho[k]) bo(k);
  });

  useEffect(() => () => Object.values(han.current).forEach((h) => window.clearTimeout(h)), []);

  const doi = useCallback(
    async (khoa: string, muon: T, gui: () => Promise<void>) => {
      setBao(null);
      setCho((c) => ({ ...c, [khoa]: muon }));
      window.clearTimeout(han.current[khoa]);
      han.current[khoa] = window.setTimeout(() => {
        bo(khoa);
        setBao(baoHetHan);
      }, HAN_MS);
      try {
        await gui();
      } catch (e) {
        bo(khoa);
        setBao(chuLoi(e));
      }
    },
    [bo, baoHetHan],
  );

  return { cho, bao, xoaBao: () => setBao(null), doi };
}
