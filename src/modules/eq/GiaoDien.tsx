import { useEffect, useRef, useState, type ReactNode } from "react";
import { BieuTuong, type TenBieuTuong } from "../../dung-chung/BieuTuong";
import { DauThe } from "../../dung-chung/DauThe";
import { HopThoai } from "../../dung-chung/HopThoai";
import { HopXacNhan } from "../../dung-chung/HopXacNhan";
import { laTrenCung } from "../../dung-chung/laTrenCung";
import { OChon } from "../../dung-chung/OChon";
import { ThongBao } from "../../dung-chung/ThongBao";
import { NutVeTrangChu, useVeTrangChu } from "../../dung-chung/VeTrangChu";
import { datEqPreset, type BandEq, type EqDaLuu, type KieuEq, type PresetEq, type TrangThai } from "../../dung-chung/tauri";
import { useDangDoi } from "../../dung-chung/useDangDoi";
import { DAI_TEN_TOI_DA, TIEN_TO, useKieuRieng, type KieuRiengDieuKhien } from "./duLieu";
import { useGuiEq, type GuiEq } from "./useGuiEq";
import { GOC, chuDb, chuHz, chuyenDai, congTuLuu, docMa, duongCong, gioiHan, maChiaSe, type Cong } from "./xuLy";

const TOI_DA_O = 6;

const BIEU_TUONG_KIEU: Record<string, TenBieuTuong> = {
  "Tắt": "nguon",
  "Tăng âm trầm": "tram",
  "Êm dịu": "emDiu",
  "Sôi động": "boi",
  "Trong trẻo": "laLanh",
  "Tăng âm cao": "song",
};

/** Kiểu âm hiện thành ô nhanh: mã preset thật, tên ngắn, biểu tượng. */
const O_NHANH: { ma: string; ten: string; bieuTuong: TenBieuTuong }[] = [
  { ma: "Classic", ten: "Âm gốc", bieuTuong: "nhac" },
  { ma: "Bass boost", ten: "Tăng trầm", bieuTuong: "tram" },
  { ma: "Treble enhancement", ten: "Tăng cao", bieuTuong: "song" },
  { ma: "Book Whisper", ten: "Sách nói", bieuTuong: "mic" },
];

type TuyChinh = Extract<KieuEq, { loai: "tuy-chinh" }>;

/** Một nguồn EQ tự chỉnh: các dải tần, đường cong đang dùng, cách gửi, các kiểu riêng đã lưu. */
interface NguonEq {
  eq: TuyChinh;
  daLuu: EqDaLuu | null;
  g: GuiEq;
  kr: KieuRiengDieuKhien;
}

/** Thẻ "Âm thanh" của tai nghe đang điều khiển: chọn kiểu âm có sẵn; SoundPEATS có thêm nút tự chỉnh từng dải tần. */
export function Eq({ tt }: { tt: TrangThai }) {
  const eq = tt.khaNang?.eq;
  if (!eq || eq.loai === "khong") return null;
  return eq.loai === "preset" ? <EqPreset tt={tt} ds={eq.ds} /> : <EqTaiNghe key={tt.diaChi ?? ""} tt={tt} eq={eq} />;
}

/** EQ chọn kiểu có sẵn (Galaxy Buds Pro): chạm là đổi. */
function EqPreset({ tt, ds }: { tt: TrangThai; ds: Extract<KieuEq, { loai: "preset" }>["ds"] }) {
  const { cho, bao, xoaBao, doi } = useDangDoi<number>(() => tt.eqPreset, tt.ketNoi === "da-ket-noi");
  const dangDoi = "eq" in cho;
  const dangChon = dangDoi ? cho["eq"] : tt.eqPreset;
  const khoa = dangDoi || tt.eqPreset === null;
  const chon = (id: number) => doi("eq", id, () => datEqPreset(id));
  return (
    <>
      <section className="the the-am" aria-label="Âm thanh">
        <DauThe bieuTuong="nhac" ten="Âm thanh" phu={dangDoi ? "Đang đổi…" : ""} />
        {ds.length <= TOI_DA_O ? (
          <div className="luoi-o ba-cot" role="group" aria-label="Kiểu âm">
            {ds.map((p) => (
              <OChon
                key={p.id}
                bieuTuong={BIEU_TUONG_KIEU[p.ten] ?? "song"}
                nhan={p.ten}
                chon={dangChon === p.id}
                tat={khoa}
                khiBam={() => chon(p.id)}
              />
            ))}
          </div>
        ) : (
          <select className="chon rong" aria-label="Kiểu âm" value={dangChon ?? ""} disabled={khoa} onChange={(e) => chon(Number(e.target.value))}>
            {dangChon === null && <option value="" disabled>Chưa rõ</option>}
            {ds.map((p) => (
              <option key={p.id} value={p.id}>
                {p.ten}
              </option>
            ))}
          </select>
        )}
      </section>
      <ThongBao noiDung={bao} khiDong={xoaBao} />
    </>
  );
}

