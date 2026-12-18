# Đóng gói bản portable + latest.json có chữ ký vào phat-hanh/<phiên bản>/. Chạy bằng PowerShell 7 (pwsh).
# Script KHÔNG tải lên đâu cả: tải 2 file lên GitHub Releases (thẻ v<phiên bản>) khi đã duyệt phát hành.
# Phiên bản lấy từ src-tauri/Cargo.toml.
param(
    [string]$KhoaBiMat = 'D:\KHOA-BAO-MAT\all-in-one-bluetooth\khoa-cap-nhat.txt',
    [string]$GhiChu = '',
    # Thư mục chứa exe trên mạng; để trống thì dùng GitHub Releases của thẻ v<phiên bản>.
    [string]$GocTai = '',
    [switch]$BoQuaBuild
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
if ($PSVersionTable.PSVersion.Major -lt 7) { throw 'Cần chạy bằng PowerShell 7 (pwsh).' }

$goc = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$ver = (Select-String -Path "$goc\src-tauri\Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$tenExe = 'AllInOneBluetoothSoundDevices.exe'
if (-not $GocTai) { $GocTai = "https://github.com/giaovienplus-lang/all-in-one-bluetooth-sound-devices/releases/download/v$ver" }
if (-not (Test-Path $KhoaBiMat)) { throw "Không thấy khóa bí mật ở $KhoaBiMat (tạo bằng scripts/tao-khoa.ps1)." }

$ecdsa = [System.Security.Cryptography.ECDsa]::Create()
try {
    $doc = 0
    $ecdsa.ImportPkcs8PrivateKey([Convert]::FromBase64String((Get-Content -Raw $KhoaBiMat).Trim()), [ref]$doc)
    $q = $ecdsa.ExportParameters($false).Q
    $congKhai = (($q.X + $q.Y) | ForEach-Object { $_.ToString('x2') }) -join ''
    if ($congKhai -ne (Get-Content -Raw "$goc\src-tauri\khoa-cap-nhat.pub").Trim()) {
        throw 'Khóa bí mật không khớp khóa công khai trong app (src-tauri/khoa-cap-nhat.pub).'
    }

    if (-not $BoQuaBuild) {
        Push-Location $goc
        try {
            npx tauri build --no-bundle
            if ($LASTEXITCODE) { throw 'Build lỗi.' }
        } finally { Pop-Location }
    }

    $ra = "$goc\phat-hanh\$ver"
    New-Item -ItemType Directory -Force $ra | Out-Null
    Copy-Item "$goc\src-tauri\target\release\tai-nghe.exe" "$ra\$tenExe" -Force
    $sha = (Get-FileHash "$ra\$tenExe" -Algorithm SHA256).Hash.ToLowerInvariant()
    # .NET ký ra dạng r||s (IEEE P1363), đúng dạng app kiểm
    $chuKy = $ecdsa.SignData([Text.Encoding]::UTF8.GetBytes("AIO-CAP-NHAT|$ver|$sha"), [System.Security.Cryptography.HashAlgorithmName]::SHA256)
    $json = [ordered]@{
        version = $ver
        ghiChu  = $GhiChu
        url     = "$($GocTai.TrimEnd('/'))/$tenExe"
        sha256  = $sha
        chuKy   = ($chuKy | ForEach-Object { $_.ToString('x2') }) -join ''
    } | ConvertTo-Json
    [IO.File]::WriteAllText("$ra\latest.json", $json, [Text.UTF8Encoding]::new($false))
} finally {
    $ecdsa.Dispose()
}
Write-Host "Xong bản $ver trong $ra"
Write-Host "  $tenExe  ($([math]::Round((Get-Item "$ra\$tenExe").Length / 1MB, 1)) MB, sha256 $sha)"
Write-Host "  latest.json"
