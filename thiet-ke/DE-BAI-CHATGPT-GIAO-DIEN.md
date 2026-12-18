# Đề bài gửi ChatGPT web: vẽ mẫu giao diện "Chỉnh Tai Nghe"

Đính kèm khi gửi: `anh-v0.2-galaxy.png` (màn chính hiện tại, Air6 HS), `anh-v0.2-eq.png` (hộp thoại EQ hiện tại).

---

Bạn là nhà thiết kế UI. Hãy vẽ mẫu giao diện (ảnh PNG, đúng tỷ lệ cửa sổ 420×680 px) cho một app Windows nhỏ tên **"Chỉnh Tai Nghe"**. App nằm ở khay hệ thống, mở ra là một cửa sổ dọc nhỏ để điều khiển tai nghe Bluetooth. Ảnh đính kèm là giao diện hiện tại: chủ app thấy nó dài, rối, phải cuộn. Cần bản **tinh gọn, ai nhìn cũng biết dùng**; chức năng ít dùng thì gom vào một chỗ.

Người dùng: giáo viên, không rành máy tính. Toàn bộ chữ trên giao diện bằng tiếng Việt (tên hãng giữ nguyên). Không dùng emoji.

Phong cách (bắt buộc):
- Cảm hứng macOS / iOS Cài đặt: thẻ bo 16 px, khoảng trắng rộng, ít đường kẻ.
- Nền tối xanh navy (#0D121D, thẻ #121A29); bản sáng nền #F9F9FB, thẻ trắng.
- Một màu nhấn xanh dương #0D74CE cho thứ đang bật/đang chọn và nút chính. Xanh lá/vàng/đỏ chỉ cho số pin.
- Biểu tượng nét mảnh; ô biểu tượng nền nhạt 13% cùng màu.
- Font Be Vietnam Pro. Chữ nội dung ≥ 15 px, nút cao ≥ 44 px. Mỗi màn chỉ một nút nổi bật.

Chức năng theo mức dùng:
- **Hằng ngày (màn chính, không phải cuộn):**
  - Tên tai nghe (bấm để đổi nếu đang nối 2 tai nghe), trạng thái "Đã kết nối".
  - Pin: Trái 100%, Phải 100%, Hộp 44%.
  - Chống ồn: Tắt / Chống ồn / Xuyên âm (chỉ tai nghe có chống ồn).
  - Kiểu âm (EQ): chọn nhanh một kiểu (Âm gốc, Tăng âm trầm, Tăng âm cao, Nhạc pop, Rock, Sách nói…), nút "Tự chỉnh" mở bảng 8 thanh kéo.
  - Bật/tắt nhanh: Chơi game (giảm độ trễ), Âm vòm, Khóa chạm.
  - Tìm tai nghe (cho tai nghe kêu bíp).
- **Ít dùng (gom vào "Cài đặt khác"):** Nối cùng lúc 2 máy, Âm thanh LDAC (chỉ với Android), Tự bù âm theo âm lượng, Phím cảm ứng (gán việc cho 8 kiểu chạm), Thông tin tai nghe (phần mềm tai nghe, địa chỉ), Mở Cài đặt Bluetooth.

Cần vẽ 4 ảnh:
1. Màn chính, bản tối: tai nghe SoundPEATS Air6 HS (không có chống ồn, có EQ tự chỉnh).
2. Màn chính, bản tối: Samsung Galaxy Buds Pro (có chống ồn; EQ chỉ có 5 kiểu: Tăng âm trầm, Êm dịu, Sôi động, Trong trẻo, Tăng âm cao).
3. Tấm "Cài đặt khác" trượt từ dưới lên, bản tối.
4. Màn chính SoundPEATS bản sáng.

Cuối cùng, liệt kê ngắn cách bố trí (thứ tự khối, cỡ chữ, khoảng cách) để lập trình viên dựng lại đúng.
