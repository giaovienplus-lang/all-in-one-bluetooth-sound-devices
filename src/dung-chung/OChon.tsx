import { BieuTuong, type TenBieuTuong } from "./BieuTuong";

interface Props {
  bieuTuong: TenBieuTuong;
  nhan: string;
  chon: boolean;
  tat?: boolean;
  khiBam: () => void;
}

/** Ô chọn một kiểu trong nhóm: biểu tượng trên, chữ dưới; ô đang chọn nền xanh. */
export function OChon({ bieuTuong, nhan, chon, tat, khiBam }: Props) {
  return (
    <button type="button" className="o-chon" aria-pressed={chon} disabled={tat} onClick={khiBam}>
      <BieuTuong ten={bieuTuong} size={22} />
      <span>{nhan}</span>
    </button>
  );
}
