<div align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="96" alt="mimi">
  <h1>Mimi</h1>
  <p>Phụ đề dịch trực tiếp cho video, livestream và lớp học trực tuyến.</p>
  <p>
    <a href="https://github.com/yuxino/mimi/releases/latest"><img src="https://img.shields.io/github/v/release/yuxino/mimi?style=flat&amp;logo=github&amp;logoColor=white" alt="Phiên bản mới nhất"></a>
    <a href="https://github.com/yuxino/mimi/releases"><img src="https://img.shields.io/github/downloads/yuxino/mimi/total?style=flat&amp;labelColor=a85f82&amp;color=e889b5" alt="Tổng lượt tải"></a>
    <a href="https://github.com/yuxino/mimi/actions/workflows/ci.yml?query=branch%3Amain"><img src="https://img.shields.io/github/actions/workflow/status/yuxino/mimi/ci.yml?style=flat&amp;logo=githubactions&amp;logoColor=white&amp;branch=main&amp;event=push&amp;label=CI" alt="Trạng thái CI trên main"></a>
    <a href="LICENSE"><img src="https://img.shields.io/github/license/yuxino/mimi?style=flat&amp;logo=opensourceinitiative&amp;logoColor=white" alt="Giấy phép MIT"></a>
  </p>
  <p>
    <a href="https://github.com/yuxino/mimi/releases/latest"><img src="https://img.shields.io/badge/macOS-13%2B-555?style=flat&amp;logo=apple&amp;logoColor=white" alt="macOS 13+"></a>
    <a href="https://github.com/yuxino/mimi/releases/latest"><img src="https://img.shields.io/badge/Windows-x64-0078D4?style=flat&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0wIDBoMTF2MTFIMHptMTMgMGgxMXYxMUgxM3pNMCAxM2gxMXYxMUgwem0xMyAwaDExdjExSDEzeiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white" alt="Windows x64"></a>
    <a href="https://github.com/yuxino/mimi/releases/latest"><img src="https://img.shields.io/badge/Linux-x86__64-FCC624?style=flat&amp;logo=linux&amp;logoColor=white" alt="Linux"></a>
  </p>
  <p><a href="https://github.com/yuxino/mimi/releases/latest"><strong>Tải Mimi</strong></a> · <a href="https://mimi.yuxino.cn/en/">Trang web</a> · <a href="docs/usage.vi.md">Hướng dẫn sử dụng</a></p>
  <p>
    <a href="README.md"><strong>Tiếng Việt</strong></a> · <a href="README_EN.md">English</a> · <a href="docs/readme/ja.md">日本語</a> · <a href="docs/readme/th.md">ภาษาไทย</a> · <a href="docs/readme/ko.md">한국어</a> · <a href="docs/readme/fr.md">Français</a> · <a href="docs/readme/de.md">Deutsch</a> · <a href="docs/readme/ru.md">Русский</a>
  </p>
</div>

**Phụ đề dịch trực tiếp mà không cần thêm gói đăng ký nào.** Mimi là ứng dụng miễn phí, mã nguồn mở, thay thế cho các ứng dụng phụ đề trực tiếp trả phí. Kết nối dịch vụ nhận dạng giọng nói và dịch của riêng bạn để thêm phụ đề cho video, livestream và lớp học trực tuyến.

<!-- mimi-preview:start -->
![Mimi — hội thoại tiếng nước ngoài, phụ đề tiếng Việt](docs/assets/readme-preview-vi.webp)
<!-- mimi-preview:end -->

## Bạn có thể làm gì

- **Đọc cả hai ngôn ngữ.** Theo dõi video, livestream và lớp học trực tuyến với phụ đề song ngữ, hoặc chỉ hiện bản dịch hay bản gốc.
- **Giữ khung hình luôn rõ.** Di chuyển phụ đề, chỉnh cỡ chữ và màu chữ. Chế độ hòa nền ẩn các nút điều khiển, và chế độ nhấp xuyên qua cho phép bạn dùng ứng dụng phía dưới.
- **Chọn âm thanh cần nghe.** Thu âm thanh của một ứng dụng trên macOS / Windows 11, hoặc một luồng phát riêng trên Linux.
- **Lưu lại để xem sau.** Bật lưu phụ đề hoặc ghi âm để xuất phụ đề TXT / Markdown hoặc âm thanh WAV. Cả hai mặc định đều tắt.

## Bắt đầu

Các dịch vụ đám mây cần API key của riêng bạn và có thể tính phí sử dụng. Âm thanh được thu hoặc văn bản đã nhận dạng sẽ được gửi tới dịch vụ bạn chọn.

