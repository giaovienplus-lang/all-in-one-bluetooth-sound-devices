import { useId } from "react";
import { HinhTaiNghe } from "../../dung-chung/HinhTaiNghe";

/** Hình theo loại: loa Bluetooth là loa di động hai màng, còn lại dùng hình tai nghe chung. Cùng nền, cùng ánh bạc. */
export function HinhThietBi({ laLoa, size = 68 }: { laLoa?: boolean; size?: number }) {
  const id = useId();
  if (!laLoa) return <HinhTaiNghe size={size} />;
  const bac = `bac${id}`;
  const nen = `nen${id}`;
  return (
    <svg className="hinh-tai-nghe" width={size} height={size} viewBox="0 0 68 68" aria-hidden="true">
      <defs>
        <linearGradient id={nen} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#2a3f66" />
          <stop offset="1" stopColor="#16233e" />
        </linearGradient>
        <linearGradient id={bac} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#f4f8ff" />
          <stop offset="0.6" stopColor="#b9c9e6" />
          <stop offset="1" stopColor="#7d93bd" />
        </linearGradient>
      </defs>
      <rect width="68" height="68" rx="18" fill={`url(#${nen})`} />
      <rect x="9" y="21" width="50" height="28" rx="14" fill={`url(#${bac})`} />
      <rect x="14" y="24" width="20" height="3" rx="1.5" fill="#fff" opacity=".5" />
      {[23, 45].map((x) => (
        <g key={x}>
          <circle cx={x} cy="35" r="9" fill="#1f2d4d" />
          <circle cx={x} cy="35" r="4.5" fill="#6f86b3" />
        </g>
      ))}
    </svg>
  );
}
