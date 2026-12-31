# Smooth: hướng dẫn cho AI

App Windows 11 viết bằng Rust, thay thanh taskbar, Start, Alt+Tab và quick settings. Đây là bản riêng của người dùng để cải thiện tính năng, tách từ [fursonek/smooth](https://github.com/fursonek/smooth) **v0.7.1**. Trả lời người dùng bằng tiếng Việt; mã nguồn, chú thích và commit thì theo repo gốc, viết tiếng Anh.

Đọc trước khi sửa: `docs/DESIGN.md` (cách hoạt động và lý do), `CONTRIBUTING.md` (cách sửa), `README.md` (tính năng, phím tắt).

## Bản đồ

| Đường dẫn | Là gì |
|---|---|
| `crates/core/` | Mọi thứ quyết định được mà không cần hỏi Windows: cài đặt (`config.rs`), tìm kiếm, lịch, việc cần làm, bản dịch. Có bài kiểm tra |
| `crates/core/src/lang/` | 40 ngôn ngữ, tiếng Việt là `vi.txt` |
| `crates/platform/` | Mỗi file một việc hỏi Windows: cửa sổ, âm thanh, mạng, thông báo, phím, taskbar |
| `crates/compose/`, `motion/`, `shapes/` | Vẽ kính, lò xo chuyển động, màu sắc |
| `crates/shell/` | Chương trình chính. `state.rs` trạng thái, `app.rs` vòng lặp, `input.rs` chuột phím, `acts.rs` thực hiện lệnh |
| `crates/shell/src/views/` | Giao diện từng phần: `bar`, `home`, `start`, `quick`, `clips`, `switcher`, `settings`, `widgets` |
| `cai-dat.ps1` | Thay app đang cài bằng bản tự build, hoặc quay về bản gốc |
| `film/` | Phim quảng cáo của repo gốc, không liên quan app |

Dòng `//!` đầu mỗi file nói file đó làm gì.

## Lệnh

Chạy trong bản sao git (xem Quy tắc), không build ở bản chính: folder này nằm trong OneDrive, `target/` nặng vài GB sẽ bị đồng bộ. Dấu cách trong đường dẫn cũng làm `windres` lỗi, app build ra thiếu icon và manifest (cảnh báo `no icon: Could not compile resource file`). Máy dùng toolchain `x86_64-pc-windows-gnu`, không cần Visual Studio.

```
cargo fmt --all
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
cargo build --locked -p smooth-shell --profile fast
cargo build --locked -p smooth-shell --release
```

Lần build đầu trong một bản sao mất vài phút vì phải biên dịch thư viện `windows`.

**Chạy thử cạnh bản đang dùng.** Người dùng đang chạy Smooth thật, nên bản thử phải có thư mục dữ liệu riêng, nếu không nó chỉ gọi bản đang chạy lên:

```powershell
$env:SMOOTH_HOME = "$env:TEMP\smooth-thu"; target\fast\smooth.exe --try
```

**Chụp giao diện không cần mở app:** `target\fast\smooth.exe --render home out.png vi` (thêm `light` cho nền sáng). Danh sách phần xem được: cuối `docs/DESIGN.md`.

**Cài bản tự build** (chỉ khi người dùng đồng ý): build `--release` với `CARGO_TARGET_DIR=~/.cache/smooth-target`, rồi chạy script bằng Terminal của người dùng (`run_in_terminal`), không chạy bằng Bash hay PowerShell của Claude. Lần đầu script giữ bản gốc ở `%LOCALAPPDATA%\Programs\Smooth\smooth-goc.exe`.

```powershell
powershell -ExecutionPolicy Bypass -File cai-dat.ps1
powershell -ExecutionPolicy Bypass -File cai-dat.ps1 -KhoiPhuc
```

## Đã sửa so với bản gốc

- **Thanh tìm kiếm riêng** (`search.spotlight`, mặc định tắt): <kbd>Alt</kbd>+<kbd>Space</kbd> hoặc <kbd>Win</kbd>+<kbd>S</kbd> mở một thanh giữa màn hình thay vì Start. `What::Search`, vẽ ở `views/start.rs`, phím ở `platform/src/keys.rs`, giải thích ở mục "Search" của `docs/DESIGN.md`.
- **Xếp kết quả tập tin:** thư mục trùng đúng tên đứng đầu (tối đa 3), ẩn những gì nằm trong thư mục có dấu chấm ở `~` như `.claude`, `.gemini`. `platform/src/files.rs`, `files/everything.rs`, `file_hits` ở `shell/src/search.rs`.

## Quy tắc

- Năm luật ở đầu `docs/DESIGN.md` phải giữ, quan trọng nhất: luôn trả lại được taskbar của Windows dù app bị tắt ngang, và không chạy gì khi không có gì xảy ra (đây là lý do app nhẹ).
- Không cài đè lên bản đang dùng (`--install`, chép vào `%LOCALAPPDATA%\Programs\Smooth`), không tắt app đang chạy, không sửa `%LOCALAPPDATA%\Smooth` khi chưa được đồng ý.
- App tự báo khi repo gốc có bản mới. Bấm "Update now" là bản tự sửa bị thay bằng bản gốc: nhắc người dùng khi giao bản cài.
- Chữ trên giao diện đi qua `tr("…")`, khóa là tiếng Anh. Thêm một chữ mới thì thêm một dòng vào cả 39 file trong `lang/` (trừ `en.txt`): bài kiểm tra không cho file nào thiếu hay thừa so với `pl.txt`.
- Tính năng mới cần cài đặt thì mặc định giữ nguyên cách chạy cũ. Không thêm thư viện khi chưa thật cần.
- Giấy phép GPL-3.0: dùng riêng thì thoải mái, đưa bản đã sửa cho người khác thì phải kèm mã nguồn. Giữ nguyên các file `LICENSE`.
- Remote tên `upstream`, chỉ để lấy bản mới. Không push, không mở Pull Request hay issue lên repo gốc khi chưa được yêu cầu. Đừng đổi tên thành `origin`: lệnh `tao` sẽ tự kéo `main` theo repo gốc.
- Mỗi AI (Claude Code, Antigravity) làm trong một bản sao git riêng, không sửa thẳng ở đây. Từ thư mục gốc dự án chạy `node ../../.agents/hooks/ban-sao.mjs tao "smooth" <tên-việc> <claude|agy>`, sửa trong folder lệnh đó in ra, commit từng file theo tên, rồi chạy lệnh `gop` nó in ra. Commit và gộp trên máy theo cách này thì không cần hỏi. Báo "Không lấy được bản mới từ GitHub" là bình thường vì không có `origin`.
- `tao` báo dự án còn sửa dở thì sửa ngay ở đây và không commit khi chưa được yêu cầu. Thay đổi không phải của mình thì để nguyên. Bị báo file đang có phiên khác sửa thì làm phần khác hoặc báo người dùng, không tự mở khóa.
- Không sửa thứ người dùng không yêu cầu. Họ chỉ hỏi hoặc nhờ kiểm tra thì trả lời, không tự sửa.
- File có đuôi `-thahn` là bản xung đột do OneDrive tạo: không sửa nhầm vào đó, không commit; thấy bản mới thì báo người dùng.

**Lấy bản mới của repo gốc** (khi được yêu cầu): `git fetch upstream --tags`, tạo bản sao, `git merge vX.Y.Z` trong đó, xử lý trùng nhau, kiểm tra rồi `gop`. Sửa số phiên bản ở dòng đầu file này.

## Xong việc

1. `cargo fmt --all --check`, `clippy` và `test` đạt hết. Logic mới đặt trong `core` và có bài kiểm tra.
2. Đổi giao diện thì xem ảnh `--render` cả nền tối và nền sáng, bằng tiếng Việt, rồi chạy thử `--try`.
3. Đổi bộ hẹn giờ hay chuyển động thì đo CPU lúc để yên và RAM, so với trước khi sửa.
4. Chưa thử được trên app thật thì nói rõ với người dùng.
