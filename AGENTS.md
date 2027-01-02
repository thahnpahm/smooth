# Smooth: hướng dẫn cho AI

App Windows 11 viết bằng Rust, thay thanh taskbar, Start, Alt+Tab và quick settings. Đây là bản fork của người dùng ([thahnpahm/smooth](https://github.com/thahnpahm/smooth), **public**), tách từ [fursonek/smooth](https://github.com/fursonek/smooth) **v0.7.2**. Trả lời người dùng bằng tiếng Việt; mã nguồn, chú thích và commit thì theo repo gốc, viết tiếng Anh.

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

**Cài bản tự build** (chỉ khi người dùng đồng ý): build `--release` với `CARGO_TARGET_DIR=~/.cache/smooth-target`, rồi chạy script bằng Terminal của người dùng (`run_in_terminal`), không chạy bằng Bash hay PowerShell của Claude. Bình thường không cần: phát hành rồi người dùng bấm "Update now" trong app.

```powershell
powershell -ExecutionPolicy Bypass -File cai-dat.ps1
powershell -ExecutionPolicy Bypass -File cai-dat.ps1 -KhoiPhuc -Moi <smooth.exe tải từ repo gốc>
```

## Đã sửa so với bản gốc

- **Thanh tìm kiếm riêng** (`search.spotlight`, mặc định tắt): <kbd>Alt</kbd>+<kbd>Space</kbd> hoặc <kbd>Win</kbd>+<kbd>S</kbd> mở một thanh giữa màn hình thay vì Start. `What::Search`, vẽ ở `views/start.rs`, phím ở `platform/src/keys.rs`, giải thích ở mục "Search" của `docs/DESIGN.md`.
- **Xếp kết quả tập tin:** thư mục trùng đúng tên đứng đầu (tối đa 3), ẩn những gì nằm trong thư mục có dấu chấm ở `~` như `.claude`, `.gemini`. `platform/src/files.rs`, `files/everything.rs`, `file_hits` ở `shell/src/search.rs`.
- **Khởi động nhanh khi đăng nhập:** tác vụ "Smooth at logon (<tên>)" thay cho hàng đợi `Run`, lấy từ PR 1731 của repo gốc và sửa thêm. `core/src/logon.rs`, `shell/src/install.rs`, giải thích ở mục "Starting with Windows" của `docs/DESIGN.md`. Bản trước 0.7.102 không hiểu `--logon`: quay về bản cũ thì dùng `cai-dat.ps1 -KhoiPhuc`. Mở quá sớm thì kính bị đen, `App::look_through` tự tạo lại cửa sổ.
- **Hạn mức Antigravity** (`ai.antigravity`, mặc định tắt): hỏi `agy usage --json`, ý tưởng từ PR 2174 của repo gốc nhưng viết lại. `antigravity_report` ở `core/src/usage/asked.rs`, `shell/src/ask.rs`. Logo ở `views/marks.rs` lấy từ PR 2237. Không đổi sang `agy -p /usage`: lệnh đó mở trang đăng nhập khi chưa đăng nhập. Giải thích ở mục "Limits and faces" của `docs/DESIGN.md`.
- **Tự cài bản mới khi vắng người** (`general.auto_update`, mặc định tắt): `App::update_alone`, `Memory::trusts`. Giải thích ở mục "Updating" của `docs/DESIGN.md`. Bản phát hành lỗi sẽ tự vào máy ai bật mục này, nên phải chạy thử trước khi đăng.
- **Ô giữa cao bằng các ô khác:** `PILL_H` ở `views/bar.rs` bằng `H` (bản gốc là 46 và 40), chữ hai dòng trong ô dời lên 3. Ghép bản mới của tác giả thì kiểm lại các tọa độ này.
- **"Tất cả ứng dụng" chỉ có ứng dụng:** `applist::aside` bỏ thư mục, trình cài và gỡ, tài liệu, công cụ của Windows khỏi danh sách trong Start (`App::aside`, lọc ở `listed` trong `views/start.rs`). Chúng vẫn ở trong `st.apps` để tìm kiếm và ghim. Tên dài xuống hai dòng ở `tile_name`.

## Quy tắc

- Năm luật ở đầu `docs/DESIGN.md` phải giữ, quan trọng nhất: luôn trả lại được taskbar của Windows dù app bị tắt ngang, và không chạy gì khi không có gì xảy ra (đây là lý do app nhẹ).
- Không cài đè lên bản đang dùng (`--install`, chép vào `%LOCALAPPDATA%\Programs\Smooth`), không tắt app đang chạy, không sửa `%LOCALAPPDATA%\Smooth` khi chưa được đồng ý.
- Repo này **public**: không ghi thông tin cá nhân, tên công ty, đường dẫn riêng của máy vào mã, tài liệu, bài kiểm tra hay commit. Email commit dùng địa chỉ `users.noreply.github.com` đã đặt sẵn trong repo.
- App nhận cập nhật từ `REPO` trong `crates/core/src/release.rs`, là bản fork này. Đừng để nó trỏ lại repo gốc khi ghép bản mới: "Update now" sẽ xóa mọi thứ đã sửa.
- Chữ trên giao diện đi qua `tr("…")`, khóa là tiếng Anh. Thêm một chữ mới thì thêm một dòng vào cả 39 file trong `lang/` (trừ `en.txt`): bài kiểm tra không cho file nào thiếu hay thừa so với `pl.txt`.
- Tính năng mới cần cài đặt thì mặc định giữ nguyên cách chạy cũ. Không thêm thư viện khi chưa thật cần.
- Giấy phép GPL-3.0: dùng riêng thì thoải mái, đưa bản đã sửa cho người khác thì phải kèm mã nguồn. Giữ nguyên các file `LICENSE`.
- `origin` là bản fork, `upstream` là repo gốc, chỉ để lấy bản mới. Chỉ push hoặc phát hành khi người dùng yêu cầu. Không mở Pull Request hay issue lên repo gốc khi chưa được yêu cầu; lệnh `gh` phải kèm `-R thahnpahm/smooth`, nếu không nó có thể chọn repo gốc.
- Mỗi AI (Claude Code, Antigravity) làm trong một bản sao git riêng, không sửa thẳng ở đây. Từ thư mục gốc dự án chạy `node ../../.agents/hooks/ban-sao.mjs tao "smooth" <tên-việc> <claude|agy>`, sửa trong folder lệnh đó in ra, commit từng file theo tên, rồi chạy lệnh `gop` nó in ra. Commit và gộp trên máy theo cách này thì không cần hỏi.
- `tao` báo dự án còn sửa dở thì sửa ngay ở đây và không commit khi chưa được yêu cầu. Thay đổi không phải của mình thì để nguyên. Bị báo file đang có phiên khác sửa thì làm phần khác hoặc báo người dùng, không tự mở khóa.
- Không sửa thứ người dùng không yêu cầu. Họ chỉ hỏi hoặc nhờ kiểm tra thì trả lời, không tự sửa.
- File có đuôi `-thahn` là bản xung đột do OneDrive tạo: không sửa nhầm vào đó, không commit; thấy bản mới thì báo người dùng.

**Lấy bản mới của repo gốc** (khi được yêu cầu): `git fetch upstream --tags`, tạo bản sao, `git merge vX.Y.Z` trong đó, xử lý trùng nhau, kiểm tra rồi `gop`. Sửa số phiên bản ở dòng đầu file này. App không còn báo khi repo gốc có bản mới, nên phải tự xem.

**Phát hành bản mới** (chỉ khi được yêu cầu):

1. Số phiên bản là số gốc với phần cuối nhân 100 rồi cộng dần: gốc 0.7.2 thì 0.7.201, 0.7.202; gốc 0.8.0 thì 0.8.1, 0.8.2. Phải lớn hơn bản trước, app không lùi về số nhỏ hơn.
2. Thêm mục `## x.y.z` đầu `CHANGELOG.md`, viết tiếng Việt cho người dùng (app hiện nguyên văn), sửa `version` trong `Cargo.toml`, chạy `cargo check` để `Cargo.lock` theo. Kiểm tra, `gop`.
3. Build `--release` trong bản sao, `smooth.exe --version` phải ra đúng số.
4. `git push origin main`, `git tag vx.y.z`, `git push origin vx.y.z`, rồi `gh release create vx.y.z <smooth.exe> -R thahnpahm/smooth --title "Smooth x.y.z" --notes-file <mục changelog>`. Tên file phải là `smooth.exe`, không để bản nháp hay prerelease.

## Xong việc

1. `cargo fmt --all --check`, `clippy` và `test` đạt hết. Logic mới đặt trong `core` và có bài kiểm tra.
2. Đổi giao diện thì xem ảnh `--render` cả nền tối và nền sáng, bằng tiếng Việt, rồi chạy thử `--try`.
3. Đổi bộ hẹn giờ hay chuyển động thì đo CPU lúc để yên và RAM, so với trước khi sửa.
4. Chưa thử được trên app thật thì nói rõ với người dùng.