/** EQ tự chỉnh 8 dải của SoundPEATS, gửi qua kênh Bluetooth. */
function EqTaiNghe({ tt, eq }: { tt: TrangThai; eq: TuyChinh }) {
  const g = useGuiEq(tt);
  const kr = useKieuRieng(tt.diaChi);
  return <TheEq n={{ eq, daLuu: tt.eqDaLuu, g, kr }} />;
}

/** Các lựa chọn trong ô chọn kiểu âm: kiểu có sẵn, rồi nhóm "Kiểu của tôi" nếu đã lưu. */
function CacKieu({ preset, kr }: { preset: PresetEq[]; kr: KieuRiengDieuKhien }) {
  return (
    <>
      {preset.map((p) => (
        <option key={p.ma} value={p.ma}>
          {p.ten}
        </option>
      ))}
      {kr.ds.length > 0 && (
        <optgroup label="Kiểu của tôi">
          {kr.ds.map((k) => (
            <option key={k.ten} value={TIEN_TO + k.ten}>
              {k.ten}
            </option>
          ))}
        </optgroup>
      )}
    </>
  );
}

/** Thẻ EQ tự chỉnh: chọn kiểu ngay trên thẻ, hoặc mở hộp thoại kéo từng cột tần số và lưu thành kiểu riêng. */
function TheEq({ n }: { n: NguonEq }) {
  const [mo, setMo] = useState(false);
  const { eq, daLuu, g, kr } = n;
  const { preset, min, max } = eq;
  const rieng = daLuu?.preset ? undefined : kr.timTheoCong(daLuu?.gains);
  const hien = daLuu?.preset ?? (rieng ? TIEN_TO + rieng.ten : daLuu ? "" : GOC);
  const gui = (ma: string) => {
    const k = kr.ds.find((x) => TIEN_TO + x.ten === ma);
    if (k) return g.gui({ preset: null, gains: k.gains.map((v) => gioiHan(v, min, max)) });
    const p = preset.find((x) => x.ma === ma);
    if (p) g.gui({ preset: ma, gains: p.gains.map((v) => gioiHan(v, min, max)) });
  };
  const nhanh = O_NHANH.filter((o) => preset.some((p) => p.ma === o.ma));
  return (
    <>
      <section className="the the-am" aria-label="Âm thanh">
        <DauThe bieuTuong="nhac" ten="Âm thanh" phu={g.ban ? "Đang áp dụng…" : ""} />
        <div className="eq-hang-chon">
          <select className="chon" aria-label="Kiểu âm" value={hien} disabled={g.ban} onChange={(e) => gui(e.target.value)}>
            {hien === "" && <option value="" disabled>Tùy chỉnh</option>}
            <CacKieu preset={preset} kr={kr} />
          </select>
          <button type="button" className="nut co-icon" onClick={() => setMo(true)}>
            <BieuTuong ten="truot" size={20} />
            Tự chỉnh
          </button>
        </div>
        <div className="luoi-o bon-cot" role="group" aria-label="Kiểu âm nhanh">
          {nhanh.map((o) => (
            <OChon key={o.ma} bieuTuong={o.bieuTuong} nhan={o.ten} chon={hien === o.ma} tat={g.ban} khiBam={() => gui(o.ma)} />
          ))}
        </div>
      </section>
      {mo && <HopTuChinh n={n} khiDong={() => setMo(false)} />}
      <ThongBao noiDung={g.loi} khiDong={g.xoaLoi} />
    </>
  );
}

/**
 * Bảng EQ cột dọc như bàn trộn âm: mỗi dải một cần gạt (kéo, phím mũi tên, bấm đúp để về 0),
 * số dB ở đầu cột, tần số ở chân cột, đường cong nối các mức vẽ phía sau.
 */
