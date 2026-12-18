/** "5 phút trước", "2 giờ trước", "3 ngày trước", quá 30 ngày thì ghi ngày. */
export function lucTruoc(ms: number | null, bayGio = Date.now()): string {
  if (!ms) return "";
  const phut = (bayGio - ms) / 60_000;
  if (phut < 1) return "vừa xong";
  if (phut < 60) return `${Math.round(phut)} phút trước`;
  const gio = phut / 60;
  if (gio < 24) return `${Math.round(gio)} giờ trước`;
  const ngay = gio / 24;
  if (ngay < 30) return `${Math.round(ngay)} ngày trước`;
  return new Date(ms).toLocaleDateString("vi-VN");
}
