import { useEffect, useState } from "react";
import { BieuTuong } from "./dung-chung/BieuTuong";
import { HinhTaiNghe } from "./dung-chung/HinhTaiNghe";
import { ThanhTieuDe } from "./dung-chung/ThanhTieuDe";
import { ThongBao } from "./dung-chung/ThongBao";
import { ketNoiLai, langNgheCanhBao, moCaiDatBluetooth, type TrangThai } from "./dung-chung/tauri";
import { useTrangThai } from "./dung-chung/useTrangThai";
import { useVuaNoiDung } from "./dung-chung/useVuaNoiDung";
import { AmLuong, tenDauRa, useAmLuong, type LoaAm } from "./modules/am-luong";
import { YeuCauHoTro } from "./modules/bao-cao";
import { DaiCapNhat } from "./modules/cap-nhat";
import { CaiDatApp, ChanTrang } from "./modules/cai-dat-app";
import { HopCaiDat, NutCaiDat } from "./modules/cai-dat-khac";
import { CheDoHop, CongTacNhanh, useCheDo } from "./modules/che-do";
import { ChongOn } from "./modules/chong-on";
import { Den } from "./modules/den";
import { Eq } from "./modules/eq";
import { Pin } from "./modules/pin";
import { ChonTaiNghe, KetNoiGanDay, ThongTinChung, TieuDeThietBi } from "./modules/thiet-bi";
import { TimTaiNghe } from "./modules/tim-tai-nghe";

/** Chưa có thiết bị nối: danh sách thiết bị dùng gần đây để bấm Kết nối; kênh điều khiển lỗi thì có nút Kết nối lại. */
function ManTrong({ tt, baoLoi }: { tt: TrangThai; baoLoi: (s: string) => void }) {
  const dang = tt.ketNoi === "dang-tim" || tt.ketNoi === "dang-ket-noi";
  const loi = tt.ketNoi === "loi";
  const coGanDay = tt.thietBi.some((t) => !t.dangNoi);
  const [bam, setBam] = useState(false);
  useEffect(() => {
    if (!bam) return;
    const h = window.setTimeout(() => setBam(false), 2500);
    return () => window.clearTimeout(h);
  }, [bam]);
  return (
    <div className="man-trong">
      <HinhTaiNghe size={72} />
      <h2>{dang ? (tt.ketNoi === "dang-ket-noi" && tt.ten ? `Đang kết nối ${tt.ten}…` : "Đang tìm thiết bị…") : loi ? "Chưa điều khiển được thiết bị" : "Chưa kết nối thiết bị"}</h2>
      {!dang && (
        <p>
          {!loi && coGanDay
            ? "Bấm Kết nối ở thiết bị muốn dùng. Tai nghe cần lấy ra khỏi hộp sạc, loa cần bật."
            : (tt.loi ?? "Ghép tai nghe hoặc loa trong Cài đặt Bluetooth của Windows.")}
        </p>
      )}
      {!dang && !loi && <KetNoiGanDay tt={tt} baoLoi={baoLoi} />}
      {loi && (
        <button
          type="button"
          className="nut chinh to"
          style={{ maxWidth: 280 }}
          disabled={bam}
          onClick={() => {
            setBam(true);
            ketNoiLai().catch(() => {});
          }}
        >
          {bam ? "Đang tìm…" : "Kết nối lại"}
        </button>
      )}
      {!dang && (
        <button type="button" className="nut" onClick={() => moCaiDatBluetooth().catch(() => {})}>
          Mở Cài đặt Bluetooth
        </button>
      )}
    </div>
  );
}

/** Màn chính của tai nghe có bộ điều khiển riêng: chỉ phần dùng hằng ngày, phần còn lại ở "Cài đặt khác". */
function ManChinh({ tt, baoLoi }: { tt: TrangThai; baoLoi: (s: string) => void }) {
  const cd = useCheDo(tt);
  return (
    <>
      <div className="the dau-the">
        <TieuDeThietBi tt={tt} baoLoi={baoLoi} />
        <Pin tt={tt} />
      </div>
      {cd.chiDoc && tt.diaChi && (
        <YeuCauHoTro diaChi={tt.diaChi} chuaHoTro phu="Mẫu này mới xem được, chưa đổi được cài đặt. Gửi thông tin để mở đủ tính năng." />
      )}
      <AmLuong baoLoi={baoLoi} />
      {/* mẫu chưa ai thử: vẫn hiện trạng thái nhưng khóa mọi nút đổi cài đặt tai nghe */}
      <fieldset className="vung-chi-doc" disabled={cd.chiDoc}>
        <ChongOn tt={tt} />
        <Eq tt={tt} />
        <Den tt={tt} />
        <CongTacNhanh cd={cd} />
      </fieldset>
      <div className="hang-duoi">
        {tt.khaNang && <TimTaiNghe kieu={tt.khaNang.tim} />}
        <NutCaiDat />
      </div>
      {tt.diaChi && !cd.chiDoc && <YeuCauHoTro diaChi={tt.diaChi} />}
      <CheDoHop cd={cd} />
    </>
  );
}

