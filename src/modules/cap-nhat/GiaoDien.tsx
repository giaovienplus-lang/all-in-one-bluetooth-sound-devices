import { useState } from "react";
import { OBieuTuong } from "../../dung-chung/BieuTuong";
import { chuLoi } from "../../dung-chung/tauri";
import { capNhatNgay, kiemCapNhat, useCapNhat } from "./duLieu";

/** Nút "Cập nhật ngay": app tự thay file rồi mở lại; lỗi thì báo ngay dưới nút. */
function useCapNhatNgay() {
  const [dang, setDang] = useState(false);
  const [loi, setLoi] = useState<string | null>(null);
  const bam = () => {
    setDang(true);
    setLoi(null);
    capNhatNgay().catch((e) => {
      setDang(false);
      setLoi(chuLoi(e));
    });
  };
  return { dang, loi, bam };
}

/** Dải báo ở đầu trang chủ khi bản mới đã tải xong. */
export function DaiCapNhat() {
  const tt = useCapNhat();
  const cn = useCapNhatNgay();
  const moi = tt?.sanSang;
  if (!moi) return null;
  return (
    <section className="the dai-cap-nhat" aria-label="Có bản mới">
      <OBieuTuong ten="nhap" mau="green" />
      <span className="dcn-chu">
        <b>Có bản mới {moi.version}</b>
        <span>{cn.loi ?? (moi.ghiChu || "Đã tải xong. Bấm để cập nhật, app tự mở lại.")}</span>
      </span>
      <button type="button" className="nut chinh dcn-nut" disabled={cn.dang} onClick={cn.bam}>
        {cn.dang ? "Đang cập nhật…" : "Cập nhật ngay"}
      </button>
    </section>
  );
}

/** Mục "Cập nhật" trong hộp Giao diện và giới thiệu: bản đang dùng, kiểm tra tay, cập nhật. */
export function MucCapNhat() {
  const tt = useCapNhat();
  const cn = useCapNhatNgay();
  if (!tt) return null;
  const chu = tt.dangKiem
    ? "Đang kiểm tra bản mới…"
    : tt.sanSang
      ? `Có bản ${tt.sanSang.version}, đã tải xong.`
      : (tt.loi ?? (tt.moiNhat ? "Đang dùng bản mới nhất." : "App tự kiểm tra bản mới khi mở và 6 giờ một lần."));
  return (
    <section>
      <h3 className="nhom-ten">Cập nhật</h3>
      <div className="the nhom cn-nhom">
        <p className="cn-chu">
          <b>Bản đang dùng {tt.hienTai}</b>
          <span className={tt.loi && !tt.sanSang && !tt.dangKiem ? "bc-loi" : undefined}>{cn.loi ?? chu}</span>
        </p>
        <div className={tt.sanSang ? "hai-nut" : undefined}>
          <button type="button" className="nut rong" disabled={tt.dangKiem || cn.dang} onClick={() => kiemCapNhat().catch(() => {})}>
            Kiểm tra bản mới
          </button>
          {tt.sanSang && (
            <button type="button" className="nut chinh" disabled={cn.dang} onClick={cn.bam}>
              {cn.dang ? "Đang cập nhật…" : "Cập nhật ngay"}
            </button>
          )}
        </div>
      </div>
    </section>
  );
}
