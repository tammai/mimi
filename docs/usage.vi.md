# Hướng dẫn sử dụng Mimi

[Quay lại README](../README.md)

[English](usage.md) · [Tiếng Việt](usage.vi.md) · [日本語](usage.ja.md) · [ภาษาไทย](usage.th.md) · [한국어](usage.ko.md) · [Français](usage.fr.md) · [Deutsch](usage.de.md) · [Русский](usage.ru.md)

Liên kết kích hoạt dịch vụ, các trường thông tin xác thực và mô hình hiện dùng có trong [hướng dẫn cấu hình dịch vụ (tiếng Anh)](provider-setup.md).

Tìm nhanh:

- [Cài đặt và cập nhật](#start)
- [Hiển thị phụ đề](#subtitles)
- [Âm thanh và phiên đã lưu](#saving)
- [Lỗi nhận dạng](#errors)

Các phiên bản cũ gọi mục Mô hình và dịch vụ là “Giọng nói và dịch”.

<a id="start"></a>

## Cài đặt và cập nhật

1. Tải DMG macOS cho chip Apple hoặc Intel, bản EXE, MSI hoặc ZIP di động cho Windows x64, hoặc gói .deb / AppImage cho Linux x86_64 từ [bản phát hành mới nhất](https://github.com/yuxino/mimi/releases/latest), hoặc tự biên dịch từ mã nguồn.
2. Mở Cài đặt → Mô hình và dịch vụ, thêm một cấu hình, nhập thông tin xác thực mà dịch vụ yêu cầu rồi lưu. Chọn ngôn ngữ nhận dạng và ngôn ngữ dịch.
3. Phát một nội dung có lời nói rồi bật Phụ đề trực tiếp trong mục Phụ đề. Bạn cũng có thể bắt đầu từ menu của biểu tượng mimi trên thanh menu / khay hệ thống. Trên macOS 14.2 trở lên, khi thu Tất cả ứng dụng hoặc một ứng dụng được chọn, Mimi hỗ trợ quyền Chỉ ghi âm thanh hệ thống. Quyền ghi màn hình đã cấp trước đó vẫn được dùng lại mà không cần xin thêm quyền chỉ âm thanh. macOS 13–14.1 cần quyền Ghi màn hình và âm thanh hệ thống.

Biểu tượng mimi trên khay dùng menu hệ thống để bật/tắt phụ đề, chọn chế độ hiển thị, mở Cài đặt và Thoát; macOS còn có tùy chọn Hiển thị trên Dock. Cấu hình dịch vụ, ngôn ngữ, khóa vị trí và chế độ đắm chìm trong Cài đặt. Các máy Mac được hỗ trợ có thể dùng nhận dạng giọng nói cục bộ miễn phí của Apple mà không cần API key; hãy chuẩn bị tài nguyên ngôn ngữ và chọn dịch văn bản riêng.

Dịch vụ đám mây cần API key của chính bạn và có thể phát sinh phí sử dụng. Thông tin xác thực trên máy tính được lưu trong một tệp văn bản thuần riêng tư, được bảo vệ bằng quyền truy cập tệp cục bộ.

Trên macOS, bản cài đặt Windows và Linux AppImage, mở Cài đặt → Chung → Cập nhật phần mềm. Mimi tải bản cập nhật kèm tiến độ rồi cho phép bạn cài đặt. Windows mở lại Mimi sau khi cài; macOS và Linux AppImage có thêm thao tác Khởi động lại để hoàn tất cập nhật. Các phiên bản cũ hơn v1.3.8 cần cài thủ công một lần để bật cập nhật trong ứng dụng.

Xem [cấu hình dịch vụ giọng nói và tham số ngôn ngữ (tiếng Anh)](speech-language-setup.md#english) để biết ví dụ WebSocket tùy chỉnh, khác biệt giữa tự động nhận diện và gợi ý ngôn ngữ, cũng như phạm vi ngôn ngữ hiện tại của từng dịch vụ.

### Nền tảng hỗ trợ

- macOS 13+ (chip Apple và Intel): chọn `_aarch64.dmg` cho chip Apple hoặc `_x64.dmg` cho Intel. Gói Intel có từ v1.4.4; đã qua kiểm tra biên dịch và ký, nhưng việc thu âm và quyền trên phần cứng Intel chưa được xác minh. Bộ cài DMG chưa được Apple công chứng (notarize). Nếu lần mở đầu tiên bị chặn, chọn Vẫn mở trong Cài đặt hệ thống → Quyền riêng tư và bảo mật. Xem ghi chú về quyền bên dưới khi nâng cấp từ bản cũ.
- Windows x64: có bộ cài EXE / MSI bản xem trước chưa ký và, từ v1.4.3, gói ZIP di động; SmartScreen có thể cảnh báo. Giải nén `mimi_<version>_x64-portable.zip` và chạy `mimi.exe` mà không cần cài đặt. Máy phải có sẵn WebView2 (thường đã có trên Windows 11). Gói ZIP không chuyển cài đặt, thông tin xác thực dịch vụ hay tệp đã xuất vào thư mục của nó; cài đặt và tệp thông tin xác thực riêng tư nằm trong thư mục người dùng của ứng dụng, còn tệp xuất nằm ở nơi bạn đã lưu. Để cập nhật bản này, thoát Mimi và thay bằng ZIP mới từ trang Releases. Bản di động không dùng trình cập nhật trong ứng dụng.
- Linux x86_64 bản xem trước (nền tảng Ubuntu 22.04+): dùng gói `.deb` hoặc AppImage. Cần PulseAudio hoặc PipeWire kèm `pipewire-pulse`, thiết bị đầu ra mặc định hoạt động và quyền truy cập tệp thông tin xác thực cục bộ riêng tư. Mặc định, âm thanh hệ thống lấy từ monitor của đầu ra hiện tại; bạn cũng có thể chọn một luồng phát riêng. Hãy khởi động lại phiên sau khi đổi thiết bị đầu ra mặc định. Nên dùng X11; trình tổng hợp Wayland có thể hạn chế định vị, luôn ở trên cùng và nhấp xuyên qua. Với phím tắt trên Wayland, dùng các lệnh hiển thị trong Cài đặt để tạo phím tắt hệ thống. Nếu môi trường desktop không hiển thị biểu tượng khay, hãy dùng cửa sổ Cài đặt; thu nhỏ nó để phụ đề tiếp tục chạy, còn đóng cửa sổ sẽ thoát Mimi trên Linux. Không có gói Linux ARM64. Xem [cài đặt và kiểm tra trên Linux (tiếng Anh)](development/linux.md).

### Quyền âm thanh hệ thống trên macOS

Với Tất cả ứng dụng và ứng dụng được chọn trên macOS 14.2+, bản cài mới sẽ xin quyền Chỉ ghi âm thanh hệ thống. Để chuyển một bản cài hiện có, thoát Mimi, xóa hoặc tắt mục Ghi màn hình và âm thanh hệ thống của nó trong Cài đặt hệ thống → Quyền riêng tư và bảo mật, sau đó mở lại Mimi và bật phụ đề. Cho phép Chỉ ghi âm thanh hệ thống khi được hỏi, hoặc bật Mimi trong mục đó. Khởi động lại Mimi nếu macOS yêu cầu. Việc chuyển đổi là không bắt buộc; quyền ghi màn hình hiện có vẫn hoạt động. Nếu thiếu quyền âm thanh, mở trang quyền riêng tư của hệ thống từ thông báo lỗi, cho phép Mimi, làm theo hướng dẫn khởi động lại của hệ thống rồi thử lại.

### Quyền trên macOS sau khi cập nhật

Quy trình phát hành hiện dùng một chứng chỉ tự ký cố định cho mọi bản macOS. Các bản đến v1.4.1 dùng chữ ký ad-hoc thay đổi theo từng lần biên dịch; khi cài bản đầu tiên có danh tính cố định, bạn có thể phải cấp quyền ghi một lần nữa. Thay đổi mã nguồn này không ảnh hưởng đến ứng dụng đã cài. Ký cố định ngăn danh tính thay đổi theo từng bản biên dịch, nhưng không hứa rằng macOS sẽ không bao giờ hỏi lại. Xóa chứng chỉ ký cục bộ không thay đổi danh tính của ứng dụng đã cài và không khắc phục được vấn đề này. Giữ bản phát hành ở `/Applications/mimi.app`; dùng `/Applications/mimi-dev.app` cho phát triển. Mỗi ứng dụng có ghim chữ ký và quyền ghi riêng; bản phát triển không được kế thừa danh tính đã thay đổi của bản phát hành.

Đã bật quyền ghi nhưng Mimi vẫn báo bị từ chối: trước tiên hãy thoát và mở lại Mimi, rồi làm theo lời nhắc cấp quyền thông thường. Nếu vẫn bị từ chối:

1. Thoát ứng dụng bị ảnh hưởng. Trong Cài đặt hệ thống → Quyền riêng tư và bảo mật → Ghi màn hình và âm thanh hệ thống (tên mục khác nhau theo phiên bản macOS), chọn và chỉ xóa mục cũ của nó: **mimi** cho bản phát hành hoặc **mimi-dev** cho bản phát triển.
2. Dùng nút + để thêm đúng `/Applications/mimi.app` hoặc `/Applications/mimi-dev.app`, bật quyền và tự hoàn tất mọi bước xác thực của hệ thống. Không động đến ứng dụng Mimi còn lại hay các mục không liên quan.
3. Mở lại chính ứng dụng đó, bật phụ đề bằng phím tắt hoặc nút Bắt đầu, rồi phát âm thanh có lời nói để kiểm tra phụ đề thực sự xuất hiện. Chỉ thấy công tắc được bật chưa chứng tỏ đã khôi phục.

Thao tác này xóa một quyền ghi cũ, không phải chứng chỉ hay API key. Nếu một lần thử không giúp được, đừng lặp lại việc đặt lại mà hãy [báo lỗi](https://github.com/yuxino/mimi/issues), kèm phiên bản macOS, phiên bản Mimi và nguồn cài đặt. Đừng gửi API key hay nội dung phụ đề.

Thông tin xác thực trên máy tính được lưu trong một tệp văn bản thuần riêng tư, được bảo vệ bằng quyền truy cập tệp. Thông tin xác thực cũ trong kho của hệ điều hành được tự động nhập một lần và chỉ bị xóa sau khi bản đã lưu được xác minh. Việc nhập có thể cần cấp quyền đọc kho cũ; sau khi hoàn tất, chuyển cấu hình, lưu và cập nhật chỉ dùng tệp. Thông tin xác thực cục bộ bị thiếu hoặc hỏng sẽ không quay lại dùng Keychain. Yêu cầu `codesign` truy cập khóa riêng để ký là một lời nhắc riêng khi biên dịch.

## Cấu hình dịch vụ

Mỗi cấu hình dịch vụ trên máy tính có thể ghi nhớ một cặp ngôn ngữ nhận dạng/dịch. Kích hoạt cấu hình và chọn ngôn ngữ, sau đó mở chi tiết cấu hình trong Cài đặt → Mô hình và dịch vụ và chọn **Ghi nhớ ngôn ngữ hiện tại**. Để đổi hoặc bỏ cặp đã lưu, dùng **Cập nhật theo ngôn ngữ hiện tại** hoặc **Xóa cặp đã lưu**.

Chuyển sang hoặc áp dụng lại một cấu hình sẽ khôi phục cặp ngôn ngữ đã lưu của nó. Thay đổi ngôn ngữ tạm thời không ghi đè cặp này. Bảng điều khiển nổi hiển thị cặp đã lưu bên dưới tên cấu hình. Nhấp vào thông tin dịch vụ ở đầu phụ đề để mở chi tiết cấu hình hiện tại.

<a id="saving"></a>

## Âm thanh và phiên đã lưu

Mặc định, ứng dụng dùng âm thanh hệ thống. Trong Cài đặt hoặc bảng điều khiển nổi, chọn âm thanh hệ thống, micrô hoặc cả hai. Micrô dùng thiết bị mặc định của hệ thống và chỉ xin quyền khi bắt đầu thu, nếu cần. Khi chọn cả hai, mỗi đầu vào có kết nối nhận dạng, phụ đề và mức sử dụng dịch vụ riêng. Đổi đầu vào sẽ tắt ghi âm; bật lại trong Lưu và xuất nếu cần.

Trên macOS và Windows build 20348+, dùng bộ chọn ứng dụng để dịch âm thanh của một ứng dụng cụ thể. Trên Linux, cùng bộ chọn này chọn một luồng phát, hiển thị dạng tên ứng dụng · tên luồng. Nếu không thấy, hãy bắt đầu phát rồi làm mới; các luồng của cùng một ứng dụng được liệt kê riêng.

Trong Cài đặt → Lưu và xuất, chọn có lưu phụ đề hay ghi âm các đầu vào đã chọn. Cả hai công tắc đều tắt theo mặc định. Khi bật, nội dung được ghi dần vào các tệp phiên cục bộ riêng tư; âm thanh hệ thống và micrô được giữ riêng. Tắt một tùy chọn sẽ xóa nội dung của phiên hiện tại; các phiên đã lưu chỉ bị xóa khi bạn chủ động xóa.

Tìm phiên đã lưu theo tên hoặc lọc các phiên có văn bản hay âm thanh. Chọn một phiên để mở chế độ đọc; nút Quay lại khôi phục vị trí trong danh sách. Tìm trong văn bản gốc và bản dịch, đọc một hoặc cả hai ngôn ngữ, và sao chép từng đoạn. Chế độ đọc có Xuất và Thêm; Thêm chứa Đổi tên và Xóa cho phiên đã lưu.

Dùng Xuất để chọn TXT, Markdown hoặc WAV trong các định dạng có sẵn. Tệp văn bản xuất toàn bộ phiên đã chọn, không phụ thuộc kết quả tìm kiếm: chọn văn bản gốc, bản dịch hoặc cả hai, có thể kèm thời điểm xác nhận. Với WAV, chọn nguồn âm thanh khi cả hai đều được ghi. Phiên đã lưu có thể được xuất trong khi phụ đề trực tiếp đang chạy; hãy dừng phụ đề trực tiếp trước khi xuất phiên hiện tại.

Dừng phụ đề trực tiếp trước khi phát bản ghi. Nhấn Phát trong chế độ đọc để tải và phát âm thanh, sau đó tạm dừng, xem thời gian đã phát và tổng thời lượng, hoặc kéo thanh tiến độ để tua. Thử lại nếu tải hoặc phát thất bại. Một phiên hiện tại đã dừng cũng có thể phát phần âm thanh còn khả dụng; thao tác Dừng thông thường thường chuyển nó vào danh sách phiên đã lưu.

Bắt đầu phiên mới vẫn giữ các phụ đề đã xác nhận đang hiển thị (trong giới hạn). Xóa sẽ loại bỏ chúng. Việc này không bật lưu bản ghi chữ, không sao chép dòng cũ vào bản ghi của phiên mới và không khôi phục phụ đề chưa lưu sau khi thoát ứng dụng.

Bản ghi chữ được giới hạn ở 10.000 cặp đã xác nhận / 2 MiB văn bản, và âm thanh ở 64 MiB. Khi chạm giới hạn, việc lưu dừng lại và hiển thị thông báo. Dấu thời gian trong bản ghi chữ là thời điểm xác nhận; WAV bỏ qua khoảng dừng và khoảng kết nối lại, nên hai thứ này không đồng bộ với nhau.

<a id="subtitles"></a>

## Hiển thị phụ đề

Chọn ngôn ngữ giao diện trong Cài đặt → Chung: tiếng Việt, tiếng Anh, tiếng Nhật, tiếng Đức, tiếng Hàn, tiếng Pháp, tiếng Thái hoặc tiếng Nga. Tùy chọn Theo hệ thống dùng ngôn ngữ của hệ thống; đổi ngôn ngữ giao diện vẫn giữ nội dung đang chỉnh sửa và trạng thái phụ đề. Ngôn ngữ nhận dạng và ngôn ngữ dịch được chọn riêng.

Trong Cài đặt, chọn một trong năm mẫu màu phụ đề (mặc định là trắng), hoặc dùng mẫu tùy chỉnh phía sau để mở bộ chọn màu. Âm thanh hệ thống và micrô có cài đặt màu riêng. Bản xem trước và phụ đề nổi cập nhật ngay, kể cả ở chế độ đắm chìm. Ở chế độ song ngữ, văn bản gốc hiển thị nhạt hơn bản dịch.

Hiển thị thời gian có trong cài đặt phụ đề và bảng điều khiển nổi, mặc định tắt. Khi bật, thời điểm xác nhận theo giờ địa phương (HH:mm:ss) hiển thị cạnh phụ đề đã xác nhận từ cả âm thanh hệ thống và micrô, kể cả ở chế độ đắm chìm. Đây là thời điểm phụ đề được xác nhận, không phải lúc bắt đầu nói. Các dòng micrô được giữ lại vẫn có biểu tượng nguồn nhỏ khi chuyển về âm thanh hệ thống. Bảng điều khiển nổi cũng có nút tạm dừng/tiếp tục.

Chọn Chỉ bản dịch, Gốc + bản dịch hoặc Chỉ bản gốc trong Cài đặt, bảng điều khiển nổi hoặc khay hệ thống. Chuyển ngay bằng ⌘⇧B trên macOS hoặc Ctrl+Shift+B trên Windows/Linux X11. Trên Wayland, gán `mimi --cycle-subtitle-display` trong cài đặt của môi trường desktop. Thao tác này chỉ đổi cách hiển thị, không khởi động lại việc dịch. Chế độ song ngữ ghép các câu đã xác nhận và xem trước văn bản gốc đã nhận dạng trong khi bản dịch đang chờ.

Khóa hoặc mở khóa vị trí cửa sổ phụ đề bằng ⌘⇧L trên macOS hoặc Ctrl+Shift+L trên Windows/Linux X11. Trên Wayland, gán `mimi --toggle-lock` trong cài đặt của môi trường desktop.

Khi bật Hiển thị phụ đề sớm hơn, cửa sổ phụ đề hiển thị bản nháp có thể còn thay đổi. Tắt tùy chọn này để chờ kết quả đã xác nhận; lời nói liên tục có thể xuất hiện chậm hơn. Lựa chọn hiển thị này không biến bản nháp thành lịch sử đã lưu.

<a id="errors"></a>

## Lỗi nhận dạng

Lỗi nhận dạng vẫn hiển thị trong cửa sổ phụ đề cùng các phụ đề hiện có. Mở bảng điều khiển nổi để xem giải thích đầy đủ và các thao tác khắc phục. Lỗi cấu hình được nhận diện sẽ đưa ra lối tắt đến cài đặt Mô hình và dịch vụ; lỗi kết nối hoặc dịch vụ tạm thời có nút Thử lại. Sửa hoặc chuyển cấu hình bị ảnh hưởng sẽ đưa phiên lỗi về trạng thái chờ mà không bắt đầu thu âm. Bật lại Phụ đề trực tiếp khi đã sẵn sàng.

Cài đặt → Chẩn đoán hiển thị ảnh chụp nhanh về đầu vào âm thanh, trạng thái dịch, các phép đo và sự kiện gần đây, kèm lối tắt đến cài đặt liên quan. Làm mới hoặc sao chép báo cáo để gửi phản hồi trên GitHub; hãy xem lại trước khi gửi. Báo cáo không chứa thông tin xác thực hay nội dung phụ đề. Các quan sát này không xác định nguyên nhân: số sự kiện không phải số câu, và các phép đo không phải tổng độ trễ phụ đề.

## Tài liệu khác

[Đóng góp](../.github/CONTRIBUTING.md) · [Bảo mật và quyền riêng tư](../.github/SECURITY.md) · [Khác biệt nền tảng và kiểm tra (tiếng Anh)](development/platform-parity.md)
