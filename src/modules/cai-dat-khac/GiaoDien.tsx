import type { ReactNode } from "react";
import { BieuTuong } from "../../dung-chung/BieuTuong";
import { HopThoai } from "../../dung-chung/HopThoai";
import type { TrangThai } from "../../dung-chung/tauri";
import { MucCaiDatApp, moCaiDat, useMoCaiDat } from "../cai-dat-app";
import { CheDoHop, CongTacKhac, useCheDo } from "../che-do";
import { PhimCamUng } from "../phim-cam-ung";
import { NhomThongTin } from "../thiet-bi";

function Nhom({ ten, children }: { ten: string; children: ReactNode }) {
  return (
    <section>
      <h3 className="nhom-ten">{ten}</h3>
      <div className="the nhom">{children}</div>
    </section>
  );
}

/** Nút "Cài đặt" ở màn chính: mở cùng hộp với nút ⋯ trên thanh tiêu đề. */
export function NutCaiDat() {
  return (
    <button type="button" className="nut co-icon" onClick={moCaiDat}>
      <BieuTuong ten="bangCai" size={20} />
      Cài đặt
    </button>
  );
}

/** Hộp Cài đặt duy nhất: phần của tai nghe đang điều khiển (nếu có) rồi phần chung của app. */
export function HopCaiDat({ tt }: { tt: TrangThai }) {
  const [mo, setMo] = useMoCaiDat();
  const cd = useCheDo(tt);
  const noi = tt.ketNoi === "da-ket-noi" && tt.khaNang !== null;
  return (
    <>
      {mo && (
        <HopThoai tieuDe="Cài đặt" khiDong={() => setMo(false)}>
          <div className="to-nhom">
            {noi && cd.khac.length > 0 && (
              <Nhom ten="Kết nối và âm thanh">
                <CongTacKhac cd={cd} />
              </Nhom>
            )}
            {noi && tt.khaNang?.phim && (
              <Nhom ten="Điều khiển">
                <PhimCamUng tt={tt} />
              </Nhom>
            )}
            {noi && (
              <section>
                <h3 className="nhom-ten">Thông tin tai nghe</h3>
                <NhomThongTin tt={tt} />
              </section>
            )}
            <MucCaiDatApp />
          </div>
        </HopThoai>
      )}
      <CheDoHop cd={cd} />
    </>
  );
}
