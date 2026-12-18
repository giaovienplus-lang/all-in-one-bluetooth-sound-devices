import { useId } from "react";

/** Hình minh họa chung: hai tai nghe nhét tai tròn, ánh bạc xanh nhạt; dùng cho mọi hãng. */
export function HinhTaiNghe({ size = 68 }: { size?: number }) {
  const id = useId();
  const bac = `bac${id}`;
  const nen = `nen${id}`;
  return (
    <svg className="hinh-tai-nghe" width={size} height={size} viewBox="0 0 68 68" aria-hidden="true">
      <defs>
        <linearGradient id={nen} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#2a3f66" />
          <stop offset="1" stopColor="#16233e" />
        </linearGradient>
        <radialGradient id={bac} cx="0.35" cy="0.3" r="0.85">
          <stop offset="0" stopColor="#f4f8ff" />
          <stop offset="0.55" stopColor="#b9c9e6" />
          <stop offset="1" stopColor="#7d93bd" />
        </radialGradient>
      </defs>
      <rect width="68" height="68" rx="18" fill={`url(#${nen})`} />
      <g transform="translate(6 12)">
        <rect x="16" y="22" width="8" height="22" rx="4" fill="#9fb1d3" />
        <circle cx="16" cy="18" r="13" fill={`url(#${bac})`} />
        <circle cx="12" cy="13" r="4" fill="#fff" opacity=".45" />
      </g>
      <g transform="translate(24 12)">
        <rect x="14" y="22" width="8" height="22" rx="4" fill="#8aa0c8" />
        <circle cx="26" cy="18" r="13" transform="translate(-4 0)" fill={`url(#${bac})`} />
        <circle cx="19" cy="13" r="4" fill="#fff" opacity=".45" />
      </g>
    </svg>
  );
}
