import { useState } from "react";
import { BieuTuong } from "../../dung-chung/BieuTuong";
import { HopThoai } from "../../dung-chung/HopThoai";
import { chinhApp, chinhLoa, dichMoTa, tenDeHieu, useAmLuong, type LoaAm } from "./duLieu";
import { ThanhKeo } from "./ThanhKeo";

/** Thẻ âm lượng ở màn chính: thiết bị Windows đang phát ra, kèm nút mở Bộ trộn. `tenHien`: tên đầu ra màn chính đã đặt (vd "Tai nghe cắm dây"). */
export function AmLuong({ baoLoi, tenHien }: { baoLoi: (s: string) => void; tenHien?: string }) {
  const [mo, setMo] = useState(false);
  const { ds, docLai } = useAmLuong();
  const loa = ds?.find((l) => l.macDinh);
  if (!ds || !loa) return null;
  return (
    <section className="the al-the" aria-label="Âm lượng">
      <div className="the-dau">
        <BieuTuong ten="loa" size={18} />
        <span className="the-tieu-de">Âm lượng</span>
        <span className="the-phu al-ten-loa" title={`Windows đang phát ra: ${loa.ten}`}>
          {tenHien ?? tenDeHieu(loa)}
        </span>
      </div>
      <div className="al-dong">
        <ThanhKeo nhan={loa.ten} muc={loa.muc} tatTieng={loa.tatTieng} chinh={(c) => chinhLoa(loa.id, c)} khiXong={docLai} khiLoi={baoLoi} />
        <button type="button" className="nut al-tron" title="Chỉnh âm lượng từng thiết bị, từng ứng dụng" onClick={() => setMo(true)}>
          <BieuTuong ten="chinhAm" size={18} />
          Bộ trộn
        </button>
      </div>
      {mo && <BoTron ds={ds} docLai={docLai} baoLoi={baoLoi} khiDong={() => setMo(false)} />}
    </section>
  );
}

function BoTron({ ds, docLai, baoLoi, khiDong }: { ds: LoaAm[]; docLai: () => void; baoLoi: (s: string) => void; khiDong: () => void }) {
  return (
    <HopThoai tieuDe="Bộ trộn âm lượng" khiDong={khiDong}>
      <div className="to-nhom">
        {ds.map((l) => (
          <section key={l.id}>
            <h3 className="nhom-ten al-nhom-ten">
              <span className="al-cat" title={l.ten}>
                {tenDeHieu(l)}
              </span>
              {l.moTa && l.loai !== "loa-may" && <span className="al-mo-ta">{dichMoTa(l.moTa)}</span>}
              {l.macDinh && <span className="al-dang">Đang phát</span>}
            </h3>
            <div className="the nhom al-nhom">
              <div className="al-muc">
                <span className="al-nhan">Cả thiết bị</span>
                <ThanhKeo nhan={l.ten} muc={l.muc} tatTieng={l.tatTieng} chinh={(c) => chinhLoa(l.id, c)} khiXong={docLai} khiLoi={baoLoi} />
              </div>
              {l.ungDung.map((u) => (
                <div className="al-muc al-app" key={u.khoa}>
                  <span className="al-nhan">
                    <span className="al-chu" aria-hidden="true">
                      {u.khoa === "he-thong" ? <BieuTuong ten="loa" size={14} /> : u.ten.charAt(0).toUpperCase()}
                    </span>
                    <span className="al-cat">{u.ten}</span>
                    {u.dangPhat && <span className="al-song" title="Đang phát âm thanh" />}
                  </span>
                  <ThanhKeo
                    nhan={u.ten}
                    muc={u.muc}
                    tatTieng={u.tatTieng}
                    chinh={(c) => chinhApp(l.id, u.khoa, c)}
                    khiXong={docLai}
                    khiLoi={baoLoi}
                  />
                </div>
              ))}
            </div>
          </section>
        ))}
      </div>
      <p className="tb-goi-y">Âm lượng ứng dụng tính theo phần trăm âm lượng của thiết bị đó. Ứng dụng chỉ hiện sau khi đã phát âm thanh.</p>
    </HopThoai>
  );
}
