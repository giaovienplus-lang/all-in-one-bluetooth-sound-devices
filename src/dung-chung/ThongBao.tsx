export function ThongBao({ noiDung, khiDong }: { noiDung: string | null; khiDong: () => void }) {
  if (!noiDung) return null;
  return (
    <div className="thong-bao" role="alert">
      <span>{noiDung}</span>
      <button type="button" className="nut-chu" onClick={khiDong}>
        Đóng
      </button>
    </div>
  );
}