function BangEq({ bands, min, max, gains, tat, doi }: { bands: BandEq[]; min: number; max: number; gains: number[]; tat: boolean; doi: (i: number, v: number) => void }) {
  const n = bands.length;
  const duong = duongCong(gains, max);
  // vị trí theo chiều dọc của một mức: 0 ở trên cùng (+max), 1 ở dưới cùng (min)
  const tiLe = (g: number) => (max - g) / (max - min);
  const thang = [max, Math.round(max / 2), 0, Math.round(min / 2), min].filter((g, i, a) => a.indexOf(g) === i);
  return (
    <div className="eq-bang">
      <div className="eq-thang" aria-hidden="true">
        {thang.map((g) => (
          <span key={g} style={{ top: `calc(var(--eq-so) + var(--eq-num) / 2 + (var(--eq-dai) - var(--eq-num)) * ${tiLe(g)})` }}>
            {g > 0 ? `+${g}` : g}
          </span>
        ))}
        <span className="eq-don-vi">Hz</span>
      </div>
      <div className="eq-cac-cot" style={{ gridTemplateColumns: `repeat(${n}, minmax(0, 1fr))` }}>
        <svg className="eq-duong" viewBox={`0 0 ${n} ${max - min}`} preserveAspectRatio="none" aria-hidden="true">
          {thang.map((g) => (
            <line key={g} className={g === 0 ? "eq-moc0" : "eq-moc"} x1="0" x2={n} y1={max - g} y2={max - g} />
          ))}
          <path className="eq-vung" d={`${duong} L ${n - 0.5} ${max} L 0.5 ${max} Z`} />
          <path className="eq-net" d={duong} />
        </svg>
        {bands.map((b, i) => {
          const g = gains[i] ?? 0;
          return (
            <label className="eq-cot" key={b.hz} title="Bấm đúp để về 0 dB" onDoubleClick={() => !tat && doi(i, 0)}>
              <b className={`eq-so${g > 0 ? " duong" : g < 0 ? " am" : ""}`}>{g > 0 ? `+${g}` : g}</b>
              <input
                type="range"
                min={min}
                max={max}
                step={1}
                value={g}
                disabled={tat}
                aria-label={`Dải ${b.nhan}`}
                aria-valuetext={chuDb(g)}
                onChange={(e) => doi(i, Number(e.target.value))}
              />
              <span className="eq-hz">{chuHz(b.hz)}</span>
            </label>
          );
        })}
      </div>
    </div>
  );
}

