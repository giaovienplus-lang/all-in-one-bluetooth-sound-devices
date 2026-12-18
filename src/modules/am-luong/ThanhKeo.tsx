import { useEffect, useRef, useState, type CSSProperties } from "react";
import { BieuTuong } from "../../dung-chung/BieuTuong";
import { chuLoi } from "../../dung-chung/tauri";
import type { Chinh } from "./duLieu";

type Props = {
  nhan: string;
  muc: number;
  tatTieng: boolean;
  chinh: (c: Chinh) => Promise<void>;
  khiXong: () => void;
  khiLoi: (s: string) => void;
};

/** Nút tắt tiếng + thanh kéo 0–100%. Kéo nhanh thì chỉ gửi lần lượt giá trị mới nhất, không để lệnh cũ tới sau đè lệnh mới. */
export function ThanhKeo({ nhan, muc, tatTieng, chinh, khiXong, khiLoi }: Props) {
  // giá trị đang kéo; giữ tới khi số đọc lại từ Windows khớp, để thanh không nhảy về số cũ
  const [keo, setKeo] = useState<number | null>(null);
  const dangKeo = useRef(false);
  const dangGui = useRef(false);
  const cho = useRef<Chinh | null>(null);
  const moiNhat = useRef({ chinh, khiXong, khiLoi });
  moiNhat.current = { chinh, khiXong, khiLoi };

  useEffect(() => {
    if (keo === null || dangKeo.current) return;
    if (muc === keo) return setKeo(null);
    const h = window.setTimeout(() => setKeo(null), 2500);
    return () => window.clearTimeout(h);
  }, [muc, keo]);

  const gui = async (c: Chinh) => {
    cho.current = c;
    if (dangGui.current) return;
    dangGui.current = true;
    while (cho.current) {
      const x = cho.current;
      cho.current = null;
      try {
        await moiNhat.current.chinh(x);
      } catch (e) {
        moiNhat.current.khiLoi(chuLoi(e));
      }
    }
    dangGui.current = false;
    moiNhat.current.khiXong();
  };

  const gia = keo ?? muc;
  const tat = tatTieng || gia === 0;
  return (
    <div className={`al-hang${tatTieng ? " tat" : ""}`}>
      <button
        type="button"
        className="al-tat"
        aria-pressed={tatTieng}
        aria-label={tatTieng ? `Bật tiếng ${nhan}` : `Tắt tiếng ${nhan}`}
        title={tatTieng ? "Bật tiếng" : "Tắt tiếng"}
        onClick={() => gui({ tatTieng: !tatTieng })}
      >
        <BieuTuong ten={tat ? "loaTat" : "loa"} size={20} />
      </button>
      <input
        type="range"
        min={0}
        max={100}
        value={gia}
        aria-label={`Âm lượng ${nhan}`}
        style={{ "--pt": `${gia}%` } as CSSProperties}
        onPointerDown={() => (dangKeo.current = true)}
        onPointerUp={() => (dangKeo.current = false)}
        onChange={(e) => {
          const v = Number(e.target.value);
          setKeo(v);
          // kéo lên khi đang tắt tiếng thì bật tiếng luôn, như Windows
          gui(tatTieng ? { muc: v, tatTieng: false } : { muc: v });
        }}
      />
      <span className="al-so">{gia}%</span>
    </div>
  );
}
