# Chỉnh Tai Nghe — kế hoạch bản đầu (0.1.0, 18/12/2026)

App Windows nhỏ (Tauri 2 + React) điều khiển tai nghe SoundPEATS qua cổng SPP, nằm ở khay hệ thống.
Máy thử: SoundPEATS Air6 HS, firmware `S14_20250815_v0.4.3`. Giao thức đã đo: `thiet-ke/GIAO-THUC-AIR6HS.md`.

## Phạm vi bản đầu
1. Pin trái / phải / hộp (3 ô số), cập nhật 60 giây một lần; chữ gợi ý ở biểu tượng khay.
2. Công tắc: chế độ chơi game, nối cùng lúc 2 máy, âm thanh vòm, tự bù âm theo âm lượng, khóa cảm ứng, LDAC.
3. Phím cảm ứng: 8 cử chỉ, chọn hành động cho từng cử chỉ.
4. Tìm tai nghe: cho bên trái/phải kêu bíp, có nút dừng.
5. Tự tìm và tự kết nối lại khi tai nghe bật/tắt hoặc kênh bị đóng.
Chưa làm: EQ (chưa biết lệnh của S14), cập nhật firmware (không bao giờ), khởi động cùng Windows, bộ cài.

## Công nghệ (giống `quet-o`)
- React 19.3.1, Vite 8.3.5, TypeScript 6.0.3, `@tauri-apps/api` 2.12.4, `@tauri-apps/cli` 2.12.4, `@fontsource/be-vietnam-pro` 5.3.0, `@vitejs/plugin-react` 6.1.2.
- Rust edition 2024, `tauri = { version = "2", features = ["tray-icon"] }`, `tauri-plugin-single-instance` 2.5.x, `serde`, `serde_json`,
  `windows-sys = 0.59` với `Win32_Foundation`, `Win32_Devices_Bluetooth`, `Win32_Networking_WinSock`.
- Vite cổng **1450** (1420 Trợ Lý, 1430 Xếp TKB, 1440 Quét Ổ). identifier `vn.giaovienplus.tainghe`, productName "Chỉnh Tai Nghe".
- Một bản chạy (single-instance: mở lần hai thì hiện cửa sổ bản đang chạy), vì chỉ một chương trình giữ được kênh SPP.

## Giao thức (tóm tắt, chi tiết trong GIAO-THUC-AIR6HS.md)
- Khung: `FF 04 00 <len> 00 0A <op> <fid> [payload]`, len = số byte payload, big-endian, không checksum.
- Gửi: op `03`. Trả lời: op `83`, payload `[status=00, giá trị]`. Riêng:
  - `83 09` (firmware): payload là chữ ASCII, có thể có hoặc không có byte `00` đầu → bỏ byte 00 đầu nếu có.
  - `83 AA` (phím): S14 trả 16 byte = 8 cặp `[cử chỉ, hành động]` KHÔNG có status. Nếu độ dài lẻ thì byte đầu là status, bỏ đi.
- Tai nghe KHÔNG trả lời lệnh SET → sau SET đợi ~500 ms rồi GET lại để xác nhận.
- Tai nghe có thể tự gửi khung không hỏi (vd bật game mode → tự gửi `83 57 00 00` spatial tắt, `83 27 00 00` chưa rõ) → bộ đọc phải nhận mọi khung bất kỳ lúc nào.
- Ghi cách nhau ≥ 50 ms. Pin `FF` (255) = không đọc được (đang sạc/trong hộp) → hiện "—".
- Bật/tắt LDAC hoặc nối 2 máy có thể làm kênh đóng sau 3–4 giây → tự kết nối lại.

| Khóa (dùng giữa Rust ↔ React) | GET | SET | Giá trị |
|---|---|---|---|
| `choi_game` | 0E | 0F | 0/1 |
| `noi_hai_may` | 14 | 15 | 0/1 |
| `am_thanh_vom` | 57 | 58 | 0/1 |
| `bu_am` (dynamic EQ) | 31 | 32 | 0/1 |
| `khoa_cam_ung` | 12 | 13 | 0/1 |
| `ldac` | 38 | 39 | 0/1 |
| pin trái / phải / hộp | 06 / 07 / 23 | — | % |
| firmware | 09 | — | chữ |
| phím cảm ứng | AA | AB `[cử chỉ, hành động]` (một cặp mỗi khung) | |
| tìm tai nghe | — | 3A trái / 3B phải, `01` kêu / `00` dừng | |

**Danh sách trắng:** Rust chỉ được gửi GET ở bảng trên và SET `0F 15 58 32 13 39 AB 3A 3B`. Cấm tuyệt đối `03 05` (khôi phục gốc), `03 16` (khởi động lại), mọi lệnh OTA/firmware, mọi lệnh EQ (`00 1D`).

Cử chỉ: 1 chạm 1 lần trái, 2 chạm 1 lần phải, 3 chạm 2 lần trái, 4 chạm 2 lần phải, 5 chạm 3 lần trái, 6 chạm 3 lần phải, 7 giữ trái, 8 giữ phải.
Hành động: 0 mặc định của tai nghe (CHƯA KIỂM: có thể là "không làm gì"), 1 tăng âm lượng, 2 giảm âm lượng, 3 phát/dừng nhạc, 4 bật/tắt chế độ game, 5 bài trước, 6 bài sau, 7 đổi chế độ chống ồn (Air6 HS không có ANC → không hiện), 8 trợ lý giọng nói.

