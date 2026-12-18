import { useState } from "react";
import { datCheDo, type CongTacNang, type KhoaCheDo, type TrangThai } from "../../dung-chung/tauri";
import { useDangDoi } from "../../dung-chung/useDangDoi";

/** Công tắc dùng hằng ngày, hiện ở màn chính cùng tên ngắn; còn lại nằm trong "Cài đặt khác". */
export const NHANH: Partial<Record<KhoaCheDo, string>> = {
  choi_game: "Chơi game",
  am_thanh_vom: "Âm vòm",
  khoa_cam_ung: "Khóa chạm",
  bass_up: "BassUp",
};

/** Một nơi giữ trạng thái chờ và hộp xác nhận cho mọi công tắc, dù hiện ở màn chính hay trong "Cài đặt khác". */
export function useCheDo(tt: TrangThai) {
  const { cho, bao, xoaBao, doi } = useDangDoi<boolean>(
    (k) => tt.cheDo[k as KhoaCheDo],
    tt.ketNoi === "da-ket-noi",
  );
  const [hoi, setHoi] = useState<{ muc: CongTacNang; bat: boolean } | null>(null);
  const cacMuc = tt.khaNang?.congTac ?? [];
  const chiDoc = tt.khaNang?.chiDoc ?? false;

  const doiNgay = (m: CongTacNang, bat: boolean) => doi(m.khoa, bat, () => datCheDo(m.khoa, bat));
  return {
    chiDoc,
    nhanh: cacMuc.filter((m) => m.khoa in NHANH),
    khac: cacMuc.filter((m) => !(m.khoa in NHANH)),
    dangDoi: (m: CongTacNang) => m.khoa in cho,
    giaTri: (m: CongTacNang) => (m.khoa in cho ? cho[m.khoa] : tt.cheDo[m.khoa]),
    bam: (m: CongTacNang, bat: boolean) => (m.canhBao ? setHoi({ muc: m, bat }) : doiNgay(m, bat)),
    hoi,
    huyHoi: () => setHoi(null),
    dongY: () => {
      if (hoi) doiNgay(hoi.muc, hoi.bat);
      setHoi(null);
    },
    bao,
    xoaBao,
  };
}

export type CheDoDieuKhien = ReturnType<typeof useCheDo>;
