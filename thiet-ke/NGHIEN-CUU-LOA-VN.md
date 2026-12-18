# Nghiên cứu: loa Bluetooth phổ biến ở Việt Nam (500k–3 triệu) và giao thức để thêm vào app (18/12/2026)

**Cách làm:** giao cùng một đề cho ChatGPT web (6.2 Sol, mức Cao, có tìm web) và Gemini web (Hydrogen, có tìm web); rồi em **tự đọc tận nguồn** phần giao thức (OpenSCQ30 và nhánh fork Boom 3i, PairFree, Gadgetbridge, QuickBuds) và **đọc chỉ-đọc cache SDP trong Registry** của chiếc Boom 3i đang ghép với S14.
**Độ tin:** giá, lượt bán, độ phổ biến là của AI, **em chưa tự mở từng trang kiểm**. Giao thức Soundcore đã kiểm tận nguồn. Phần LG và JBL: không tìm được tài liệu công khai nào.
**Đã giữ luật:** không mở kênh, không gửi lệnh tới loa nào. Chỉ đọc thuộc tính Windows và cache SDP.

## Kết luận
1. **Boom 3i (thầy có sẵn) làm được ngay, rủi ro thấp.** Có người đã giải mã và viết driver (OpenSCQ30, nhánh fork `codex/boom3i-d5100`): đọc pin/firmware/serial, BassUp, EQ 4 kiểu + 9 dải tự chỉnh, đèn (bật/tắt, độ sáng, 10 hiệu ứng). Khung lệnh **giống hệt tai nghe Soundcore** (`08 EE`, tổng 8 bit) nên chung một lớp với đợt Soundcore tai nghe. UUID đã **khớp thật** với loa của thầy (xem phần 3).
2. **LG XBOOM Go PL5: chưa ai công bố gì.** Không có repo, không có UUID, không biết RFCOMM hay BLE. Phải tự khảo sát: ghép loa vào S14 rồi đọc cache SDP (không mở kênh), và/hoặc bắt log HCI từ điện thoại Samsung. Đừng thử lệnh của soundbar LG lên PL5.
3. **Soundcore là hãng loa duy nhất có tài liệu mở đáng kể** (Motion+ A3116 đã hỗ trợ chính thức trong OpenSCQ30; Motion 300 "Highly supported" trong Gadgetbridge; Boom 3i, Boom Go 3i, Boom 2 có gói trạng thái và driver trong PR/fork chưa merge).
4. **JBL, Marshall, Sony, Tronsmart, Xiaomi, Edifier: chưa có nguồn nào em kiểm được.** JBL Go/Clip/Flip/Charge dùng BLE (theo AI, chưa kiểm) → cần lớp BLE GATT trước. Xiaomi Sound Pocket/Outdoor, Edifier MP230, Sony XB100 gần như không có app điều khiển sâu → bỏ qua.
5. **Đề xuất:** đợt tới làm "Soundcore loa" (Boom 3i trước, đọc rồi mới ghi), song song khảo sát PL5 bằng cách chỉ-đọc. Lớp BLE để sau.

## Mẫu loa phổ biến (giá/độ phổ biến là của AI, chưa kiểm)
Mức: **A** có người thử đúng mẫu; **B** có mã lệnh đúng mẫu chưa thử đủ; **C** chỉ manh mối; **—** không có app điều khiển hoặc chưa rõ.
Mức dưới đây là **mức em chấm lại sau khi đọc nguồn**, không lấy nguyên của AI.

