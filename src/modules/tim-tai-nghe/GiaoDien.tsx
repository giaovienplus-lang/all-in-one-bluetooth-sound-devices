import { useState } from "react";
import { BieuTuong } from "../../dung-chung/BieuTuong";
import { HopThoai } from "../../dung-chung/HopThoai";
import { HopXacNhan } from "../../dung-chung/HopXacNhan";
import { ThongBao } from "../../dung-chung/ThongBao";
import { chuLoi, timTaiNghe, type KhaNang } from "../../dung-chung/tauri";

type Buoc = "dong" | "hoi" | "mo";

export function TimTaiNghe({ kieu }: { kieu: KhaNang["tim"] }) {
  const [buoc, setBuoc] = useState<Buoc>("dong");
  const [loi, setLoi] = useState<string | null>(null);

  const gui = async (ben: "trai" | "phai" | "hai", bat: boolean) => {
    setLoi(null);
    try {
      await timTaiNghe(ben, bat);
    } catch (e) {
      setLoi(chuLoi(e));
    }
  };
  const dung = () => (kieu === "ca-hai" ? gui("hai", false) : Promise.all([gui("trai", false), gui("phai", false)]));
  const dong = () => {
    dung();
    setBuoc("dong");
  };

  if (kieu === "khong") return null;
  return (
    <>
      <button type="button" className="nut chinh co-icon" onClick={() => setBuoc("hoi")}>
        <BieuTuong ten="tim" size={20} />
        Tìm tai nghe
      </button>
      {buoc === "hoi" && (
        <HopXacNhan
          tieuDe="Tháo tai nghe khỏi tai chưa?"
          noiDung="Tiếng bíp rất to, có thể làm đau tai. Hãy tháo cả hai tai nghe ra rồi mới tiếp tục."
          nutDongY="Đã tháo, tiếp tục"
          khiHuy={() => setBuoc("dong")}
          khiDongY={() => setBuoc("mo")}
        />
      )}
      {buoc === "mo" && (
        <HopThoai tieuDe="Tìm tai nghe" khiDong={dong}>
          <div className="canh-bao">Nghe thấy tiếng bíp thì bấm Dừng. Đóng hộp này cũng sẽ dừng tiếng bíp.</div>
          <div className="cot-nut">
            {kieu === "ca-hai" ? (
              <button type="button" className="nut to" onClick={() => gui("hai", true)}>
                Kêu cả hai tai nghe
              </button>
            ) : (
              <>
                <button type="button" className="nut to" onClick={() => gui("trai", true)}>
                  Kêu tai trái
                </button>
                <button type="button" className="nut to" onClick={() => gui("phai", true)}>
                  Kêu tai phải
                </button>
              </>
            )}
            <button type="button" className="nut chinh to" onClick={dung}>
              Dừng
            </button>
          </div>
        </HopThoai>
      )}
      <ThongBao noiDung={loi} khiDong={() => setLoi(null)} />
    </>
  );
}