function HopTuChinh({ n, khiDong }: { n: NguonEq; khiDong: () => void }) {
  const { eq, daLuu, g, kr } = n;
  const { bands, min, max, preset } = eq;
  const [cong, setCong] = useState<Cong>(() => congTuLuu(daLuu, preset, min, max));
  const [ten, setTen] = useState<string | null>(null);
  const [hoiGhiDe, setHoiGhiDe] = useState(false);
  const [hoiXoa, setHoiXoa] = useState<string | null>(null);
  const [vuaLuu, setVuaLuu] = useState<string | null>(null);
  // mã chia sẻ đang xem / nội dung đang dán để nhập
  const [ma, setMa] = useState<string | null>(null);
  const [daChep, setDaChep] = useState(false);
  const [nhap, setNhap] = useState<string | null>(null);
  const { ban } = g;
  const hz = bands.map((b) => b.hz);
  const rieng = cong.preset ? undefined : kr.timTheoCong(cong.gains);
  const giaTri = cong.preset ?? (rieng ? TIEN_TO + rieng.ten : "");
  const tenGon = (ten ?? "").trim();

  const chonKieu = (ma: string) => {
    setVuaLuu(null);
    const k = kr.ds.find((x) => TIEN_TO + x.ten === ma);
    if (k) return setCong({ preset: null, gains: k.gains.map((v) => gioiHan(v, min, max)) });
    const p = preset.find((x) => x.ma === ma);
    if (p) setCong({ preset: ma, gains: p.gains.map((v) => gioiHan(v, min, max)) });
  };
  const doiDai = (i: number, v: number) => {
    const moi = [...cong.gains];
    moi[i] = v;
    setVuaLuu(null);
    setCong({ preset: null, gains: moi });
  };
  const veGoc = () => {
    const p = preset.find((x) => x.ma === GOC);
    const c = { preset: GOC, gains: (p?.gains ?? []).map((v) => gioiHan(v, min, max)) };
    setCong(c);
    g.gui(c);
  };
  const luu = () => {
    kr.luu({ ten: tenGon, gains: cong.gains });
    setCong({ preset: null, gains: cong.gains });
    setTen(null);
    setHoiGhiDe(false);
    setVuaLuu(tenGon);
    g.gui({ preset: null, gains: cong.gains });
  };
  const chiaSe = () => {
    const ten = rieng?.ten ?? preset.find((p) => p.ma === cong.preset)?.ten ?? "Kiểu của tôi";
    setDaChep(false);
    setMa(maChiaSe(ten, hz, cong.gains));
  };
  const kqNhap = nhap?.trim() ? docMa(nhap) : null;
  const luuNhap = () => {
    if (!kqNhap || typeof kqNhap === "string") return;
    // trùng tên kiểu đã có thì thêm số, không ghi đè kiểu của người dùng
    let ten = kqNhap.ten;
    for (let i = 2; kr.ds.some((k) => k.ten === ten); i++) ten = `${kqNhap.ten} (${i})`;
    const gains = chuyenDai(kqNhap, hz, min, max);
    kr.luu({ ten, gains });
    setCong({ preset: null, gains });
    setVuaLuu(ten);
    setNhap(null);
    g.gui({ preset: null, gains });
  };
  const bamLuu = () => {
    if (!tenGon) return;
    if (kr.ds.some((k) => k.ten === tenGon)) setHoiGhiDe(true);
    else luu();
  };

  return (
    <HopThoai tieuDe="Tự chỉnh âm" khiDong={khiDong}>
      <p className="phu-de">
        {ban ? "Đang áp dụng…" : vuaLuu ? `Đã lưu và áp dụng kiểu “${vuaLuu}”.` : "Chọn kiểu làm gốc rồi kéo từng cột. Bấm đúp một cột để về 0."}
      </p>
      <div className="eq-hang-chon dau-chon">
        <select className="chon rong" aria-label="Kiểu âm" value={giaTri} disabled={ban} onChange={(e) => chonKieu(e.target.value)}>
          {giaTri === "" && <option value="" disabled>Tùy chỉnh</option>}
          <CacKieu preset={preset} kr={kr} />
        </select>
        {rieng && (
          <button
            type="button"
            className="nut-vuong"
            aria-label={`Xóa kiểu ${rieng.ten}`}
            title="Xóa kiểu này"
            disabled={ban}
            onClick={() => setHoiXoa(rieng.ten)}
          >
            <BieuTuong ten="thungRac" size={20} />
          </button>
        )}
      </div>
      <BangEq bands={bands} min={min} max={max} gains={cong.gains} tat={ban} doi={doiDai} />
      <div className="eq-chia-se">
        <button type="button" className="nut" disabled={ban} onClick={chiaSe}>
          <BieuTuong ten="gui" size={16} />
          Chia sẻ kiểu này
        </button>
        <button type="button" className="nut" disabled={ban} onClick={() => setNhap("")}>
          <BieuTuong ten="nhap" size={16} />
          Nhập mã
        </button>
      </div>
      <div className="eq-nut ba">
        <button type="button" className="nut" disabled={ban} onClick={veGoc}>
          Về âm gốc
        </button>
        <button type="button" className="nut" disabled={ban} onClick={() => setTen(rieng?.ten ?? "")}>
          Lưu kiểu
        </button>
        <button type="button" className="nut chinh" disabled={ban} onClick={() => g.gui(cong)}>
          {ban ? "Đang áp dụng…" : "Áp dụng"}
        </button>
      </div>
      {ten !== null && !hoiGhiDe && <HopDatTen ten={ten} doiTen={setTen} khiHuy={() => setTen(null)} khiLuu={bamLuu} />}
      {hoiGhiDe && (
        <HopXacNhan
          tieuDe={`Ghi đè kiểu “${tenGon}”?`}
          noiDung="Đã có kiểu âm trùng tên. Lưu sẽ thay bằng các mức đang chỉnh."
          nutDongY="Ghi đè"
          khiHuy={() => setHoiGhiDe(false)}
          khiDongY={luu}
        />
      )}
      {ma !== null && (
        <HopNho tieuDe="Chia sẻ kiểu âm" khiHuy={() => setMa(null)}>
          <p>Gửi mã này cho bạn bè qua Zalo, Messenger… Người nhận mở Tự chỉnh, bấm Nhập mã rồi dán vào.</p>
          <textarea className="o-nhap rong o-ma" readOnly rows={3} value={ma} aria-label="Mã chia sẻ" onFocus={(e) => e.target.select()} />
          {daChep && (
            <p className="bc-bao" role="status">
              Đã chép mã.
            </p>
          )}
          <div className="hai-nut">
            <button type="button" className="nut" onClick={() => setMa(null)}>
              Đóng
            </button>
            <button
              type="button"
              className="nut chinh"
              onClick={() => navigator.clipboard.writeText(ma).then(() => setDaChep(true), () => setDaChep(false))}
            >
              Sao chép mã
            </button>
          </div>
        </HopNho>
      )}
      {nhap !== null && (
        <HopNho tieuDe="Nhập kiểu âm" khiHuy={() => setNhap(null)}>
          <p>Dán mã kiểu âm bạn nhận được (bắt đầu bằng “AIO-EQ v1 |”).</p>
          <textarea
            className="o-nhap rong o-ma"
            rows={3}
            autoFocus
            value={nhap}
            aria-label="Mã kiểu âm"
            placeholder="AIO-EQ v1 | Tên kiểu | 62:+3 125:+2 …"
            onChange={(e) => setNhap(e.target.value)}
          />
          {typeof kqNhap === "string" && <p className="bc-loi">{kqNhap}</p>}
          {kqNhap && typeof kqNhap !== "string" && (
            <p className="tb-goi-y">
              Kiểu “{kqNhap.ten}”, {kqNhap.hz.length} dải.
              {kqNhap.hz.length !== hz.length && ` App tự đổi sang ${hz.length} dải của thiết bị này.`}
            </p>
          )}
          <div className="hai-nut">
            <button type="button" className="nut" onClick={() => setNhap(null)}>
              Hủy
            </button>
            <button type="button" className="nut chinh" disabled={!kqNhap || typeof kqNhap === "string"} onClick={luuNhap}>
              Lưu và áp dụng
            </button>
          </div>
        </HopNho>
      )}
      {hoiXoa && (
        <HopXacNhan
          tieuDe={`Xóa kiểu “${hoiXoa}”?`}
          noiDung="Kiểu âm này sẽ bị xóa khỏi danh sách, không lấy lại được. Âm đang phát không đổi."
          nutDongY="Xóa"
          khiHuy={() => setHoiXoa(null)}
          khiDongY={() => {
            kr.xoa(hoiXoa);
            setHoiXoa(null);
          }}
        />
      )}
    </HopThoai>
  );
}

