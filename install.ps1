# SPDX-License-Identifier: MIT OR Apache-2.0
# install.ps1 — trình cài đặt 1 dòng cho visup trên Windows (ADR-011 Pha 3, ST-405a).

[CmdletBinding()]
param(
  [string]$Version = "stable",
  [string]$DistServer = $(if ($env:VISUP_DIST_SERVER) { $env:VISUP_DIST_SERVER } else { "https://github.com/vifast-oss/ViScript/releases/download" }),
  [string]$HomeDir = $(if ($env:VISUP_HOME) { $env:VISUP_HOME } else { Join-Path $env:USERPROFILE ".visup" }),
  [string[]]$Key = @(),
  [string]$FromDir = "",
  [switch]$DryRun,
  [switch]$NoModifyPath,
  [switch]$Help
)

$ErrorActionPreference = "Stop"

function Show-Usage {
  @"
dùng: install.ps1 [tùy chọn]
  -Version <ver>        Phiên bản/kênh (mặc định: stable)
  -DistServer <url>     Máy chủ phân phối
  -HomeDir <dir>        Thư mục cài (mặc định: %USERPROFILE%\.visup)
  -Key <64-hex>         Khoá Ed25519 hex (có thể lặp lại)
  -FromDir <dir>        Cài ngoại tuyến từ thư mục cục bộ
  -DryRun               In kế hoạch rồi thoát 0
  -NoModifyPath         Không sửa PATH người dùng
  -Help                 Trợ giúp
"@
}

if ($Help) { Show-Usage; exit 0 }

function Get-TargetTriple {
  $arch = $env:PROCESSOR_ARCHITECTURE
  if ($arch -eq "AMD64") { return "x86_64-pc-windows-msvc" }
  if ($arch -eq "ARM64") { return "aarch64-pc-windows-msvc" }
  throw "install.ps1: kiến trúc không hỗ trợ: $arch"
}

$target = Get-TargetTriple
$source = if ($FromDir) { "from-dir:$FromDir" } else { "network" }

if ($DryRun) {
  Write-Output "plan:"
  Write-Output "  target=$target"
  Write-Output "  home=$HomeDir"
  Write-Output "  source=$source"
  Write-Output "  version=$Version"
  Write-Output ("  modify_path=" + ($(if ($NoModifyPath) { "no" } else { "yes" })))
  exit 0
}

$binDir = Join-Path $HomeDir "bin"
New-Item -ItemType Directory -Force -Path $binDir | Out-Null

if (-not $FromDir) {
  Write-Error "install.ps1: chế độ mạng chưa được triển khai đầy đủ trong script tối giản; dùng -FromDir hoặc cài visup thủ công."
  exit 1
}

$visupSrc = Join-Path $FromDir "visup.exe"
if (-not (Test-Path $visupSrc)) { $visupSrc = Join-Path $FromDir "visup" }
if (-not (Test-Path $visupSrc)) {
  $cand = Get-ChildItem -Path $FromDir -File -Filter "visup*" | Select-Object -First 1
  if ($cand) { $visupSrc = $cand.FullName }
}
if (-not (Test-Path $visupSrc)) { throw "install.ps1: không tìm thấy visup trong $FromDir" }

$sumsPath = Join-Path $FromDir "SHA256SUMS"
if (Test-Path $sumsPath) {
  $base = [System.IO.Path]::GetFileName($visupSrc)
  $want = ""
  Get-Content $sumsPath | ForEach-Object {
    $line = $_.Trim()
    if (-not $line) { return }
    $parts = $line -split '\s+', 2
    if ($parts.Length -ge 2) {
      $name = $parts[1].TrimStart('*')
      if ($name -eq $base -or $name -eq "bin/$base") { $want = $parts[0].ToLower() }
    }
  }
  if (-not $want) {
    $first = (Get-Content $sumsPath | Where-Object { $_.Trim() } | Select-Object -First 1)
    if ($first) { $want = ($first -split '\s+')[0].ToLower() }
  }
  if ($want) {
    $got = (Get-FileHash -Algorithm SHA256 -Path $visupSrc).Hash.ToLower()
    if ($got -ne $want) {
      throw "install.ps1: SHA-256 không khớp cho $visupSrc (mong $want, có $got)"
    }
  }
}

$dest = Join-Path $binDir "visup.exe"
Copy-Item -Force -Path $visupSrc -Destination $dest

$oldVisupHome = $env:VISUP_HOME
try {
  $env:VISUP_HOME = $HomeDir
  try { & $dest shim sync | Out-Null } catch { try { & $dest shim sync } catch {} }
} finally {
  $env:VISUP_HOME = $oldVisupHome
}

if (-not $NoModifyPath) {
  $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
  if (-not $userPath) { $userPath = "" }
  if ($userPath -notlike "*$binDir*") {
    $newPath = if ($userPath) { "$binDir;$userPath" } else { $binDir }
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
  }
}

Write-Output "visup đã được cài vào $dest"