| Mẫu | Giá VN (triệu) | Dấu hiệu phổ biến (theo AI) | Kênh | Mức | Nguồn em đã đọc |
|---|---|---|---|---|---|
| **Soundcore Boom 3i (D5100)** | 2,69–2,89 (ChatGPT) / 1,5–2,5 (Gemini): lệch | Anker Official Shopee; **thầy có sẵn** | RFCOMM vendor `…7d5100` | **A** đọc, **B** ghi | OpenSCQ30 #315 + fork, Registry máy thầy |
| Soundcore Boom Go 3i (D5103) | 1,65 | Lazada 58 lượt bán | RFCOMM `…7d5103` | B (đọc) | OpenSCQ30 #452 + fork riêng |
| Soundcore Boom 2 (A3138) / Boom 2 Plus (A3134) | ~2,0 | listing Shopee đã hết hàng | RFCOMM | B (đọc) | OpenSCQ30 #360, PR #475, PR #437 |
| Soundcore Motion+ (A3116) | 2,7–3,4 | Shopee, Lazada nhiều listing | RFCOMM, **không kiểm tổng** | **A** | OpenSCQ30 (hỗ trợ chính thức), Gadgetbridge "Mostly" |
| Soundcore Motion 300 | 1,6–2,6 | Metric: 179 lượt bán | chưa xác nhận kênh | A (Gadgetbridge "Highly") | Gadgetbridge PR #3968 |
| Soundcore Motion Boom Plus / Motion Boom | — | — | RFCOMM | C/B | OpenSCQ30 #280, PR #468 (A3118) |
| JBL Go 4 / Go 5 / Clip 5 | 0,9–1,6 | ĐMX: Go 4 17k, Clip 5 6,2k, Go 5 3,9k lượt bán | BLE (AI nói, chưa kiểm) | C | không tìm thấy tài liệu |
| JBL Flip 6 / Flip 7 / Charge 5 | 2,4–3,3 | ĐMX: Flip 6 7,1k, Charge 5 13,4k | BLE (AI nói) | C | ChatGPT xếp A cho Flip 7/Charge 5 nhờ "JBLControl/OpenJBL": **em không tìm thấy repo nào tên đó** → không tin |
| **LG XBOOM Go PL5** | 1,5–1,8 | CellphoneS 26 đánh giá; Hà Linh Audio 1,1k+ đánh giá (Gemini) | **chưa biết** | **C** | chỉ trang LG |
| LG XBOOM Go PL7 / XG5 | ~2,0 | CellphoneS 41 đánh giá | chưa biết | C | — |
| Sony SRS-XB100 / ULT Field 1 | 1,1–2,3 | ĐMX: XB100 5,6k lượt bán | chưa biết | C | hai AI trái nhau về việc có app (Music Center) |
| Tronsmart T7/T8/Bang | 0,7–2,2 | Metric: T7/T8 2,1k lượt bán (gộp listing) | chưa biết | C | không tìm thấy |
| Marshall Willen II/Emberton | 2,7–4,3 | review VN, Shopee | BLE (AI nói) | C | không tìm thấy |
| Bose SoundLink Micro | 2,5–3,0 | Lazada 246 lượt bán | RFCOMM/BLE (AI nói) | C | PairFree/bosectl chỉ làm tai nghe |
| Xiaomi Sound Pocket/Outdoor, Edifier MP230 | 0,5–2,7 | ĐMX: Pocket 33k, Outdoor 41k lượt bán | A2DP/AVRCP | — | không có app điều khiển sâu |

**Hai AI khác nhau:** ChatGPT tìm đúng #315 (Boom 3i), có lượt bán từng mẫu, nhưng khai "OpenJBL/JBLControl" mà em không kiểm chứng được và trả lời bị lỗi tải ở phần cuối (lộ trình). Gemini **nhầm** Boom 3i với Boom Go 3i (#452) và đưa UUID `…7b3116` (là của Motion+ A3116, không phải Boom 3i), giá lệch; nhưng khuyên đúng: bắt log HCI để lấy UUID/lệnh PL5.

