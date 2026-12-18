import { BieuTuong, OBieuTuong } from "../../dung-chung/BieuTuong";
import { CongTac } from "../../dung-chung/CongTac";
import { HopXacNhan } from "../../dung-chung/HopXacNhan";
import { ThongBao } from "../../dung-chung/ThongBao";
import { NHANH, type CheDoDieuKhien } from "./useCheDo";

/** Ba ô công tắc hay dùng: cả ô là một nút, có công tắc nhỏ dưới tên để thấy bật hay tắt. */
export function CongTacNhanh({ cd }: { cd: CheDoDieuKhien }) {
  if (cd.nhanh.length === 0) return null;
  return (
    <div className={`o-nhanh-hang${cd.nhanh.length === 1 ? " mot" : ""}`} style={{ gridTemplateColumns: `repeat(${cd.nhanh.length}, 1fr)` }}>
      {cd.nhanh.map((m) => {
        const gt = cd.giaTri(m);
        const cho = cd.dangDoi(m);
        return (
          <button
            key={m.khoa}
            type="button"
            role="switch"
            aria-checked={gt === true}
            aria-busy={cho}
            className={`o-nhanh${gt ? " bat" : ""}${cho ? " cho" : ""}`}
            disabled={cho || gt === null}
            onClick={() => cd.bam(m, !gt)}
          >
            <span className="o-nhanh-ic">
              <BieuTuong ten={m.bieuTuong} size={22} />
            </span>
            <span className="o-nhanh-ten">{NHANH[m.khoa]}</span>
            <span className="gat" aria-hidden="true" />
          </button>
        );
      })}
    </div>
  );
}

/** Các dòng công tắc còn lại, đặt trong một nhóm của "Cài đặt khác". */
export function CongTacKhac({ cd }: { cd: CheDoDieuKhien }) {
  return (
    <fieldset className="vung-chi-doc" disabled={cd.chiDoc}>
      {cd.khac.map((m) => {
        const cho = cd.dangDoi(m);
        return (
          <div className="dong" key={m.khoa}>
            <OBieuTuong ten={m.bieuTuong} mau={m.mau} />
            <div className="dong-chu">
              <div className="dong-tieu-de">{m.tieuDe}</div>
              <div className="dong-phu">{cho ? "Đang đổi…" : m.phu}</div>
            </div>
            <CongTac nhan={m.tieuDe} bat={cd.giaTri(m)} cho={cho} khiDoi={(b) => cd.bam(m, b)} />
          </div>
        );
      })}
    </fieldset>
  );
}

/** Hộp xác nhận và thông báo lỗi dùng chung cho cả hai nơi hiện công tắc. */
export function CheDoHop({ cd }: { cd: CheDoDieuKhien }) {
  const { hoi } = cd;
  return (
    <>
      {hoi && (
        <HopXacNhan
          tieuDe={`${hoi.bat ? "Bật" : "Tắt"} ${hoi.muc.tieuDe}?`}
          noiDung={(hoi.bat ? hoi.muc.canhBao : (hoi.muc.canhBaoTat ?? hoi.muc.canhBao)) ?? ""}
          nutDongY={hoi.bat ? "Bật" : "Tắt"}
          khiHuy={cd.huyHoi}
          khiDongY={cd.dongY}
        />
      )}
      <ThongBao noiDung={cd.bao} khiDong={cd.xoaBao} />
    </>
  );
}
