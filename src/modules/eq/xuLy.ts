import type { EqDaLuu, PresetEq } from "../../dung-chung/tauri";

export const GOC = "Classic";

export const gioiHan = (g: number, min: number, max: number) => Math.max(min, Math.min(max, g));

export const chuDb = (g: number) => `${g > 0 ? "+" : ""}${g} dB`;

/** Đường cong đang chọn: tên preset hoặc 8 mức tự chỉnh. */
export interface Cong {
  preset: string | null;
  gains: number[];
}

export function congTuLuu(luu: EqDaLuu | null, ds: PresetEq[], min: number, max: number): Cong {
  const p = ds.find((x) => x.ma === (luu?.preset ?? GOC));
  if (luu?.preset && p) return { preset: p.ma, gains: p.gains.map((g) => gioiHan(g, min, max)) };
  if (luu?.gains) return { preset: null, gains: luu.gains };
  return { preset: GOC, gains: (p?.gains ?? []).map((g) => gioiHan(g, min, max)) };
}

export const gionganNhau = (a: EqDaLuu | null, c: Cong) =>
  !!a && (c.preset !== null ? a.preset === c.preset : a.preset === null && JSON.stringify(a.gains) === JSON.stringify(c.gains));


const DAU_MA = "AIO-EQ v1";
const TEN_TOI_DA = 30;

/** Mã chia sẻ đọc được bằng mắt, dán qua tin nhắn được: "AIO-EQ v1 | Nghe nhạc | 62:+3 125:+2 1k:0 …". */
export function maChiaSe(ten: string, hz: number[], gains: number[]): string {
  const dai = hz.map((h, i) => {
    const g = gains[i] ?? 0;
    return `${chuHz(h)}:${g > 0 ? "+" : ""}${g}`;
  });
  return `${DAU_MA} | ${ten.replace(/\|/g, "/").trim() || "Kiểu của tôi"} | ${dai.join(" ")}`;
}

export interface KieuNhap {
  ten: string;
  hz: number[];
  db: number[];
}

/** Đọc mã chia sẻ; sai thì trả về câu báo lỗi tiếng Việt. */
export function docMa(ma: string): KieuNhap | string {
  const phan = ma.trim().split("|").map((s) => s.trim());
  if (phan.length !== 3 || phan[0].toUpperCase() !== DAU_MA.toUpperCase()) return `Mã không đúng. Mã EQ bắt đầu bằng “${DAU_MA} |”.`;
  const hz: number[] = [];
  const db: number[] = [];
  for (const cap of phan[2].split(/\s+/).filter(Boolean)) {
    const m = /^(\d+(?:\.\d+)?)(k?):([+-]?\d+(?:\.\d+)?)$/i.exec(cap);
    if (!m) return `Mã bị lỗi ở “${cap}”.`;
    hz.push(Number(m[1]) * (m[2] ? 1000 : 1));
    db.push(Number(m[3]));
  }
  if (hz.length < 2 || hz.length > 31) return "Mã cần từ 2 tới 31 dải tần.";
  if (hz.some((h, i) => h < 10 || h > 24000 || (i > 0 && h <= hz[i - 1]))) return "Tần số trong mã không hợp lệ.";
  if (db.some((d) => Math.abs(d) > 30)) return "Mức trong mã quá lớn (tối đa ±30 dB).";
  return { ten: phan[1].slice(0, TEN_TOI_DA) || "Kiểu nhập", hz, db };
}

/** Đổi đường cong sang các dải của thiết bị: nội suy theo thang log tần số, làm tròn, kẹp trong [min, max]. */
export function chuyenDai(k: KieuNhap, hzDich: number[], min: number, max: number): number[] {
  const xs = k.hz.map(Math.log);
  return hzDich.map((h) => {
    const x = Math.log(h);
    const i = xs.findIndex((v) => v >= x);
    const db = i <= 0 ? k.db[i === 0 ? 0 : k.db.length - 1] : k.db[i - 1] + ((x - xs[i - 1]) / (xs[i] - xs[i - 1])) * (k.db[i] - k.db[i - 1]);
    return gioiHan(Math.round(db), min, max);
  });
}

/** Tần số gọn cho nhãn cột: 62, 125, 1k, 16k. */
export const chuHz = (h: number) => (h >= 1000 ? `${+(h / 1000).toFixed(1)}k` : `${h}`);

/** Đường cong mượt (Catmull-Rom đổi sang Bézier) đi qua mức từng dải; tọa độ SVG x = i + 0.5, y = max - mức. */
export function duongCong(gains: number[], max: number): string {
  const p = gains.map((g, i) => [i + 0.5, max - g] as const);
  if (p.length === 0) return "";
  const so = (v: number) => +v.toFixed(3);
  let d = `M ${p[0][0]} ${p[0][1]}`;
  for (let i = 0; i < p.length - 1; i++) {
    const [a, b, c] = [p[i - 1] ?? p[i], p[i], p[i + 1]];
    const e = p[i + 2] ?? c;
    d += ` C ${so(b[0] + (c[0] - a[0]) / 6)} ${so(b[1] + (c[1] - a[1]) / 6)} ${so(c[0] - (e[0] - b[0]) / 6)} ${so(c[1] - (e[1] - b[1]) / 6)} ${c[0]} ${c[1]}`;
  }
  return d;
}