## Giao thức theo hãng (loa)
| Hãng | Kênh | Khung | Nguồn (giấy phép) | Đã kiểm |
|---|---|---|---|---|
| Soundcore loa mới (Boom 3i, Boom Go 3i, Boom 2) | RFCOMM, UUID riêng `0cf12d31-fac3-4553-bd80-d6832e7` + `<mã>` (`d5100`, `d5103`) | `08 EE 00 00 00 <lệnh 2B> <độ dài u16 LE, cả khung> <body> <tổng 8 bit>`; loa trả `09 FF 00 00 01 …` | OpenSCQ30 (GPL-3.0), fork icdmkg2 (không thấy giấy phép riêng, là fork GPL-3.0), QuickBuds docs | Có: đọc mã nguồn + test trong fork |
| Soundcore Motion+ (A3116) | RFCOMM, UUID cố định | cùng khung nhưng **không kiểm tổng** | OpenSCQ30 `a3116.rs` | Có |
| Soundcore Motion 300 | chưa rõ | chưa rõ | Gadgetbridge (AGPL-3.0, chỉ đọc thông tin) | Chỉ trang tính năng |
| JBL loa | BLE (AI nói) | chưa rõ | PairFree ghi nhận JblTray (MIT) cho **tai nghe** Tune Flex 2 | Không có tài liệu loa |
| LG XBOOM | chưa biết | chưa biết | không có | — |

Nguồn khác em tìm được nhưng **không phải** loa đang xét: Logitech UE Boom (RFCOMM, `countableSet/ue-boom-re`, `skilo-sh/Reversing-UE-Boom`), Bose Soundlink (`pybose`), Nubert, Razer Nommo. Gadgetbridge mục "Speakers" chỉ có Anker 2 mẫu, Sinilink/XinYi 1, Teufel 1; PairFree có vài loa Skullcandy, Audio-Technica, Teufel, không có JBL/Soundcore/LG loa.

## Soundcore Boom 3i (D5100) — loa thầy có sẵn
**Nhận diện (đọc từ Windows, chỉ đọc):** tên "soundcore Boom 3i", địa chỉ `F4:9D:8A:xx:xx:xx`, VID `0x03E0` / PID `0x2835` (VIDSource 1), lớp thiết bị `0x240414`; Windows chỉ liệt kê A2DP sink, AVRCP, không thấy SPP `1101`. **Mã mẫu Soundcore là D5100** (trang hỗ trợ Soundcore ghi D5100, không phải A3394 như ChatGPT/Gemini đoán).

**Dịch vụ RFCOMM trong cache SDP (Registry `BTHPORT\Parameters\Devices\<địa chỉ>\CachedServices`, đã giải mã):**
| Bản ghi | UUID | Kênh RFCOMM | Ghi chú |
|---|---|---|---|
| `00010007` | `0cf12d31-fac3-4553-bd80-d6832e7d5100` | **2** | tên dịch vụ "serial port"; **khớp `D5100_RFCOMM_UUID` của fork** |
| `00010008` | `0cf12d31-fac3-4553-bd80-d6832e7c5100` | 3 | khớp UUID dự phòng `C5100` của fork |
| `0001000c` | `df21fe2c-2515-4fdb-8886-f12c4d67927c` | 7 | chưa nhận ra (em chưa tra); **không dùng** |
→ Kết nối: chọn theo UUID `…7d5100` (đúng cách app đang làm: port 0 + UUID, để Windows tự tra SDP), dự phòng `…7c5100`. Không hardcode kênh.

**Khung lệnh (đã kiểm với test của fork, `d5100.rs`):**
- Gửi: `08 EE 00 00 00 <lệnh 2B> <độ dài LE tính cả khung> <body> <tổng 8 bit các byte trước nó>`.
- Ví dụ có trong test fork: BassUp tắt `08 EE 00 00 00 02 84 0B 00 00 87`, bật `… 00 01 88`; đèn tắt `08 EE 00 00 00 0E 08 0B 00 00 17`, bật `… 00 01 18`.
- Đọc trạng thái (`01 01`, body rỗng): `08 EE 00 00 00 01 01 0A 00 02` (em tự tính theo quy tắc, trùng với ChatGPT; chưa có trong test fork).