/** Hộp nhỏ nổi trên hộp Tự chỉnh; Esc, bấm ra ngoài hoặc nút Trang chủ để đóng. */
function HopNho({ tieuDe, khiHuy, children }: { tieuDe: string; khiHuy: () => void; children: ReactNode }) {
  const goc = useRef<HTMLDivElement>(null);
  useVeTrangChu(khiHuy);
  useEffect(() => {
    const f = (e: KeyboardEvent) => e.key === "Escape" && laTrenCung(goc.current) && khiHuy();
    window.addEventListener("keydown", f);
    return () => window.removeEventListener("keydown", f);
  }, [khiHuy]);
  return (
    <div className="phu" onMouseDown={(e) => e.target === e.currentTarget && khiHuy()}>
      <div className="hop xac-nhan" role="dialog" aria-modal="true" aria-label={tieuDe} ref={goc}>
        <div className="hop-dau nho">
          <h2>{tieuDe}</h2>
          <NutVeTrangChu gon />
        </div>
        {children}
      </div>
    </div>
  );
}

/** Hộp nhỏ đặt tên cho kiểu EQ riêng; Enter để lưu, Esc để hủy. */
function HopDatTen({ ten, doiTen, khiHuy, khiLuu }: { ten: string; doiTen: (s: string) => void; khiHuy: () => void; khiLuu: () => void }) {
  return (
    <HopNho tieuDe="Lưu kiểu âm" khiHuy={khiHuy}>
      <p>Đặt tên để lần sau chọn lại nhanh trong danh sách kiểu âm.</p>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          khiLuu();
        }}
      >
        <input
          className="o-nhap rong"
          aria-label="Tên kiểu âm"
          placeholder="Ví dụ: Nghe nhạc"
          maxLength={DAI_TEN_TOI_DA}
          value={ten}
          autoFocus
          onChange={(e) => doiTen(e.target.value)}
        />
        <div className="hai-nut">
          <button type="button" className="nut" onClick={khiHuy}>
            Hủy
          </button>
          <button type="submit" className="nut chinh" disabled={!ten.trim()}>
            Lưu
          </button>
        </div>
      </form>
    </HopNho>
  );
}