/**
 * Windows đang phát ra loa máy tính, tai nghe cắm dây, USB...: trang chủ là chính đầu ra đó (tên, âm lượng),
 * không hiện tai nghe Bluetooth đang nối; muốn phát lại ra tai nghe thì bấm "Đổi thiết bị phát".
 */
function ManDauRa({ tt, loa, baoLoi }: { tt: TrangThai; loa: LoaAm; baoLoi: (s: string) => void }) {
  const coBt = tt.thietBi.some((t) => t.dangNoi);
  return (
    <>
      <div className="the dau-the">
        <div className="dau-tren">
          <span className="tb-hinh-loa dr-hinh" aria-hidden="true">
            <BieuTuong ten={loa.loai === "jack" ? "taiNghe" : "loa"} size={30} />
          </span>
          <div className="dau-chu">
            <h1 className="ten" title={loa.ten}>
              {tenDauRa(loa)}
            </h1>
            <div className="dau-hang2">
              <span className="vien mac-green">
                <BieuTuong ten="loa" size={16} />
                Đang phát
              </span>
              <ChonTaiNghe tt={tt} khiLoi={baoLoi} />
            </div>
          </div>
        </div>
      </div>
      <AmLuong baoLoi={baoLoi} tenHien={tenDauRa(loa)} />
      {!coBt && <KetNoiGanDay tt={tt} baoLoi={baoLoi} />}
    </>
  );
}

export default function App() {
  const tt = useTrangThai();
  useVuaNoiDung();
  // thông báo đặt ở đây để không mất khi màn hình đổi (ví dụ vừa chuyển tai nghe)
  const [bao, setBao] = useState<string | null>(null);
  useEffect(() => {
    let huy = false;
    let bo: (() => void) | undefined;
    langNgheCanhBao(setBao).then((f) => (huy ? f() : (bo = f)));
    return () => {
      huy = true;
      bo?.();
    };
  }, []);
  return (
    <>
      <ThanhTieuDe nutThem={<CaiDatApp />} />
      <div className="app">
        <DaiCapNhat />
        {tt && <NoiDung tt={tt} baoLoi={setBao} />}
        {tt && <HopCaiDat tt={tt} />}
        <ChanTrang />
      </div>
      <ThongBao noiDung={bao} khiDong={() => setBao(null)} />
    </>
  );
}

function NoiDung({ tt, baoLoi }: { tt: TrangThai; baoLoi: (s: string) => void }) {
  const { ds } = useAmLuong();
  // chờ đọc xong đầu ra của Windows rồi mới vẽ, để màn hình không nháy từ tai nghe sang loa lúc mở app
  if (!ds) return null;
  const loa = ds.find((l) => l.macDinh);
  // đầu ra Bluetooth mang tên thiết bị (kể cả bản "… Hands-Free"); còn lại là loa máy tính, jack, USB...
  if (loa && !tt.thietBi.some((t) => loa.ten.startsWith(t.ten))) return <ManDauRa tt={tt} loa={loa} baoLoi={baoLoi} />;
  const noi = tt.ketNoi === "da-ket-noi" && tt.khaNang !== null;
  return (
    <>
      {noi ? (
        <ManChinh tt={tt} baoLoi={baoLoi} />
      ) : tt.ketNoi === "chung-chung" ? (
        <>
          <div className="the dau-the">
            <TieuDeThietBi tt={tt} baoLoi={baoLoi} />
          </div>
          <AmLuong baoLoi={baoLoi} />
          <ThongTinChung tt={tt} />
        </>
      ) : (
        <>
          <AmLuong baoLoi={baoLoi} />
          <ManTrong tt={tt} baoLoi={baoLoi} />
        </>
      )}
    </>
  );
}
