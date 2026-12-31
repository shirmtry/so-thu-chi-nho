# 💸 Sổ Thu Chi Nhỏ
**Tiền đi đâu hết rồi? Ghi vài dòng mỗi ngày, cuối tháng nhìn một phát là rõ.**

_Sổ ghi thu chi đơn giản, lưu ngay trong trình duyệt của bạn._

![Rust](https://img.shields.io/badge/Rust-WebAssembly-1d4e3e?style=for-the-badge&logo=rust)
![Privacy](https://img.shields.io/badge/Privacy-100%25%20Client--Side-1d4e3e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge)

## 💡 Tại sao lại làm tool này?

Không cần app ngân hàng hay Excel phức tạp. Một cuốn sổ **thu chi gọn nhẹ** giúp bạn biết mình tiêu vào việc gì.

Dữ liệu nằm trên máy bạn, không gửi đi đâu.

## ✨ Tính năng nổi bật

* ➕ **Ghi thu / chi nhanh**: Chọn loại, nhập số tiền, nhóm và ghi chú.
* 📅 **Lọc theo tháng**: Xem riêng từng tháng hoặc toàn bộ.
* 📊 **Tổng kết rõ ràng**: Tổng thu, tổng chi và số dư còn lại.
* 🗑️ **Xóa dễ**: Ghi nhầm thì xóa dòng đó rồi thêm lại.
* 🔒 **Riêng tư 100%**: Mọi thứ xử lý ngay trên máy bạn. Không có server, không lưu dữ liệu của bạn đi đâu cả.

## 🚀 Chạy nhanh trên máy

Cài Rust stable bằng rustup. Chạy hai lệnh sau một lần để cài đích WebAssembly và Trunk.

```shell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

```shell
git clone https://github.com/shirmtry/so-thu-chi-nho.git
cd so-thu-chi-nho
cargo test --locked
trunk serve
```

Mở http://localhost:5173. Trunk biên dịch Rust thành WebAssembly và tạo mã nạp mô-đun cho trình duyệt.

```shell
trunk build --release
```

Đưa nguyên thư mục `dist/` lên máy chủ tĩnh. Máy chủ cần trả về `application/wasm` cho tệp `.wasm`. Đường dẫn tài nguyên tương đối cho phép đặt ứng dụng trong thư mục con. Có thể dùng các lệnh npm cũ sau khi cài Trunk.

Dữ liệu cũ trong localStorage được đọc lại khi bạn dùng cùng trình duyệt, giao thức, tên miền và cổng.

## 🎮 Cách dùng

1. Chọn Thu hoặc Chi, nhập số tiền và nhóm (ăn uống, đi lại…).
2. Bấm Thêm giao dịch.
3. Lọc theo tháng để xem tổng kết tháng đó.
4. Nhìn số dư để biết tháng này còn dư hay đang âm.

## ☕ Donate / Ủng hộ tác giả

Nếu thấy tool giúp bạn tiết kiệm thời gian, mời tác giả ly cà phê nha **hẹ hẹ**!

| Ngân hàng | Số tài khoản |
| --- | --- |
| **MB Bank** | `0374756847` |

Made with ❤️ & Rust · **Sổ Thu Chi Nhỏ**
