# NeoKey

Bộ gõ tiếng Việt cho macOS và Windows, là bản fork của [OpenKey](https://github.com/tuyenvm/OpenKey) (Tuyen Mai), giấy phép GPL-3.0.

[![GitHub release](https://img.shields.io/github/v/release/npn279/NeoKey.svg)](https://github.com/npn279/NeoKey/releases/latest)

## Cài đặt

### macOS

1. Vào trang [Releases](https://github.com/npn279/NeoKey/releases/latest), tải file `NeoKey-<phiên bản>.dmg`.
2. Mở file `dmg`, kéo `NeoKey.app` thả vào thư mục `Applications`, rồi đẩy (eject) ổ đĩa NeoKey ra.
3. Tắt các bộ gõ tiếng Việt khác (OpenKey, EVKey, GoTiengViet, bộ gõ Vietnamese của macOS…), nếu không hai bộ gõ sẽ xung đột.
4. Mở NeoKey từ `Applications`. Lần đầu macOS sẽ chặn vì NeoKey chưa được Apple công chứng (notarize), xem mục bên dưới.
5. Cấp quyền Trợ năng: *System Settings → Privacy & Security → Accessibility*, bật `NeoKey`. NeoKey có màn hình hướng dẫn bước này. **Không tắt quyền này khi đang dùng NeoKey.**

**Nếu macOS báo không mở được NeoKey:** bản phát hành chỉ được ký ad-hoc, chưa có chứng chỉ Developer ID, nên Gatekeeper sẽ chặn lần mở đầu tiên. Chọn một trong hai cách:

- Vào *System Settings → Privacy & Security*, kéo xuống mục *Security*, bấm **Open Anyway** cạnh dòng báo NeoKey bị chặn, rồi xác nhận **Open**.
- Hoặc mở Terminal và chạy lệnh sau một lần:

  ```bash
  xattr -dr com.apple.quarantine /Applications/NeoKey.app
  ```

**Cập nhật:** khi có bản mới, NeoKey mở trang Releases. Tải `dmg` mới và kéo đè lên `NeoKey.app` cũ trong `Applications`. Nếu sau khi cập nhật gõ không ra dấu, vào lại *Accessibility*, xóa `NeoKey` (nút `−`) rồi thêm lại.

Cài đặt của OpenKey (`com.tuyenmai.openkey`) được NeoKey tự chép sang ở lần chạy đầu.

### Windows

Tải `neokey-win.exe` từ trang [Releases](https://github.com/npn279/NeoKey/releases/latest) và chạy. NeoKey dùng chung khóa registry với OpenKey nên giữ nguyên cài đặt cũ.

### Tự build

Xem [rust/README.md](rust/README.md). Từ thư mục `rust/`, `./neokey-mac/dmg.sh` build `NeoKey.app` và đóng gói thành `target/NeoKey-<phiên bản>.dmg`.