**Lệnh đọc** (một khung trạng thái trả về, mã `01 01`, ~280 byte; vị trí tính từ đầu body):
| Vị trí | Nội dung | Mức |
|---|---|---|
| `[1]` | pin **0–5 bậc** (không phải %) | A: gói thật có `5` |
| `[7..12]` | firmware ASCII (gói mẫu: `01.28`) | A |
| `[12..29]` | serial ASCII | A |
| `[29]` | BassUp 0/1 | B |
| `[35]` | EQ: `00` Treble Boost, `01` Voice, `02` Balanced, `03` Signature, `FE` tự chỉnh | B |
| `[36,39,…,60]` (cách 3) | 9 dải EQ (80, 150, 300, 600, 1,2k, 2,5k, 5k, 9k, 13k Hz); byte `0x78` = 0 dB, mỗi 0,1 dB = 1 đơn vị, ±8 dB | B |
| `[67]` hiệu ứng đèn 0–9 (Neon Night, Romantic Stroll, Euphoric Dance, Combo, Color Loop, Intimate, Starry Sky, Energy, Laid Back, Campfire Vibes); `[68]` độ sáng 0–100; `[69]` đèn bật/tắt | B |

**Lệnh ghi** (tác giả fork báo đã làm theo gói của app chính hãng; em chưa thấy ai khác thử lại):
| Chức năng | Lệnh | Body |
|---|---|---|
| BassUp | `02 84` | `00`/`01` |
| EQ có sẵn / tự chỉnh | `02 88` | 4 body cố định cho 4 kiểu (có trong fork); tự chỉnh `FE <mask hi> <mask lo> <gain> <mã dải> 0A` … |
| Đèn bật/tắt | `0E 08` | `00`/`01` |
| Độ sáng đèn | `0E 05` | `00`–`64` |
| Hiệu ứng đèn | `0E 07` | body mỗi hiệu ứng (mã hiệu ứng + màu) — nên lấy từ chính gói trạng thái loa trả, đúng cách fork làm |

**Cấm (không đưa vào danh sách trắng):** báo động khẩn cấp (Emergency Alarm), **Buzz Clean** (rung đẩy nước), cập nhật firmware, khôi phục gốc. Opcode các lệnh này **chưa ai công bố** (fork cố ý bỏ qua) → chỉ cần giữ danh sách trắng đúng 5 lệnh trên là không gửi nhầm được. PartyCast/TWS, tự tắt, âm báo, phím tùy chỉnh: chưa có opcode, để sau.

**Mức chắc chắn:** đọc trạng thái = cao (gói mẫu thật từ người dùng Boom 3i + khung trùng họ Soundcore đã kiểm); ghi = trung bình (một nguồn duy nhất). **Thầy có loa nên thử được thật**: đọc trước, rồi mỗi lần ghi một lệnh vô hại (BassUp hoặc độ sáng đèn), đọc lại, trả như cũ.
Lưu ý: Boom Go 3i (D5103) khác: pin 0–100 %, 15 hiệu ứng đèn, UUID `…7d5103`; đừng gộp vào cùng hồ sơ.

