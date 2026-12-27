<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/brand/lapcheck-logo-on-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/brand/lapcheck-logo-primary.png">
    <img src="docs/assets/brand/lapcheck-logo-primary.png" alt="LapCheck — kiểm tra laptop cũ với dấu kiểm" width="510">
  </picture>

  <h3>Biết rõ trước khi mua.</h3>
  <p><strong>Kiểm tra laptop cũ trên Windows, hoàn toàn offline.</strong><br>
  Không tài khoản. Không telemetry. Không upload.</p>

  [English](README.md) · [Tải về](https://github.com/conqdat/lapcheck/releases/latest) · [Video demo](#demo) · [Quyền riêng tư](docs/PRIVACY.md)
</div>

---

![Màn hình chính LapCheck bằng tiếng Anh, giao diện sáng](docs/assets/screenshots/home-en.png)

**LapCheck** là ứng dụng desktop Windows dạng portable để kiểm tra laptop cũ trước khi mua. Ứng dụng kết hợp các phép kiểm tra phần cứng tự động với những bài kiểm tra tương tác có hướng dẫn, rồi tổng hợp thành báo cáo có điểm số, trạng thái từng mục và việc cần làm tiếp.

Viết bằng **Rust + Slint (pure Rust)**. Mọi thứ chạy cục bộ: không có tài khoản, telemetry, dịch vụ đám mây hay đồng bộ qua mạng.

> [!IMPORTANT]
> **Trạng thái: bản xem trước công khai đầu tiên (v0.1.0).** Luồng chính đã chạy trọn vẹn, nhưng độ phủ phần cứng còn hạn chế và ứng dụng chưa được kiểm toán độc lập. LapCheck là công cụ hỗ trợ quyết định, không phải bảo đảm hay thay thế kiểm tra chuyên sâu.

## Vì sao có LapCheck?

- **Offline từ thiết kế** — mọi kiểm tra chạy trên chính laptop đang xem; báo cáo lưu tại máy người dùng.
- **Quy trình hoàn chỉnh** — preset Nhanh/Đầy đủ, kiểm tra tự động, bài tương tác có người xác nhận và báo cáo cuối.
- **9 mục kiểm tra** — phần cứng/khóa doanh nghiệp, pin, lưu trữ, thiết bị, màn hình, nhập liệu, loa/mic/camera, stress/nhiệt, cổng kết nối.
- **Báo cáo dễ hành động** — điểm /10, trạng thái xấu nhất, độ phủ, kết quả từng mục, mục chưa kiểm và bước tiếp theo.
- **Portable** — một file thực thi; không cần cài đặt, không cần runtime hay thư mục tài nguyên riêng.
- **Song ngữ Việt / English**, có giao diện sáng/tối.
- **Che serial mặc định** — báo cáo không lộ serial trừ khi bạn chủ động tắt che.

## Demo

Hai video dọc 12 giây (1080×1920, 30 fps) có nhạc nền và sound effects gốc:

| Tiếng Việt | English |
|:---:|:---:|
| [![Xem video tiếng Việt](docs/media/lapcheck-guide-cover-vi.jpg)](docs/media/lapcheck-guide-1080x1920-vi.mp4) | [![Watch the English demo](docs/media/lapcheck-guide-cover-en.jpg)](docs/media/lapcheck-guide-1080x1920-en.mp4) |

## Kiểm tra những gì?

| Mục | Nội dung | Cách chạy |
|---|---|---|
| Phần cứng & khóa doanh nghiệp | CPU, RAM, GPU, hệ điều hành, serial/model, dấu hiệu MDM/Autopilot/Absolute | Tự động; một số trường cần quyền Admin |
| Pin | Thông tin pin từ Windows, dung lượng thiết kế/hiện tại, sức khỏe, chu kỳ sạc, công suất | Tự động |
| Lưu trữ | Sức khỏe ổ, độ mòn/nhiệt nếu có, lỗi media, đo nhanh tốc độ đọc/ghi | Tự động |
| Thiết bị lỗi, Wi-Fi, Bluetooth | Thiết bị đang báo lỗi và thiết bị không dây nhìn thấy được | Tự động |
| Màn hình & cảm ứng | Tự kiểm màu và xác nhận tương tác điểm chết/cảm ứng | Tương tác, có hỗ trợ tự chụp |
| Bàn phím & touchpad | Gửi phím mô phỏng qua hook và hướng dẫn xác nhận thủ công | Tự động + tương tác |
| Loa, mic, webcam | Quét loa trái/phải, ghi rồi phát lại mic 3 giây, mở camera preview; bạn xác nhận điều thực sự nghe/thấy | Có hướng dẫn; không bao giờ tự Pass |
| Stress & nhiệt độ | Tải CPU, kiểm tra nhanh RAM tối đa 1 GB, tải/hiệu năng/tần số, nhiệt ACPI nếu đọc được | Chạy theo thời lượng, bạn chủ động chọn; một số chỉ số cần Admin |
| Cổng kết nối | Thiết bị sạc, USB và USB4/Type-C đang kết nối | Tự động; không chứng minh mọi cổng vật lý đều hoạt động |

**Kiểm tra nhanh** chọn 6 mục thiết yếu. **Kiểm tra đầy đủ** chọn cả 9 mục. Mục chưa chạy giữ trạng thái **Chưa kiểm tra** và không được tính điểm.

## Bắt đầu nhanh

1. Mở [Releases](https://github.com/conqdat/lapcheck/releases/latest), tải `LapCheck-v0.1.0-windows-x64-portable.zip`.
2. Đối chiếu SHA-256 trong `SHA256SUMS.txt`.
3. Giải nén và chạy `LapCheck.exe`. Không cần cài đặt.
4. Chọn **Kiểm tra nhanh** hoặc **Kiểm tra đầy đủ**, xem các mục sẽ chạy rồi bấm **Bắt đầu kiểm tra**.
5. Khi báo cáo mở ra, xem kết quả và xuất PNG/TXT hoặc sao chép bản tóm tắt.

Kiểm tra SHA-256 trong PowerShell:

```powershell
Get-FileHash .\LapCheck-v0.1.0-windows-x64-portable.zip -Algorithm SHA256
```

> [!NOTE]
> Bản release hiện **chưa ký Authenticode**. Windows SmartScreen có thể cảnh báo nhà phát hành chưa xác định. Hãy đối chiếu SHA-256 để chắc chắn tệp đến từ repo này. Không tắt phần mềm bảo mật để chạy LapCheck.

## Quyền riêng tư

- Không tài khoản, quảng cáo, analytics, telemetry hay máy chủ đám mây.
- Ứng dụng đọc dữ liệu phần cứng/hệ điều hành ngay trên máy; không upload.
- Báo cáo che serial mặc định.
- Kiểm tra loa/mic/camera chỉ chạy cục bộ và do người dùng xác nhận; âm thanh ghi mic không được lưu thành tệp.
- Tệp xuất chỉ được ghi tại nơi bạn chọn, hoặc vào clipboard khi bấm Sao chép.

Chi tiết dòng dữ liệu: [docs/PRIVACY.md](docs/PRIVACY.md).

## Ảnh chụp màn hình

| Trang chính — sáng | Trang chính — tối |
|---|---|
| ![Giao diện sáng](docs/assets/screenshots/home-light.png) | ![Giao diện tối](docs/assets/screenshots/home-dark.png) |

<p align="center">
  <img src="docs/assets/screenshots/report-sample-vi.png" alt="Mẫu báo cáo PNG tiếng Việt từ dữ liệu tổng hợp" width="560">
  <br><em>Ảnh báo cáo minh họa. Thiết bị, serial và kết quả đều là dữ liệu tổng hợp.</em>
</p>

## Yêu cầu

- Windows 11 x64 (đã kiểm thử cho v0.1.0). Windows 10 có thể chạy nhưng chưa được xác minh.
- Quyền Administrator là tùy chọn. Một số mục (nhiệt độ/doanh nghiệp) cần chạy lại app bằng quyền Admin; UI sẽ ghi **Cần quyền Admin** chứ không tự cho Pass.
- Bản release không cần webview, .NET runtime, Node.js hay installer.

## Build từ mã nguồn

Yêu cầu:

- Rust stable (edition 2024; xem [rust-toolchain.toml](rust-toolchain.toml)).
- Visual Studio C++ Build Tools với Windows SDK (cho linker MSVC và resource compiler).

```powershell
git clone https://github.com/conqdat/lapcheck.git
cd lapcheck
rustup toolchain install stable-x86_64-pc-windows-msvc --component rustfmt
cargo build --release --locked
```

File thực thi nằm tại `target\release\lapcheck.exe`.

```powershell
cargo test --locked
cargo fmt --all -- --check
```

Tạo lại báo cáo mẫu tổng hợp cho docs (không truy cập phần cứng thật):

```powershell
cargo run --locked --example demo_report -- docs/assets/screenshots
```

Xem thêm [CONTRIBUTING.md](CONTRIBUTING.md) và [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Kiểm chứng và giới hạn

- `cargo test --locked`: 45 unit test cho UI/localization, chuyển trạng thái, chấm điểm, báo cáo, che dữ liệu và render báo cáo.
- CI build và chạy test trên mọi push/PR với `windows-latest`.
- Các bài kiểm tra phụ thuộc phần cứng được kiểm chứng thủ công trên máy Windows thật; không đủ ổn định để đưa vào CI thường.
- Giá trị pin/ổ/nhiệt phụ thuộc firmware và WMI. Không đọc được thì ghi thiếu dữ liệu/Cần Admin, không mặc định là tốt.
- Phím mô phỏng không thể chứng minh phím vật lý không lỗi. Camera/mic cần bạn tự xác nhận nghe/thấy.
- Stress CPU/RAM là kiểm tra nhanh, không thay MemTest86 hay chứng nhận burn-in.
- LapCheck không tuyên bố phát hiện mọi lỗi phần cứng hay gian dối của người bán.

Chi tiết trong [docs/VERIFICATION.md](docs/VERIFICATION.md).

## Đóng góp

Rất hoan nghênh bug report, bản sửa lỗi, tài liệu, bản dịch và báo cáo tương thích phần cứng (không kèm serial/dữ liệu cá nhân). Đọc [CONTRIBUTING.md](CONTRIBUTING.md) và [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) trước. Với vấn đề bảo mật, dùng [SECURITY.md](SECURITY.md), không mở issue công khai.

## Giấy phép

LapCheck là phần mềm tự do, phát hành theo [GNU General Public License v3.0 only](LICENSE) (`GPL-3.0-only`).

Xây dựng với [Slint](https://slint.dev/) theo tùy chọn mã nguồn mở GPLv3. Font [Be Vietnam Pro](https://github.com/bettergui/BeVietnamPro) đi kèm theo SIL Open Font License 1.1. Xem [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Video và tài sản thương hiệu trong `docs/media/` và `docs/assets/` thuộc dự án. Remotion (dùng để tạo video) không nằm trong ứng dụng desktop LapCheck và có giấy phép riêng.
