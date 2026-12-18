import { useState } from "react";
import { chuLoi, noiThietBi, type TrangThai } from "../../dung-chung/tauri";
import { HinhThietBi } from "./HinhThietBi";
import { lucTruoc } from "./xuLy";

/** 5 thiết bị đã ghép, dùng gần đây, đang chưa nối: mỗi cái một nút Kết nối (như nút Kết nối trong Cài đặt Windows). */
export function KetNoiGanDay({ tt, baoLoi }: { tt: TrangThai; baoLoi: (s: string) => void }) {
  const [dang, setDang] = useState<string | null>(null);
  const ds = tt.thietBi.filter((t) => !t.dangNoi).slice(0, 5);

  if (ds.length === 0) return null;
  return (
    <section className="gan-day">
      <h3 className="nhom-ten">Thiết bị dùng gần đây</h3>
      <div className="the nhom">
        {ds.map((t) => (
          <div className="gd-hang" key={t.diaChi}>
            <HinhThietBi laLoa={t.laLoa} size={40} />
            <span className="tb-chu">
              <span className="tb-ten">{t.ten}</span>
              <span className="tb-phu">{lucTruoc(t.lanDung)}</span>
            </span>
            <button
              type="button"
              className="nut gd-nut"
              disabled={dang !== null}
              aria-busy={dang === t.diaChi}
              onClick={() => {
                setDang(t.diaChi);
                // app tự chờ tới khi thiết bị có âm thanh (tối đa 30 giây) rồi mới trả lời
                noiThietBi(t.diaChi).then(
                  () => setDang(null),
                  (e) => {
                    setDang(null);
                    baoLoi(chuLoi(e));
                  },
                );
              }}
            >
              {dang === t.diaChi ? "Đang nối…" : "Kết nối"}
            </button>
          </div>
        ))}
      </div>
    </section>
  );
}