## LG XBOOM Go PL5 — chưa có gì để dùng
- **Biết chắc (trang LG, qua ChatGPT):** mã PL5/PL5W, Bluetooth 5.0, 20 W, SBC + AAC, có "Auto Music Play" qua BLE, Multipoint 2 máy, app "LG XBOOM" (Android/iOS), có FOTA. Tính năng app: chế độ Standard/Sound Boost, đèn (Party/Water/Forest/JellyBean), tắt đèn, âm beep, tự tắt, Dual/Multi Party Link (với PL7). Không có EQ nhiều dải.
- **Không tìm thấy:** UUID, kênh (RFCOMM hay BLE GATT), khung, mã lệnh, bất kỳ repo GitHub nào. Em đã thử tìm trên GitHub, Gadgetbridge, PairFree: không có. ChatGPT và Gemini cùng thừa nhận chưa có.
- **PL5 chưa ghép vào S14** nên em chưa đọc được gì từ máy. (Máy đang ghép loa "BT-Speaker", "NEX-FX9", "APORO T28"… nhưng không phải PL5.)
- **Cách khảo sát an toàn, đúng thứ tự:**
  1. Ghép PL5 vào S14, rồi đọc cache SDP trong Registry (như đã làm với Boom 3i, chỉ đọc, không mở kênh) và nghe thụ động bằng nút "Gửi thông tin thiết bị" của app → biết có UUID riêng/SPP hay không.
  2. Nếu không có RFCOMM hãng: dùng nRF Connect (điện thoại) xem dịch vụ BLE.
  3. Bật HCI snoop log trên S24, mở app LG XBOOM, đổi **từng** thứ một (Sound Boost, đèn, beep, tự tắt, đọc pin), xuất log, mở Wireshark lọc `btrfcomm` hoặc `btatt`.
  4. Chỉ **đọc** (pin, trạng thái) khi thử đầu; ghi chỉ mở sau khi đối chiếu với log app hãng.
- **Cấm vĩnh viễn:** FOTA/Upgrade Manager, mọi lệnh chưa rõ, bootloader, khôi phục gốc, lệnh của soundbar LG (khác chip/giao thức).

## Lộ trình đề xuất
**Phạm vi (thầy chốt 18/12/2026): chỉ nghiên cứu, chưa cho loa vào bản mới. "Để build và phát hành xong bản hỗ trợ tai nghe chạy ổn định đã." Mọi đợt L1–L5 dưới đây chỉ bắt đầu SAU khi bản phát hành tai nghe ổn định.**

| Đợt | Việc | Cỡ | Thử thật? |
|---|---|---|---|
| **L1** | **Soundcore loa (Boom 3i):** `hang/soundcore.rs` dùng chung khung `08 EE` với đợt 1c (tai nghe Soundcore); riêng loa: pin 5 bậc, BassUp, EQ 4 kiểu + 9 dải, đèn (công tắc, độ sáng, 10 hiệu ứng). Bước 1 chỉ đọc; bước 2 mở 5 lệnh ghi sau khi thử trên loa thầy | Vừa | **Có (loa của thầy)** |
| **L2** | Khảo sát PL5 chỉ-đọc (ghép + cache SDP + báo cáo thiết bị), rồi HCI snoop log từ S24; viết `thiet-ke/GIAO-THUC-LG-XBOOM.md` | Nhỏ–vừa | Có (cần ghép loa PL5) |
| L3 | Mở rộng Soundcore: Motion+ (A3116, không kiểm tổng), Motion 300, Boom Go 3i, Boom 2 (đang chờ merge/ít người thử; chỉ đọc) | Vừa | Cần người có máy |
| L4 | **Lớp BLE GATT** (WinRT) + JBL Go/Clip/Flip/Charge, Marshall | Lớn | Cần người có máy, **chưa có tài liệu**: phải bắt log trước |
| L5 | Sony, Tronsmart, Bose loa | Lớn, dần dần | Theo báo cáo người dùng |

## Đã làm trong app (18/12/2026, thầy bảo đưa loa vào)
- **Soundcore loa:** `hang/soundcore_loa.rs` + khung chung `soundcore_khung.rs`. Boom 3i: đọc pin (bậc, 20%/bậc), firmware, BassUp, kiểu EQ, đèn; Boom Go 3i và Motion+: chỉ pin + firmware. Ghi Boom 3i (BassUp, 4 kiểu EQ, đèn bật/tắt/độ sáng/hiệu ứng) đã **thử trên loa thật 18/12/2026**: cả 5 lệnh qua, thầy nghe/nhìn loa đổi, app đọc lại khớp (độ sáng 31, 96, 0, 50, 1; kiểu EQ 1, 2, 3, 0; hiệu ứng 4 và 2; BassUp 0 và 1), đã trả về như cũ. Pin chưa đối chiếu (loa báo 1/5 lúc thử).
- **JBL, LG, Sony, Tronsmart, Marshall, Boom 2:** không có giao thức đáng tin nên không điều khiển. App nhận là loa nhờ Class of Device (hình loa, tên, pin Windows báo) và hiện thẻ "Gửi thông tin". Phần còn thiếu: lớp BLE GATT (JBL, Marshall), khảo sát PL5 (LG), giao thức Boom 2 (A3138/A3134 chỉ có gói trạng thái, chưa có vị trí byte).
- **Chưa làm:** EQ tự chỉnh 9 dải, màu đèn tùy chỉnh, tự tắt, PartyCast/TWS, xem giao diện trên máy thật.