Máy Mac dùng chip Apple chạy macOS 26+ cũng có thể dùng [dịch vụ cục bộ của Apple](docs/provider-setup.md#apple-speech) mà không cần API key, sau khi tải tài nguyên ngôn ngữ cần thiết.

1. **Tải và cài đặt.** Chọn gói cho hệ điều hành của bạn trên [trang tải xuống](https://github.com/yuxino/mimi/releases/latest): DMG cho macOS 13+ (chip Apple hoặc Intel), EXE cho Windows x64, hoặc AppImage / DEB cho Linux x86_64.
2. **Thiết lập dịch vụ.** Mở Cài đặt → Mô hình & Dịch vụ, thêm OpenAI, Gemini, xAI hoặc dịch vụ được hỗ trợ khác, nhập thông tin xác thực rồi lưu. [Hướng dẫn cấu hình (tiếng Anh)](docs/provider-setup.md#choose) giải thích nơi lấy và cách điền.
3. **Chọn âm thanh và ngôn ngữ.** Mở Âm thanh & Ngôn ngữ, chọn ngôn ngữ được nói và ngôn ngữ dịch. Âm thanh máy tính được chọn mặc định. Chọn Micrô để dịch lời nói của chính bạn, hoặc chọn cả hai nguồn.
4. **Bắt đầu phụ đề.** Bật Phụ đề trực tiếp ở trang Phụ đề, cấp các quyền được yêu cầu, rồi phát video, livestream hoặc nội dung có lời nói.

## Cần trợ giúp?

[Hướng dẫn sử dụng](docs/usage.vi.md) trình bày cách cài đặt, cấp quyền, hiển thị và lưu. Nếu không thấy phụ đề, hãy bắt đầu với phần [lỗi nhận dạng](docs/usage.vi.md#errors). Bạn cũng có thể [báo lỗi](https://github.com/yuxino/mimi/issues).

## Đóng góp

Chào đón pull request và các đóng góp có sự hỗ trợ của AI. Xem [hướng dẫn đóng góp](.github/CONTRIBUTING.md) để bắt đầu.

<details>
<summary>Người đóng góp và cộng đồng</summary>

## Người đóng góp

Cảm ơn tất cả những ai đã viết mã, báo lỗi, dùng thử Mimi hoặc chia sẻ nó (๑•̀ㅂ•́)و✧

Đặc biệt cảm ơn [@yebuwudong](https://github.com/yebuwudong) vì [ứng dụng Android](https://github.com/yuxino/mimi/pull/37), và [@LLLin000](https://github.com/LLLin000) vì [hiệu ứng phụ đề](https://github.com/yuxino/mimi/pull/67) và [cải tiến âm thanh trên Windows](https://github.com/yuxino/mimi/pull/89).

Cảm ơn [@Chtholly000](https://github.com/Chtholly000) đã cải thiện [phụ đề liên tục và cơ chế xoay vòng kết nối của Gemini](https://github.com/yuxino/Mimi/pull/176).

Cảm ơn [@EmmetZ](https://github.com/EmmetZ) đã sửa [nút điều khiển lớp phủ trên Wayland](https://github.com/yuxino/Mimi/pull/242), thêm [thu từng luồng phát riêng trên Linux](https://github.com/yuxino/Mimi/pull/275) và [biểu tượng ứng dụng cho luồng phát](https://github.com/yuxino/Mimi/pull/304).

Cảm ơn [@wangmian0](https://github.com/wangmian0) vì [tắt chế độ suy nghĩ trong bản dịch phụ đề trực tiếp của DeepSeek](https://github.com/yuxino/Mimi/pull/270).

Cảm ơn [@hubumulity](https://github.com/hubumulity) vì [cài đặt số phụ đề hiển thị](https://github.com/yuxino/Mimi/pull/303).

Cảm ơn [@ryannyui](https://github.com/ryannyui) vì [sửa lỗi tương thích đồ họa AppImage trên Linux và nâng cấp toolchain](https://github.com/yuxino/Mimi/pull/312).

<p>
  <a href="https://github.com/yuxino"><img src="docs/assets/contributors/yuxino.svg" width="40" height="40" alt="@yuxino"></a>
  <a href="https://github.com/LLLin000"><img src="docs/assets/contributors/LLLin000.svg" width="40" height="40" alt="@LLLin000"></a>
  <a href="https://github.com/yebuwudong"><img src="docs/assets/contributors/yebuwudong.svg" width="40" height="40" alt="@yebuwudong"></a>
  <a href="https://github.com/Chtholly000"><img src="docs/assets/contributors/Chtholly000.svg" width="40" height="40" alt="@Chtholly000"></a>
  <a href="https://github.com/inhome"><img src="docs/assets/contributors/inhome.svg" width="40" height="40" alt="@inhome"></a>
  <a href="https://github.com/EmmetZ"><img src="docs/assets/contributors/EmmetZ.svg" width="40" height="40" alt="@EmmetZ"></a>
  <a href="https://github.com/wangmian0"><img src="docs/assets/contributors/wangmian0.svg" width="40" height="40" alt="@wangmian0"></a>
  <a href="https://github.com/hubumulity"><img src="docs/assets/contributors/hubumulity.svg" width="40" height="40" alt="@hubumulity"></a>
  <a href="https://github.com/ryannyui"><img src="docs/assets/contributors/ryannyui.svg" width="40" height="40" alt="@ryannyui"></a>
</p>

[Tất cả người đóng góp](https://github.com/yuxino/mimi/graphs/contributors)

## Cộng đồng

Cảm ơn mọi người ở [V2EX](https://www.v2ex.com/), [LINUX DO](https://linux.do/), [Appinn](https://meta.appinn.net/), [NodeLoc](https://www.nodeloc.com/), [Solo](https://solo.xin/), [Xinquji](https://xinquji.com/posts/859305) và [Eleduck](https://eleduck.com/) đã dùng thử Mimi, góp ý và lan tỏa ứng dụng.

</details>

[MIT](LICENSE) © 2026 yuxino
