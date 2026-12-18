import type { TenBieuTuong } from "../../dung-chung/BieuTuong";
import { DauThe } from "../../dung-chung/DauThe";
import { OChon } from "../../dung-chung/OChon";
import { ThongBao } from "../../dung-chung/ThongBao";
import { datChongOn, datMucChongOn, type TrangThai } from "../../dung-chung/tauri";
import { useDangDoi } from "../../dung-chung/useDangDoi";

const bieuTuongCua = (ten: string): TenBieuTuong => (ten.includes("Tắt") ? "tatAm" : ten.includes("Xuyên") ? "xuyenAm" : "songAm");

/** Thẻ chọn chế độ chống ồn / xuyên âm, kèm hàng chọn mức của chế độ đang bật; chỉ hiện khi tai nghe có chế độ này. */
export function ChongOn({ tt }: { tt: TrangThai }) {
  const mucCua = (cheDo: number) => tt.mucChongOn.find(([c]) => c === cheDo)?.[1] ?? null;
  const { cho, bao, xoaBao, doi } = useDangDoi<number>(
    (khoa) => (khoa === "chong_on" ? tt.chongOn : mucCua(Number(khoa.slice(4)))),
    tt.ketNoi === "da-ket-noi",
    "Tai nghe chưa đổi. Chống ồn chỉ chỉnh được khi đang đeo tai nghe: đeo ít nhất một bên rồi thử lại.",
  );
  const ds = tt.khaNang?.chongOn ?? [];
  if (ds.length === 0) return null;
  const dangDoi = "chong_on" in cho;
  const dangChon = dangDoi ? cho["chong_on"] : tt.chongOn;
  const muc = tt.khaNang?.mucChongOn.find((m) => m.cheDo === dangChon);
  const khoaMuc = muc ? `muc_${muc.cheDo}` : "";
  const mucChon = khoaMuc in cho ? cho[khoaMuc] : muc ? mucCua(muc.cheDo) : null;

  return (
    <>
      <section className="the the-am" aria-label="Chống ồn">
        <DauThe bieuTuong="songAm" ten="Chống ồn" phu={dangDoi || khoaMuc in cho ? "Đang đổi…" : ""} />
        <div className="luoi-o ba-cot" role="group" aria-label="Chế độ chống ồn">
          {ds.map((m) => (
            <OChon
              key={m.id}
              bieuTuong={bieuTuongCua(m.ten)}
              nhan={m.ten}
              chon={dangChon === m.id}
              tat={dangDoi || tt.chongOn === null}
              khiBam={() => doi("chong_on", m.id, () => datChongOn(m.id))}
            />
          ))}
        </div>
        {muc && !dangDoi && (
          <div className="muc-hang">
            <span className="muc-ten">{muc.ten}</span>
            <div className="phan-doan" role="radiogroup" aria-label={muc.ten}>
              {muc.ds.map((m) => (
                <button
                  key={m.id}
                  type="button"
                  role="radio"
                  aria-checked={mucChon === m.id}
                  disabled={khoaMuc in cho || mucChon === null}
                  onClick={() => mucChon !== m.id && doi(khoaMuc, m.id, () => datMucChongOn(muc.cheDo, m.id))}
                >
                  {m.ten}
                </button>
              ))}
            </div>
          </div>
        )}
      </section>
      <ThongBao noiDung={bao} khiDong={xoaBao} />
    </>
  );
}