## Chưa biết
- Giá và lượt bán: chưa tự kiểm từng trang; hội nhóm Facebook không lấy được số liệu.
- Ghi lệnh Boom 3i chỉ có một nguồn (tác giả fork); chưa rõ firmware nào đã thử (gói mẫu của họ là `01.28`; Windows không cho đọc firmware của loa thầy mà không mở kênh).
- Dịch vụ `df21fe2c-…-f12c4d67927c` (kênh 7) của Boom 3i dùng làm gì.
- Chi tiết mã lệnh ghi hiệu ứng đèn và EQ tự chỉnh: lấy từ test của fork khi viết code (không chép code, chỉ lấy mã lệnh/vị trí byte; OpenSCQ30 là GPL-3.0 cùng giấy phép với app mình nên ghi nguồn là đủ).
- Mọi thứ về JBL, Marshall, Sony, Tronsmart, Bose loa: chỉ là lời AI.

## Nguồn đã đọc
- OpenSCQ30 (GPL-3.0): https://github.com/Oppzippy/OpenSCQ30 — README (danh sách mẫu), `lib/src/devices/soundcore/a3116.rs`, issue #315 (Boom 3i), #452 (Boom Go 3i), #360 (Boom 2), #280 (Motion Boom Plus), PR #468, #475, #437.
- Fork Boom 3i: https://github.com/icdmkg2/OpenSCQ30/tree/codex/boom3i-d5100 — `lib/src/devices/soundcore/d5100.rs` (UUID, lệnh, vị trí byte, gói thử).
- Fork Boom Go 3i (chỉ đọc bảng trạng thái trong issue #452): https://github.com/dzungtvd/OpenSCQ30/tree/feat/soundcore-d5103
- QuickBuds `SOUNDCORE-PROTOCOL.md` (khung `08 EE`): https://github.com/spizganed/QuickBuds/blob/main/docs/SOUNDCORE-PROTOCOL.md
- PairFree (GPL-3.0-or-later): https://github.com/Omega-Destroyer/PairFree — README, `docs/jbl/PROTOCOL.md`, `docs/soundcore/PROTOCOL.md` (không có loa Soundcore/JBL/LG).
- Gadgetbridge (AGPL-3.0, chỉ đọc thông tin): https://gadgetbridge.org/gadgets/speakers/ và `/anker/`.
- Trang hỗ trợ Soundcore Boom 3i (mã D5100): https://service.soundcore.com/article-description/soundcore-Boom-3i-FAQ
- Trang LG PL5: https://www.lg.com/us/speakers/lg-pl5-portable-bluetooth-speaker
- Logitech UE Boom (tham khảo phương pháp): https://github.com/countableSet/ue-boom-re
- Máy S14: `Get-PnpDevice`, `Get-PnpDeviceProperty` và Registry `HKLM\SYSTEM\CurrentControlSet\Services\BTHPORT\Parameters\Devices\<địa chỉ>\CachedServices` (chỉ đọc).
- Cuộc trò chuyện gốc: ChatGPT "Nghiên cứu loa Bluetooth Việt Nam", Gemini "Giao thức Loa Bluetooth" (trong tài khoản của thầy).
