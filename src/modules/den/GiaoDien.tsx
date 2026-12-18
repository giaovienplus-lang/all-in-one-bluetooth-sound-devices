import { useState, type CSSProperties } from "react";
import { CongTac } from "../../dung-chung/CongTac";
import { DauThe } from "../../dung-chung/DauThe";
import { ThongBao } from "../../dung-chung/ThongBao";
import { datDenBat, datDenDoSang, datDenHieuUng, type TrangThai } from "../../dung-chung/tauri";
import { useDangDoi } from "../../dung-chung/useDangDoi";

const BAO_HET_HAN = "Loa chưa xác nhận thay đổi. Thử lại, hoặc bấm Kết nối lại.";

/** Thẻ đèn của loa (Soundcore Boom 3i): bật/tắt, độ sáng, hiệu ứng. Chỉ hiện khi loa có đèn điều khiển được. */
export function Den({ tt }: { tt: TrangThai }) {
  const kn = tt.khaNang?.den;
  const den = tt.den;
  const { cho, bao, xoaBao, doi } = useDangDoi<number>(
    (k) => (k === "bat" ? (den?.bat ? 1 : 0) : k === "sang" ? den?.doSang : den?.hieuUng),
    tt.ketNoi === "da-ket-noi",
    BAO_HET_HAN,
  );
  // độ sáng đang kéo: chỉ gửi khi thả tay, để không dồn lệnh vào loa
  const [keo, setKeo] = useState<number | null>(null);
  if (!kn || !den) return null;

  const bat = "bat" in cho ? cho["bat"] === 1 : den.bat;
  const sang = keo ?? ("sang" in cho ? cho["sang"] : den.doSang);
  const hieuUng = "hieu" in cho ? cho["hieu"] : den.hieuUng;
  const dangDoi = Object.keys(cho).length > 0;
  const guiSang = () => {
    if (keo === null) return;
    const v = keo;
    setKeo(null);
    if (v !== den.doSang) doi("sang", v, () => datDenDoSang(v));
  };

  return (
    <>
      <section className="the the-am" aria-label="Đèn loa">
        <DauThe bieuTuong="matTroi" ten="Đèn loa" phu={dangDoi ? "Đang đổi…" : ""} />
        <div className="dong">
          <div className="dong-chu">
            <div className="dong-tieu-de">Bật đèn</div>
          </div>
          <CongTac nhan="Bật đèn" bat={bat} cho={"bat" in cho} khiDoi={(b) => doi("bat", b ? 1 : 0, () => datDenBat(b))} />
        </div>
        <div className="al-hang" style={{ opacity: bat ? 1 : 0.5 }}>
          <input
            type="range"
            min={0}
            max={100}
            value={sang}
            disabled={!bat}
            aria-label="Độ sáng đèn"
            style={{ "--pt": `${sang}%` } as CSSProperties}
            onChange={(e) => setKeo(Number(e.target.value))}
            onPointerUp={guiSang}
            onKeyUp={guiSang}
            onBlur={guiSang}
          />
          <span className="al-so">{sang}%</span>
        </div>
        <select
          className="chon rong"
          aria-label="Hiệu ứng đèn"
          value={hieuUng ?? ""}
          disabled={!bat || "hieu" in cho}
          onChange={(e) => {
            const v = Number(e.target.value);
            doi("hieu", v, () => datDenHieuUng(v));
          }}
        >
          {hieuUng === null && (
            <option value="" disabled>
              Chưa rõ
            </option>
          )}
          {kn.hieuUng.map((h) => (
            <option key={h.id} value={h.id}>
              {h.ten}
            </option>
          ))}
        </select>
      </section>
      <ThongBao noiDung={bao} khiDong={xoaBao} />
    </>
  );
}
