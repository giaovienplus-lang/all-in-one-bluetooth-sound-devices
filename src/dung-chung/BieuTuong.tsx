const HINH = {
  gamepad: "M6 12h4M8 10v4M15 11.5v.01M17.5 13.5v.01M6 7h12a4 4 0 0 1 4 4v3a3 3 0 0 1-5.2 2L15 14H9l-1.8 2A3 3 0 0 1 2 14v-3a4 4 0 0 1 4-4z",
  may: "M3 7a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM8 19h3M9.5 16v3M18 9h2a1.5 1.5 0 0 1 1.5 1.5v7A1.5 1.5 0 0 1 20 19h-2a1.5 1.5 0 0 1-1.5-1.5v-7A1.5 1.5 0 0 1 18 9z",
  vom: "M4 9a8 8 0 0 0 0 6M8 7a11 11 0 0 0 0 10M20 9a8 8 0 0 1 0 6M16 7a11 11 0 0 1 0 10M12 11v2",
  loa: "M4 10v4h4l5 4V6l-5 4zM16.5 9a4 4 0 0 1 0 6",
  loaTat: "M4 10v4h4l5 4V6l-5 4zM16.5 10l4 4M20.5 10l-4 4",
  khoa: "M5 11h14v9H5zM8 11V8a4 4 0 0 1 8 0v3",
  song: "M5 19v-4M10 19v-8M15 19V7M20 19V3",
  tay: "M9 11V5a2 2 0 0 1 4 0v6l3 .5a2 2 0 0 1 1.7 2L17 18a3 3 0 0 1-3 3h-3a3 3 0 0 1-2.4-1.2L5 15.5a1.6 1.6 0 0 1 2.4-2L9 15",
  tim: "M17 11a6 6 0 1 1-12 0 6 6 0 0 1 12 0zM20 20l-4.5-4.5",
  chinhAm: "M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6",
  taiNghe: "M4 15v-3a8 8 0 0 1 16 0v3M4 15h3v5H4zM17 15h3v5h-3z",
  bluetooth: "m7 7 10 10-5 5V2l5 5L7 17",
  mui: "m9 6 6 6-6 6",
  dong: "M6 6l12 12M18 6 6 18",
  chevron: "m6 9 6 6 6-6",
  bangCai: "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z",
  tatAm: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM5.6 5.6l12.8 12.8",
  songAm: "M4 10v4M8 7v10M12 4v16M16 7v10M20 10v4",
  xuyenAm: "M9 8a3 3 0 1 0 6 0 3 3 0 0 0-6 0zM6.5 20a5.5 5.5 0 0 1 11 0M4 8a6 6 0 0 0 0 5M20 8a6 6 0 0 1 0 5",
  nhac: "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
  nguon: "M12 3v8M6.3 6.8a8 8 0 1 0 11.4 0",
  tram: "M5 8v8M9 5v14M13 9v6M17 7v10",
  emDiu: "M3 9c3-3 6 3 9 0s6 3 9 0M3 15c3-3 6 3 9 0s6 3 9 0",
  boi: "M13 2 4 14h7l-1 8 9-12h-7z",
  laLanh: "M12 3l2 6 6 3-6 3-2 6-2-6-6-3 6-3z",
  mic: "M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3zM5 11a7 7 0 0 0 14 0M12 18v3",
  truot: "M3 7h9M16 7h5M3 17h5M12 17h9M14 4v6M10 14v6",
  lienKet: "M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7",
  taiTrai: "M15.5 8A4.5 4.5 0 1 0 12 12.39v5.86a1.75 1.75 0 0 0 3.5 0z",
  taiPhai: "M8.5 8A4.5 4.5 0 1 1 12 12.39v5.86a1.75 1.75 0 0 1-3.5 0z",
  hop: "M4 9a3 3 0 0 1 3-3h10a3 3 0 0 1 3 3v6a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3zM4 11h16M12 11v2",
  thuNho: "M6 12h12",
  nha: "M3 11.5 12 4l9 7.5M5.5 9.5V20h4.5v-5.5h4V20h4.5V9.5",
  nhap: "M12 3v12M7 10l5 5 5-5M5 21h14",
  gui: "M21 3 10 14M21 3l-6.5 18-4-8-8-4z",
  matTroi: "M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10z",
  trang: "M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z",
  them: "M6 12a1 1 0 1 1-2 0 1 1 0 0 1 2 0zM13 12a1 1 0 1 1-2 0 1 1 0 0 1 2 0zM20 12a1 1 0 1 1-2 0 1 1 0 0 1 2 0z",
  doi: "M4 8h14M14 4l4 4-4 4M20 16H6M10 12l-4 4 4 4",
  xong: "M5 12.5l4.5 4.5L19 7",
  luu: "M7 4h10a1 1 0 0 1 1 1v15l-6-4-6 4V5a1 1 0 0 1 1-1z",
  thungRac: "M5 7h14M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2",
} as const;

export type TenBieuTuong = keyof typeof HINH;
export type Mau = "blue" | "green" | "orange" | "red" | "purple" | "pink" | "teal" | "indigo" | "yellow" | "gray";

export function BieuTuong({ ten, size = 20 }: { ten: TenBieuTuong; size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={HINH[ten]} />
    </svg>
  );
}

/** Ô biểu tượng dịu: nền nhạt, biểu tượng màu đậm. */
export function OBieuTuong({ ten, mau }: { ten: TenBieuTuong; mau: Mau }) {
  return (
    <span className={`mac-ic mac-${mau}`}>
      <BieuTuong ten={ten} />
    </span>
  );
}
