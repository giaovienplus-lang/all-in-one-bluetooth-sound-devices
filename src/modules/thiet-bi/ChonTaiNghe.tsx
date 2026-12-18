import { useEffect, useRef, useState, type ReactNode } from "react";
import { BieuTuong } from "../../dung-chung/BieuTuong";
import { HopThoai } from "../../dung-chung/HopThoai";
import { chonThietBi, chuLoi, moCaiDatBluetooth, noiThietBi, type TrangThai } from "../../dung-chung/tauri";
import { datLoaMacDinh, tenDauRa, useAmLuong } from "../am-luong";
import { HinhThietBi } from "./HinhThietBi";
import { lucTruoc } from "./xuLy";

type Props = { tt: TrangThai; khiLoi: (s: string) => void };

/** Nút "Đổi thiết bị phát" và hộp chọn: tai nghe/loa Bluetooth đang nối, loa máy tính và các đầu ra khác. */
export function ChonTaiNghe({ tt, khiLoi }: Props) {
  const [mo, setMo] = useState(false);
  return (
    <>
      <button type="button" className="nut nut-doi" onClick={() => setMo(true)}>
        <BieuTuong ten="doi" size={16} />
        Đổi thiết bị phát
      </button>
      {mo && <HopChon tt={tt} khiLoi={khiLoi} khiDong={() => setMo(false)} />}
    </>
  );
}

/** `noi`: thiết bị chưa nối, bấm là kết nối (chờ Windows báo đã nối rồi mới đóng hộp). */
type The = { khoa: string; dangPhat: boolean; hinh: ReactNode; ten: string; phu: string; pin?: number | null; noi?: boolean; lam: () => Promise<void> };

function HopChon({ tt, khiLoi, khiDong }: Props & { khiDong: () => void }) {
  const [dangChuyen, setDangChuyen] = useState<string | null>(null);
  const { ds: loa, docLai } = useAmLuong();
  // đầu ra của thiết bị Bluetooth mang tên Bluetooth (kể cả bản "Hands-Free"); còn lại là loa máy tính, jack, USB...
  const tenBt = tt.thietBi.map((t) => t.ten);
  const cacThe: The[] = [
    ...tt.thietBi
      .filter((t) => t.dangNoi)
      .sort((a, b) => Number(b.diaChi === tt.diaChi) - Number(a.diaChi === tt.diaChi))
      .map((t) => ({
        khoa: t.diaChi,
        // chưa đọc được đầu ra của Windows thì coi thiết bị đang điều khiển là đang phát
        dangPhat: loa ? !!loa.find((l) => l.ten === t.ten)?.macDinh : t.diaChi === tt.diaChi,
        hinh: <HinhThietBi laLoa={t.laLoa} size={44} />,
        ten: t.ten,
        phu: t.coBoDieuKhien ? "Bấm để phát ra đây" : "Bấm để phát ra đây · chỉ xem được pin",
        pin: t.pinWindows,
        lam: () => chonThietBi(t.diaChi),
      })),
    ...(loa ?? [])
      .filter((l) => !tenBt.some((t) => l.ten.startsWith(t)))
      .map((l) => ({
        khoa: l.id,
        dangPhat: l.macDinh,
        hinh: (
          <span className="tb-hinh-loa" aria-hidden="true">
            <BieuTuong ten="loa" size={24} />
          </span>
        ),
        ten: tenDauRa(l),
        phu: l.ten,
        lam: () => datLoaMacDinh(l.id),
      })),
    ...tt.thietBi
      .filter((t) => !t.dangNoi)
      .slice(0, 5)
      .map((t) => ({
        khoa: t.diaChi,
        dangPhat: false,
        hinh: <HinhThietBi laLoa={t.laLoa} size={44} />,
        ten: t.ten,
        phu: `Chưa kết nối${t.lanDung ? ` · dùng ${lucTruoc(t.lanDung)}` : ""}`,
        noi: true,
        lam: () => noiThietBi(t.diaChi),
      })),
  ];

  // đang chờ thiết bị vừa bấm Kết nối: Windows báo đã nối thì đóng hộp, quá 15 giây thì báo
  const [choNoi, setChoNoi] = useState<string | null>(null);
  const daNoi = choNoi !== null && tt.thietBi.some((t) => t.diaChi === choNoi && t.dangNoi);
  const moiNhat = useRef({ tt, khiDong, khiLoi });
  moiNhat.current = { tt, khiDong, khiLoi };
  useEffect(() => {
    if (daNoi) moiNhat.current.khiDong();
  }, [daNoi]);
  useEffect(() => {
    if (!choNoi) return;
    const h = window.setTimeout(() => {
      const { tt, khiLoi } = moiNhat.current;
      const ten = tt.thietBi.find((t) => t.diaChi === choNoi)?.ten ?? "thiết bị";
      setChoNoi(null);
      setDangChuyen(null);
      khiLoi(`Chưa kết nối được ${ten}. Bật thiết bị (hoặc lấy tai nghe ra khỏi hộp sạc) rồi thử lại.`);
    }, 15_000);
    return () => window.clearTimeout(h);
  }, [choNoi]);

  const chuyen = async (t: The) => {
    if (t.dangPhat) return khiDong();
    setDangChuyen(t.khoa);
    if (t.noi) {
      return t.lam().then(
        () => setChoNoi(t.khoa),
        (x) => {
          setDangChuyen(null);
          khiLoi(chuLoi(x));
        },
      );
    }
    try {
      await t.lam();
      docLai();
    } catch (x) {
      khiLoi(chuLoi(x));
    } finally {
      setDangChuyen(null);
      khiDong();
    }
  };

  return (
    <HopThoai tieuDe="Chọn thiết bị phát" khiDong={khiDong}>
      <div className="ds-tai-nghe">
        {cacThe.map((t) => (
          <button
            key={t.khoa}
            type="button"
            className={`tb-the${t.dangPhat ? " dang-dung" : ""}`}
            aria-current={t.dangPhat || undefined}
            aria-busy={dangChuyen === t.khoa}
            disabled={dangChuyen !== null}
            onClick={() => chuyen(t)}
          >
            {t.hinh}
            <span className="tb-chu">
              <span className="tb-ten">{t.ten}</span>
              <span className="tb-phu">
                <span className={`cham${t.noi ? " xam" : ""}`} />
                <span className="al-cat">{dangChuyen === t.khoa ? (t.noi ? "Đang kết nối…" : "Đang chuyển âm thanh sang…") : t.dangPhat ? "Đang phát" : t.phu}</span>
              </span>
            </span>
            {t.pin != null && <span className="tb-pin">{t.pin}%</span>}
            {t.dangPhat && (
              <span className="tb-dau">
                <BieuTuong ten="xong" size={18} />
              </span>
            )}
          </button>
        ))}
      </div>
      <p className="tb-goi-y">
        Chọn thiết bị nào thì âm thanh máy tính phát ra thiết bị đó. Chọn loa máy tính thì app vẫn điều khiển được tai nghe. Thiết bị chưa có
        ở đây? Bật thiết bị (hoặc mở hộp tai nghe) rồi kết nối trong Cài đặt Bluetooth.
      </p>
      <button type="button" className="nut tb-mo-bt" onClick={() => moCaiDatBluetooth().catch(() => {})}>
        <BieuTuong ten="bluetooth" size={18} />
        Mở Cài đặt Bluetooth
      </button>
    </HopThoai>
  );
}