## Kết nối trên Windows (Rust, không cần biết số kênh)
- Tìm tai nghe: `BluetoothFindFirstDevice/NextDevice` (fReturnAuthenticated, fReturnRemembered, fReturnConnected = 1, fIssueInquiry = 0), lấy thiết bị có tên bắt đầu bằng `SOUNDPEATS` (không phân biệt hoa thường), ưu tiên thiết bị `fConnected`.
- Mở kênh: `WSAStartup` → `socket(AF_BTH=32, SOCK_STREAM, BTHPROTO_RFCOMM=3)` → `connect` với `SOCKADDR_BTH { addressFamily: AF_BTH, btAddr, serviceClassId: SerialPortServiceClass_UUID (00001101-0000-1000-8000-00805F9B34FB), port: 0 }`. port = 0 → Windows tự tra SDP theo serviceClassId.
- `SO_RCVTIMEO` 250 ms để vòng đọc không treo; `recv` trả 0 hoặc lỗi khác timeout → kênh đóng → quay lại tìm.

## Kiến trúc
Rust (`src-tauri/src/`):
- `tai_nghe/khung.rs` — dựng khung, tách luồng byte thành khung, giải mã trả lời. Thuần, có test bằng byte đo thật.
- `tai_nghe/ket_noi.rs` — tìm thiết bị đã ghép, mở/đọc/ghi socket RFCOMM (unsafe FFI gói gọn ở đây).
- `tai_nghe/dieu_khien.rs` — luồng nền: vòng tìm → kết nối → GET ban đầu → đọc + nhận lệnh qua kênh mpsc → GET pin mỗi 60 s → mất kết nối thì tìm lại (3 s/lần). Giữ `TrangThai` (Mutex), có thay đổi thì emit sự kiện `trang-thai` và cập nhật chữ gợi ý khay.
- `tai_nghe/mod.rs` — cửa: `TrangThai`, `Lenh`, `khoi_dong(app) -> Sender<Lenh>`.
- `khay.rs` — biểu tượng khay: chữ gợi ý "Trái 100% · Phải 100% · Hộp 53%" (hoặc "Chưa kết nối tai nghe"), bấm trái mở cửa sổ, menu "Mở cửa sổ" / "Thoát". Bấm ✕ cửa sổ = ẩn xuống khay.
- `lib.rs` — lệnh Tauri: `lay_trang_thai`, `dat_che_do(khoa, bat)`, `dat_phim(cu_chi, hanh_dong)`, `tim_tai_nghe(ben, bat)`, `ket_noi_lai`.

`TrangThai` (serde, camelCase sang JS):
`{ ketNoi: "dang-tim" | "khong-thay" | "dang-ket-noi" | "da-ket-noi" | "loi", ten, diaChi, firmware, pinTrai, pinPhai, pinHop (null nếu chưa có / 255), cheDo: { choi_game, noi_hai_may, ... : bool | null }, phim: [[cuChi, hanhDong]...], loi: string | null }`

React (`src/`, theo module):
- `dung-chung/` — `tauri.ts` (invoke + listen, kiểu `TrangThai`), `HopXacNhan.tsx`, `CongTac.tsx`, `giao-dien.css` (token màu `UI-CHUAN.md`, sáng/tối theo máy).
- `modules/pin/` — 3 ô số pastel + dòng tên máy, trạng thái kết nối, firmware.
- `modules/che-do/` — danh sách nhóm các công tắc, mỗi dòng 1 câu phụ.
- `modules/phim-cam-ung/` — dòng "Phím cảm ứng ›" mở hộp thoại 8 cử chỉ, mỗi cử chỉ chọn hành động.
- `modules/tim-tai-nghe/` — dòng "Tìm tai nghe ›" mở hộp thoại: cảnh báo tháo tai nghe khỏi tai, nút "Kêu bên trái" / "Kêu bên phải" / "Dừng".
- `App.tsx` ghép các module; chưa kết nối thì hiện màn trống có hướng dẫn + nút chính "Kết nối lại".

## Giao diện (theo `CODE/UI-CHUAN.md`, `CODE/NGUYEN-TAC-UX.md`)
- Cửa sổ 440×780, tối thiểu 380×600. Be Vietnam Pro, chữ nội dung ≥ 16 px, nút ≥ 44 px, không emoji, không chữ tiếng Anh (trừ tên riêng như LDAC, SoundPEATS).
- Màu: một màu nhấn xanh `13 116 206`; xanh lá/vàng/đỏ chỉ cho viên trạng thái và số pin (≤ 20% đỏ, ≤ 40% vàng).
- Hộp xác nhận (không dùng `confirm()`): khi bật/tắt "Nối cùng lúc 2 máy" và LDAC (báo kết nối sẽ ngắt vài giây), khi cho tai nghe kêu (nhắc tháo khỏi tai). Công tắc khác đổi ngay, có phản hồi "Đang đổi…" rồi theo giá trị đọc lại.
- Mọi lỗi nói bằng tiếng Việt kèm cách sửa (vd "Không thấy tai nghe SoundPEATS nào đã ghép. Mở hộp tai nghe và kết nối trong Cài đặt Bluetooth của Windows.").
