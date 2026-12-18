# Chỉnh Tai Nghe 0.2 — EQ + nhiều hãng tai nghe (kế hoạch 18/12/2026)

Yêu cầu: (1) chỉnh EQ cho Air6 HS; (2) dùng được cho mọi tai nghe Bluetooth, trước mắt thêm Samsung Galaxy Buds Pro.

## Sự thật cần biết
- "Mọi tai nghe" không làm được trọn: mỗi hãng một giao thức riêng. Làm 2 lớp:
  - **Lớp chung (mọi tai nghe Bluetooth):** danh sách tai nghe đã ghép, trạng thái nối, % pin do Windows báo (thuộc tính pin của thiết bị Bluetooth, có ở tai nghe hỗ trợ HFP/BLE battery), nút mở Cài đặt Bluetooth.
  - **Bộ điều khiển theo hãng:** SoundPEATS (đã có), Samsung Galaxy Buds Pro (mới). Hãng khác thêm sau theo cùng khuôn (Soundcore, Sony, Nothing… đều có dự án mã nguồn mở đã giải mã).
- EQ cho tai nghe không có bộ điều khiển: phải xử lý âm thanh trên Windows (vd Equalizer APO). Ngoài phạm vi 0.2.

## Kiến trúc Rust
```
src-tauri/src/tai_nghe/
  mod.rs          cửa: TrangThai (thêm hang, kha_nang, eq), Lenh, khoi_dong
  ket_noi.rs      giữ nguyên (Winsock RFCOMM theo UUID) + thêm liet_ke_thiet_bi() trả mọi thiết bị âm thanh đã ghép
  dieu_khien.rs   luồng nền chung: chọn thiết bị → chọn bộ điều khiển → phiên đọc/ghi; không biết gì về byte
  hang/mod.rs     trait BoDieuKhien { nhan_dien(ten) ; uuid() ; get_ban_dau() ; tach(&mut self, &[u8]) -> Vec<SuKien> ; dung_lenh(&Lenh) -> Result<Vec<Vec<u8>>> ; kha_nang() -> KhaNang }
  hang/soundpeats.rs  = khung.rs hiện tại + EQ 0E 02 (giữ danh sách trắng, giữ test)
  hang/galaxy_buds.rs khung FD..DD + CRC16/XMODEM, giải mã 0x60/0x61, lệnh theo GIAO-THUC-GALAXY-BUDS-PRO.md
```
- `KhaNang` (gửi sang React): danh sách công tắc (khóa, tên, mô tả, cảnh báo), chế độ chống ồn (nếu có), EQ (`khong` | `preset{ds}` | `tuy_chinh{band, min, max, preset}`), phím cảm ứng (danh sách cử chỉ + hành động), tìm tai nghe (có/không), pin hộp (có/không).
- React vẽ theo `KhaNang`, không viết cứng theo hãng. Module mới `src/modules/eq/`, `src/modules/chong-on/`, màn chọn tai nghe khi có nhiều thiết bị.

## EQ SoundPEATS Air6 HS (S14) — dữ liệu `thiet-ke/eq-s14.json`
- Khung mỗi band: `FF 04 00 0A 00 1D 0E 02` + 10 byte `[số band, thứ tự từ 1, master dB×60 (i16 BE), Hz×3 (u16 BE), gain dB×60 (i16 BE), Q×4096 (u16 BE)]`, cắt phần lẻ.
- Gửi 16 band mỗi lần: 8 band "classic" cố định (`fixed_bands`) rồi 8 band người dùng (`bands`: 62, 125, 250, 500, 1k, 2k, 4k, 8k Hz, Q 1,8; preset có Q riêng). Master −3,5 dB (= `FF 2E`). Người dùng chỉnh ±6 dB, bước 1 dB.
- 12 preset: Classic (mặc định, 8 band người dùng = 0), Treble enhancement, Bass boost, Bass reduction, Rock&roll, Popular, Electronic, Folk, Classical Music, ACG, HIFI, Book Whisper → đặt tên tiếng Việt.
- EQ chỉ ghi, không đọc lại được → lưu đường cong cuối cùng vào file cài đặt của app (`%APPDATA%\vn.giaovienplus.tainghe\eq.json`), hiện lại khi mở app. Kiểm xem tai nghe có giữ EQ sau khi tắt/mở; nếu không thì tự gửi lại khi nối.
- Danh sách trắng: chỉ cho vendor `00 1D` + `0E 02`, đúng 16 band, kiểm giới hạn (20–20000 Hz, gain −12…+12 dB, Q 0,1–15) trước khi dựng khung.
- Thử máy thật: gửi preset Classic trước (là âm gốc của hãng), xem log có khung xác nhận không (H3 trả `0F 81 01`), rồi thử Bass boost, nghe thử, trả về Classic.

## Việc còn treo của 0.1
- Thử LDAC (`03 39`) và Tìm tai nghe (`03 3A/3B`, phải tháo tai nghe khỏi tai) khi Air6 HS nối lại laptop.
- Tắt "Nối 2 máy" làm tai nghe bỏ laptop (giữ điện thoại) — đã thêm cảnh báo riêng khi tắt.

## Thứ tự làm
1. Tách `khung.rs` thành `hang/soundpeats.rs` + trait, chạy lại 9 test, app chạy y như cũ (thử lại game mode).
2. EQ SoundPEATS + module React `eq` + lưu file; thử máy thật.
3. Lớp chung: liệt kê tai nghe, pin Windows, màn chọn tai nghe.
4. Galaxy Buds Pro: ghép với laptop, in log 0x61, viết bộ giải mã có test, rồi từng lệnh (EQ preset, chống ồn, khóa cảm ứng, phím, tìm).
5. Chụp màn, chấm theo UI-CHUAN, cập nhật CLAUDE.md, nhật ký.
