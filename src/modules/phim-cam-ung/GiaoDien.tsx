import { useState } from "react";
import { OBieuTuong, BieuTuong } from "../../dung-chung/BieuTuong";
import { HopThoai } from "../../dung-chung/HopThoai";
import { ThongBao } from "../../dung-chung/ThongBao";
import { datPhim, type TrangThai } from "../../dung-chung/tauri";
import { useDangDoi } from "../../dung-chung/useDangDoi";
import { hanhDongCua } from "./xuLy";

export function PhimCamUng({ tt }: { tt: TrangThai }) {
  const [mo, setMo] = useState(false);
  const { cho, bao, xoaBao, doi } = useDangDoi<number>((k) => hanhDongCua(tt.phim, Number(k)), tt.ketNoi === "da-ket-noi");
  const phim = tt.khaNang?.phim;
  if (!phim) return null;

  return (
    <>
      <button type="button" className="dong" onClick={() => setMo(true)}>
        <OBieuTuong ten="tay" mau="pink" />
        <div className="dong-chu">
          <div className="dong-tieu-de">Phím cảm ứng</div>
          <div className="dong-phu">Chọn việc cho từng kiểu chạm.</div>
        </div>
        <span className="mui">
          <BieuTuong ten="mui" />
        </span>
      </button>
      {mo && (
        <HopThoai tieuDe="Phím cảm ứng" khiDong={() => setMo(false)}>
          <div className="the nhom">
            {phim.cuChi.map((c) => {
              const hien = hanhDongCua(tt.phim, c.id);
              const dangDoi = String(c.id) in cho;
              return (
                <div className="dong" key={c.id}>
                  <div className="dong-chu">
                    <div className="dong-tieu-de">{c.ten}</div>
                    {dangDoi && <div className="dong-phu">Đang đổi…</div>}
                  </div>
                  <select
                    className="chon"
                    aria-label={c.ten}
                    disabled={dangDoi || hien === null}
                    value={dangDoi ? cho[String(c.id)] : (hien ?? 0)}
                    onChange={(e) => {
                      const h = Number(e.target.value);
                      doi(String(c.id), h, () => datPhim(c.id, h));
                    }}
                  >
                    {phim.hanhDong.map((h) => (
                      <option key={h.id} value={h.id}>
                        {h.ten}
                      </option>
                    ))}
                    {hien !== null && !phim.hanhDong.some((h) => h.id === hien) && <option value={hien}>Khác ({hien})</option>}
                  </select>
                </div>
              );
            })}
          </div>
        </HopThoai>
      )}
      <ThongBao noiDung={bao} khiDong={xoaBao} />
    </>
  );
}
