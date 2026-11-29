
# NeoKey

NeoKey là bản fork của [OpenKey](https://github.com/tuyenvm/OpenKey) (Tuyen Mai), giữ giấy phép GPL-3.0. NeoKey đánh số phiên bản riêng, bắt đầu từ **1.0.0**; số phiên bản 2.x là của OpenKey. Các sửa lỗi so với OpenKey (lag khi bật tiếng Việt, gõ `ồ` thành `oồ` trên Spotlight, Alfred và Raycast) xem ở [FIXES.md](FIXES.md).

NeoKey đã được viết lại hoàn toàn bằng Rust, cả app macOS (`rust/neokey-mac`) lẫn app Windows (`rust/neokey-win`), dùng chung engine `rust/neokey-engine`. Cách build xem [rust/README.md](rust/README.md) và [macOS_Build.md](macOS_Build.md). Cách cài xem [phần Cài đặt](#cài-đặt). Phần giới thiệu tính năng bên dưới là của OpenKey gốc.

### [Tải bản mới nhất](https://github.com/npn279/NeoKey/releases/latest)
[![GitHub release](https://img.shields.io/github/v/release/npn279/NeoKey.svg)](https://github.com/npn279/NeoKey/releases/latest)

### Open source Vietnamese Input App for macOS - Bộ gõ tiếng Việt nguồn mở cho macOS.
Bộ gõ tiếng Việt mới cho macOS, sử dụng kỹ thuật `Backspace`. Loại bỏ lỗi gạch chân khó chịu ở bộ gõ mặc định. Hoàn toàn miễn phí và là nguồn mở, luôn cập nhật và phát triển.

### Mã nguồn của ứng dụng được mở công khai, minh bạch dưới giấy phép GPL. Điều này nghĩa là bạn hoàn toàn có thể tải mã nguồn về tự build, cải tiến theo mục đích của bạn. Nếu bạn tái phân phối bản cải tiến của bạn, thì nó cũng phải là mã nguồn mở và thông báo bản gốc là OpenKey.

### Lưu ý, khi sử dụng OpenKey, bạn nên tắt hẳn bộ gõ khác vì 2 chương trình bộ gõ sẽ xung đột nhau, dẫn đến thao tác không chính xác.

![Giao diện](https://raw.githubusercontent.com/tuyenvm/tuyenvm.github.io/master/images/openkey-main-control.png "Main UI")
![Giao diện](https://raw.githubusercontent.com/tuyenvm/tuyenvm.github.io/master/images/openkey-main-control-2.png "Main UI")
![Giao diện](https://raw.githubusercontent.com/tuyenvm/tuyenvm.github.io/master/images/openkey-main-control-3.png "Main UI")
![Menu](https://raw.githubusercontent.com/tuyenvm/tuyenvm.github.io/master/images/openkey-small-control.png "Menu bar")
![Gõ tắt](https://raw.githubusercontent.com/tuyenvm/tuyenvm.github.io/master/images/openkey-macro.png "Macro")
![Chuyển mã](https://raw.githubusercontent.com/tuyenvm/tuyenvm.github.io/master/images/openkey-convert-tool.png "ConvertTool")

## Hỗ trợ kiểu gõ
- Telex
- VNI
- Simple Telex

## Bảng mã thông dụng:
- Unicode (Unicode dựng sẵn).
- TCVN3 (ABC).
- VNI Windows.
- Unicode Compound (Unicode tổ hợp).
- Vietnamese Locale CP 1258.
- ...

## Tính năng:
- **Modern orthography** (On/Off) - Đặt dấu oà, uý thay vì òa, úy.
- **Quick Telex** (On/Off) - Gõ nhanh (cc=ch, gg=gi, kk=kh, nn=ng, qq=qu, pp=ph, tt=th).
- **Grammar check** (On/Off) - Kiểm tra ngữ pháp.
- **Spelling check** (On/Off) - Kiểm tra chính tả.
- **Restore key if invalid word** (on/off) - Phục hồi phím với từ sai.
- **Run on startup** (On/Off) - Chạy cùng macOS.
- **Gray menu bar icon** (On/Off) - Biểu tượng xám trên thanh menu phù hợp với chế độ Dark mode.
- **Switch input mode by shortcut key** - Đổi chế độ gõ bằng phím tắt tùy chọn.
- **Autocorrect fixed** (On/Off) - Sửa lỗi autocorrect trên trình duyệt như Chrome, Safari, Firefox, Microsoft Excel.
- **Underline issue fixed on macOS** (On/Off) - Sửa lỗi gạch chân trên macOS.
- **Tạm tắt kiểm tra chính tả bằng phím Ctrl** (On/Off) (Bản 1.5 về sau).
- **Tạm tắt OpenKey bằng phím Cmd/Alt** (On/Off) (Bản 2.0.1 về sau).
- **Cho phép dùng f z w j làm phụ âm đầu** (On/Off) (Bản 1.5 về sau).
- **Gõ tắt phụ âm đầu: f->ph, j->gi, w->qu** (On/Off) (Bản 1.6 về sau).
- **Gõ tắt phụ âm cuối: g->ng, h->nh, k->ch** (On/Off) (Bản 1.6 về sau).
- **Hiện biểu tượng trên thanh Dock** (On/Off) (Bản 2.0.1 về sau). Bấm vào icon trên thanh Dock sẽ mở nhanh Bảng điều khiển.
- **Macro** - Tính năng gõ tắt vô cùng tiện lợi. Gõ tắt của macOS chỉ hỗ trợ 20 ký tự, còn OpenKey không giới hạn ký tự.
- **Chuyển chế độ thông minh:** (On/Off) (Bản 1.2 về sau) - Bạn đang dùng chế độ gõ Tiếng Việt trên ứng dụng A, bạn chuyển qua ứng dụng B trước đó bạn dùng chế độ gõ Tiếng Anh, OpenKey sẽ tự động chuyển qua chế độ gõ Tiếng Anh cho bạn, khi bạn quay lại ứng dụng A, OpenKey tất nhiên sẽ chuyển lại chế độ gõ tiếng Việt, rất cơ động.
- **Viết Hoa chữ cái đầu câu** (On/Off) (Bản 1.2 về sau) - Khi gõ văn bản dài, đôi khi bạn quên ghi hoa chữ cái đầu câu khi kết thúc một câu hoặc khi xuống hàng, tính năng này sẽ tự ghi hoa chữ cái đầu câu cho bạn, thật tuyệt vời.
- **Chế độ “Gửi từng phím”:** (On/Off) (Bản 1.1 về sau) mặc định dùng kỹ thuật mới gửi dữ liệu 1 lần thay vì gửi nhiều lần cho chuỗi ký tự, nên nếu có ứng dụng nào không tương thích, hãy bật tính năng này lên, mặc định thì nên tắt vì kỹ thuật mới sẽ chạy nhanh hơn.
- **Cập nhật tự động:** (Bản 1.3 về sau) tính năng hỗ trợ cập nhật phiên bản OpenKey mới nhất mỗi khi mở OpenKey hoặc tự check trong phần mục Giới thiệu.
- **Công cụ chuyển mã:** (Bản 1.4 về sau) hỗ trợ chuyển mã qua lại văn bản, thích hợp cho việc chuyển đổi văn bản cũ viết bằng VNI, TCVN3 qua Unicode,... Hỗ trợ cấu hình phím tắt chuyển mã nhanh, bảng cấu hình tùy chọn chuyển mã.
- **Tự ghi nhớ bảng mã theo ứng dụng:** (Bản 2.0.1 về sau) Phù hợp cho các bạn dùng Photoshop, CAD,... với các bảng mã VNI, TCVN3. OpenKey tự ghi nhớ ứng dụng nào dùng bảng mã nào để lần sau sử dụng Photoshop, CAD,... OpenKey có thể tự chuyển sang bảng mã đó.
- ...


[Changelog](CHANGELOG.md)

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

![Guide](https://raw.githubusercontent.com/tuyenvm/tuyenvm.github.io/master/images/openkey-guide.png "Accessibility")

## Tác giả
- Mai Vũ Tuyên.
- Mọi góp ý, gửi cho mình qua maivutuyen.91@gmail.com  
- Fanpage: [https://www.facebook.com/OpenKeyVN](https://www.facebook.com/OpenKeyVN)

## Liên kết
- [OpenKey gốc của Tuyen Mai](https://github.com/tuyenvm/OpenKey)
## Một điều nhỏ nhoi
Đừng quên ủng hộ tác giả bằng cách mua ly cafe cho tác giả tỉnh ngủ nhé:  
[Buy me a coffee ^^](https://tuyenvm.github.io/donate.html)  
[Redbull cũng được ^^](https://paypal.me/tuyenmai)  
Hoặc trực tiếp qua ví momo:   
![Donate by momo](https://tuyenvm.github.io/images/momo.png "Momo").   

Cảm ơn các bạn rất nhiều.
