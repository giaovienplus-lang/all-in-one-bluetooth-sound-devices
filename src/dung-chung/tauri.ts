import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Mau, TenBieuTuong } from "./BieuTuong";

export type KetNoi = "dang-tim" | "khong-thay" | "dang-ket-noi" | "da-ket-noi" | "chung-chung" | "loi";

export type KhoaCheDo = "choi_game" | "noi_hai_may" | "am_thanh_vom" | "bu_am" | "khoa_cam_ung" | "ldac" | "bass_up";

export interface CongTacNang {
  khoa: KhoaCheDo;
  tieuDe: string;
  phu: string;
  bieuTuong: TenBieuTuong;
  mau: Mau;
  canhBao: string | null;
  canhBaoTat: string | null;
}

export interface LuaChon {
  id: number;
  ten: string;
}

export interface BandEq {
  hz: number;
  nhan: string;
}

export interface PresetEq {
  ma: string;
  ten: string;
  gains: number[];
}

export type KieuEq =
  | { loai: "khong" }
  | { loai: "preset"; ds: LuaChon[] }
  | { loai: "tuy-chinh"; bands: BandEq[]; min: number; max: number; preset: PresetEq[] };

export interface KhaNang {
  hang: string;
  congTac: CongTacNang[];
  chongOn: LuaChon[];
  mucChongOn: { cheDo: number; ten: string; ds: LuaChon[] }[];
  eq: KieuEq;
  phim: { cuChi: LuaChon[]; hanhDong: LuaChon[] } | null;
  tim: "khong" | "moi-ben" | "ca-hai";
  coPinHop: boolean;
  /** Tai nghe chụp tai: một mức pin (nằm ở pinTrai). */
  motPin: boolean;
  /** Mẫu chưa ai thử thật: chỉ xem, không đổi được cài đặt. */
  chiDoc: boolean;
  /** Thiết bị là loa. */
  laLoa: boolean;
  /** Đèn của loa (bật/tắt, độ sáng, hiệu ứng). */
  den: { hieuUng: LuaChon[] } | null;
}

export interface ThongTinThietBi {
  ten: string;
  diaChi: string;
  dangNoi: boolean;
  pinWindows: number | null;
  coBoDieuKhien: boolean;
  laLoa: boolean;
  /** Lần cuối Windows dùng thiết bị (mili giây), danh sách đã xếp gần đây lên đầu. */
  lanDung: number | null;
}

export const ngatThietBi = (diaChi: string) => invoke<void>("ngat_thiet_bi", { diaChi });
export const noiThietBi = (diaChi: string) => invoke<void>("noi_thiet_bi", { diaChi });

export interface EqDaLuu {
  preset: string | null;
  gains: number[] | null;
}

export interface TrangThai {
  ketNoi: KetNoi;
  ten: string | null;
  diaChi: string | null;
  firmware: string | null;
  pinTrai: number | null;
  pinPhai: number | null;
  pinHop: number | null;
  cheDo: Record<KhoaCheDo, boolean | null>;
  phim: [number, number][];
  hang: string | null;
  khaNang: KhaNang | null;
  chongOn: number | null;
  /** [chế độ, mức] tai nghe đã báo. */
  mucChongOn: [number, number][];
  eqPreset: number | null;
  eqDaLuu: EqDaLuu | null;
  eqDangGui: boolean;
  den: { bat: boolean; doSang: number; hieuUng: number | null } | null;
  pinWindows: number | null;
  thietBi: ThongTinThietBi[];
  loi: string | null;
}

export const layTrangThai = () => invoke<TrangThai>("lay_trang_thai");
export const datCheDo = (khoa: KhoaCheDo, bat: boolean) => invoke<void>("dat_che_do", { khoa, bat });
export const datPhim = (cuChi: number, hanhDong: number) => invoke<void>("dat_phim", { cuChi, hanhDong });
export const timTaiNghe = (ben: "trai" | "phai" | "hai", bat: boolean) => invoke<void>("tim_tai_nghe", { ben, bat });
export const datChongOn = (cheDo: number) => invoke<void>("dat_chong_on", { cheDo });
export const datMucChongOn = (cheDo: number, muc: number) => invoke<void>("dat_muc_chong_on", { cheDo, muc });
export const datEqPreset = (preset: number) => invoke<void>("dat_eq_preset", { preset });
export const datEqTuyChinh = (preset: string | null, gains: number[] | null) => invoke<void>("dat_eq_tuy_chinh", { preset, gains });
export const datDenBat = (bat: boolean) => invoke<void>("dat_den_bat", { bat });
export const datDenDoSang = (doSang: number) => invoke<void>("dat_den_do_sang", { doSang });
export const datDenHieuUng = (hieuUng: number) => invoke<void>("dat_den_hieu_ung", { hieuUng });
export const chonThietBi = (diaChi: string) => invoke<void>("chon_thiet_bi", { diaChi });
export const moCaiDatBluetooth = () => invoke<void>("mo_cai_dat_bluetooth");
export const moKenh = (kenh: "web" | "youtube" | "tiktok") => invoke<void>("mo_kenh", { kenh });
export const ketNoiLai = () => invoke<void>("ket_noi_lai");

export function langNghe(khiDoi: (t: TrangThai) => void): Promise<() => void> {
  return listen<TrangThai>("trang-thai", (e) => khiDoi(e.payload));
}

/** Cảnh báo do app tự đổi/ngắt thiết bị (thiết bị Bluetooth thứ hai vào lúc đang phát, app giữ âm thanh...). */
export function langNgheCanhBao(khiCo: (noiDung: string) => void): Promise<() => void> {
  return listen<string>("canh-bao-am-thanh", (e) => khiCo(e.payload));
}

/** Lỗi từ Rust là chuỗi tiếng Việt sẵn. */
export const chuLoi = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : "Có lỗi xảy ra. Thử lại sau.");
