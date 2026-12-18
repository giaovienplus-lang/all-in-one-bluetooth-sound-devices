# Tạo cặp khóa ký bản cập nhật (ECDSA P-256). Chạy MỘT lần trên máy phát hành, bằng PowerShell 7 (pwsh).
# - Khóa bí mật (base64 PKCS#8) ghi vào thư mục khóa bảo mật, không bao giờ đưa lên git.
# - Khóa công khai (hex X||Y) ghi vào src-tauri/khoa-cap-nhat.pub, được nhúng vào app lúc build.
# Đổi khóa thì các bản đã phát hành không nhận bản mới nữa, nên script không ghi đè khóa cũ.
param(
    [string]$KhoaBiMat = 'D:\KHOA-BAO-MAT\all-in-one-bluetooth\khoa-cap-nhat.txt'
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
if ($PSVersionTable.PSVersion.Major -lt 7) { throw 'Cần chạy bằng PowerShell 7 (pwsh).' }

$pub = Join-Path $PSScriptRoot '..\src-tauri\khoa-cap-nhat.pub'
if (Test-Path $KhoaBiMat) { throw "Đã có khóa bí mật ở $KhoaBiMat, không ghi đè." }
if ((Test-Path $pub) -and ((Get-Content -Raw $pub).Trim() -notmatch '^0+$')) {
    throw "src-tauri/khoa-cap-nhat.pub đã có khóa công khai, không ghi đè."
}

$ecdsa = [System.Security.Cryptography.ECDsa]::Create([System.Security.Cryptography.ECCurve+NamedCurves]::nistP256)
try {
    $q = $ecdsa.ExportParameters($false).Q
    $congKhai = (($q.X + $q.Y) | ForEach-Object { $_.ToString('x2') }) -join ''
    New-Item -ItemType Directory -Force (Split-Path $KhoaBiMat) | Out-Null
    [IO.File]::WriteAllText($KhoaBiMat, [Convert]::ToBase64String($ecdsa.ExportPkcs8PrivateKey()), [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($pub, "$congKhai`n", [Text.Encoding]::ASCII)
} finally {
    $ecdsa.Dispose()
}
Write-Host "Đã tạo khóa."
Write-Host "  Khóa bí mật : $KhoaBiMat (giữ kín, sao lưu ra chỗ an toàn)"
Write-Host "  Khóa công khai: $congKhai"
Write-Host "  Đã ghi vào  : src-tauri/khoa-cap-nhat.pub (commit file này)"
