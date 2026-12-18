import { BieuTuong, type TenBieuTuong } from "../../dung-chung/BieuTuong";
import type { TrangThai } from "../../dung-chung/tauri";
import { chuPin, mauPin } from "./xuLy";

const O: { nhan: string; khoa: "pinTrai" | "pinPhai" | "pinHop"; bieuTuong: TenBieuTuong }[] = [
  { nhan: "Trái", khoa: "pinTrai", bieuTuong: "taiTrai" },
  { nhan: "Phải", khoa: "pinPhai", bieuTuong: "taiPhai" },
  { nhan: "Hộp", khoa: "pinHop", bieuTuong: "hop" },
];

const R = 19;
const CHU_VI = 2 * Math.PI * R;

/** Vòng đo pin: nét màu theo mức, nền vòng mờ; chưa có số thì vòng nét đứt. */
function Vong({ p, bieuTuong }: { p: number | null; bieuTuong: TenBieuTuong }) {
  return (
    <span className="vong-pin">
      <svg width="46" height="46" viewBox="0 0 46 46" aria-hidden="true">
        {p === null ? (
          <circle cx="23" cy="23" r={R} className="vong-rong" />
        ) : (
          <>
            <circle cx="23" cy="23" r={R} className="vong-nen" />
            <circle
              cx="23"
              cy="23"
              r={R}
              className="vong-so"
              strokeDasharray={`${(Math.min(p, 100) / 100) * CHU_VI} ${CHU_VI}`}
              transform="rotate(-90 23 23)"
            />
          </>
        )}
      </svg>
      <span className="vong-bt">
        <BieuTuong ten={bieuTuong} size={20} />
      </span>
    </span>
  );
}

const MOT_PIN: typeof O = [{ nhan: "Pin", khoa: "pinTrai", bieuTuong: "taiNghe" }];
const PIN_LOA: typeof O = [{ nhan: "Pin", khoa: "pinTrai", bieuTuong: "loa" }];

/** Ba ô pin (trái, phải, hộp) ngăn bằng vạch mảnh; không có hộp thì hai ô, tai nghe chụp tai một ô. */
export function Pin({ tt }: { tt: TrangThai }) {
  const kn = tt.khaNang;
  const cacO = kn?.laLoa ? PIN_LOA : kn?.motPin ? MOT_PIN : kn?.coPinHop === false ? O.slice(0, 2) : O;
  return (
    <div className="pin-hang">
      {cacO.map((o) => {
        const p = tt[o.khoa];
        return (
          <div key={o.khoa} className={`pin-muc mac-${mauPin(p)}`} title={p === null ? "Đang sạc hoặc trong hộp" : undefined}>
            <Vong p={p} bieuTuong={o.bieuTuong} />
            <span className="pin-chu">
              <span className="pin-nhan">{o.nhan}</span>
              <b className="pin-so">{chuPin(p)}</b>
            </span>
          </div>
        );
      })}
    </div>
  );
}
