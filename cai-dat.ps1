# Thay app Smooth đang cài bằng bản tự build. -KhoiPhuc: quay về bản gốc.
# Chạy trong Terminal của người dùng: app mở từ tiến trình của Claude sẽ nằm trong vùng riêng của ứng dụng đó.
param([string]$Moi = "$env:USERPROFILE\.cache\smooth-target\release\smooth.exe", [switch]$KhoiPhuc)
$ErrorActionPreference = 'Stop'
$cai = "$env:LOCALAPPDATA\Programs\Smooth\smooth.exe"
$goc = "$env:LOCALAPPDATA\Programs\Smooth\smooth-goc.exe"
function Get-Hash($f) { (Get-FileHash -LiteralPath $f -Algorithm SHA256).Hash }

if ($KhoiPhuc) { $Moi = $goc }
foreach ($f in $Moi, $cai) { if (-not (Test-Path -LiteralPath $f)) { throw "Không thấy $f" } }

# File hỏng hoặc bị chặn thì dừng ở đây, app đang dùng chưa bị đụng tới.
$ra = [IO.Path]::GetTempFileName()
$p = Start-Process $Moi '--version' -Wait -PassThru -RedirectStandardOutput $ra
$ban = "$(Get-Content -LiteralPath $ra)"; Remove-Item -LiteralPath $ra
if ($p.ExitCode -ne 0 -or $ban -notmatch '^Smooth \d') { throw "Bản mới không chạy được: '$ban'" }

# Chỉ giữ lần đầu, để những lần cài sau không đè bản tự build lên bản gốc.
if (-not (Test-Path -LiteralPath $goc)) { Copy-Item -LiteralPath $cai $goc }

Start-Process $cai '--quit' -Wait
$dem = 0
while (Get-Process smooth -ErrorAction SilentlyContinue | Where-Object Path -eq $cai) {
    if (++$dem -gt 60) { throw 'Smooth chưa tắt hẳn, chưa thay gì.' }
    Start-Sleep -Milliseconds 250
}
if ($KhoiPhuc) {
    # Bản gốc không hiểu "--logon", để nguyên thì lần đăng nhập sau nó không mở.
    Unregister-ScheduledTask -TaskName "Smooth at logon ($env:USERNAME)" -Confirm:$false -ErrorAction SilentlyContinue
    $run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    if ((Get-ItemProperty $run).Smooth) { Set-ItemProperty $run Smooth "`"$cai`"" }
}
$cu = [IO.File]::ReadAllBytes($cai)
try {
    Copy-Item -LiteralPath $Moi $cai -Force
    if ((Get-Hash $cai) -ne (Get-Hash $Moi)) { throw 'File chép sang không khớp.' }
} catch {
    [IO.File]::WriteAllBytes($cai, $cu)
    throw
} finally {
    Start-Process $cai
}
"Xong: $ban, SHA-256 $((Get-Hash $cai).Substring(0, 12))"
