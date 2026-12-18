import { invoke } from "@tauri-apps/api/core";

export type BaoCao = { tieuDe: string; noiDung: string };

/** Khoảng 10 giây: đọc dịch vụ Bluetooth, mã phần cứng, nghe kênh điều khiển. Không gửi lệnh tới thiết bị. */
export const thuBaoCao = (diaChi: string) => invoke<BaoCao>("thu_bao_cao", { diaChi });
export const guiGithub = (b: BaoCao) => invoke<void>("gui_bao_cao_github", { tieuDe: b.tieuDe, noiDung: b.noiDung });
