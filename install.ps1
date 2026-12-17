# SPDX-License-Identifier: MIT OR Apache-2.0
# install.ps1 — trình cài đặt 1 dòng cho visup trên Windows (ADR-011 Pha 3, ST-405a/ST-406a).

[CmdletBinding()]
param(
  [string]$Version = "stable",
  [string]$DistServer = $(if ($env:VISUP_DIST_SERVER) { $env:VISUP_DIST_SERVER } else { "https://github.com/vifast-oss/ViScript/releases/download" }),
  [string]$HomeDir = $(if ($env:VIS_HOME) { $env:VIS_HOME } else { Join-Path $env:USERPROFILE ".vis" }),
  [string[]]$Key = @(),
  [string]$FromDir = "",
  [string]$Url = "",
  [string]$Sha256 = "",
  [switch]$DryRun,
  [switch]$NoModifyPath,
  [switch]$NoToolchain,
  [switch]$Help
)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

function Show-Usage {
  @"
dùng: install.ps1 [tùy chọn]
  -Version <ver>        Phiên bản/kênh (mặc định: stable)
  -DistServer <url>     Máy chủ phân phối
  -HomeDir <dir>        Thư mục cài (mặc định: %USERPROFILE%\.vis)
  -Key <64-hex>         Khoá Ed25519 hex (có thể lặp lại)
  -FromDir <dir>        Cài ngoại tuyến từ thư mục cục bộ
  -Url <url>            Tải trực tiếp binary visup từ URL
  -Sha256 <64-hex>      SHA-256 bắt buộc khi dùng -Url
  -DryRun               In kế hoạch rồi thoát 0
  -NoModifyPath         Không sửa PATH người dùng
  -NoToolchain          Không tự tải toolchain sau khi cài visup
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

function Assert-SafeVersion([string]$Ver) {
  if ([string]::IsNullOrEmpty($Ver)) { throw "install.ps1: phiên bản rỗng không hợp lệ" }
  if ($Ver.Contains('..') -or $Ver.Contains('/') -or $Ver.Contains('\')) {
    throw "install.ps1: phiên bản chứa ký tự cấm: $Ver"
  }
  if ($Ver -notmatch '^[0-9A-Za-z._-]+$') {
    throw "install.ps1: phiên bản không hợp lệ: $Ver"
  }
}

function Get-Sha256Hex([string]$Path) {
  return (Get-FileHash -Algorithm SHA256 -Path $Path).Hash.ToLower()
}

function Assert-Sha256([string]$Path, [string]$Want) {
  $wantL = $Want.Trim().ToLower()
  if ($wantL -notmatch '^[0-9a-f]{64}$') {
    throw "install.ps1: SHA-256 mong đợi không phải 64 ký tự hex: $wantL"
  }
  $got = Get-Sha256Hex $Path
  if ($got -ne $wantL) {
    throw "install.ps1: SHA-256 không khớp cho $Path (mong $wantL, có $got)"
  }
}

function Assert-HttpsUrl([string]$Uri) {
  if ($Uri -match '^https://') { return }
  if ($Uri -match '^http://(127\.0\.0\.1|localhost|\[::1\])([:/]|$)') { return }
  throw "install.ps1: từ chối URL không an toàn (chỉ HTTPS hoặc HTTP loopback): $Uri"
}

function Invoke-SafeWebRequest([string]$Uri, [string]$OutFile) {
  Assert-HttpsUrl $Uri
  Invoke-WebRequest -UseBasicParsing -Uri $Uri -OutFile $OutFile
}

function Find-Sha256InSums([string]$SumsPath, [string]$Name) {
  Get-Content $SumsPath | ForEach-Object {
    $line = $_.Trim()
    if (-not $line) { return }
    $parts = $line -split '\s+', 2
    if ($parts.Length -ge 2) {
      $n = $parts[1].TrimStart('*')
      if ($n -eq $Name -or $n -eq "bin/$Name") { return $parts[0].ToLower() }
    }
  } | Select-Object -First 1
}

$target = Get-TargetTriple
$source = if ($FromDir) { "from-dir:$FromDir" } elseif ($Url) { "url:$Url" } else { "network" }

if ($DryRun) {
  Write-Output "plan:"
  Write-Output "  target=$target"
  Write-Output "  home=$HomeDir"
  Write-Output "  source=$source"
  Write-Output "  version=$Version"
  if ($FromDir) {
    Write-Output "  url="
  } elseif ($Url) {
    Write-Output "  url=$Url"
  } else {
    $base = $DistServer.TrimEnd('/')
    $dlBase = $base
    if ($base -match '/releases/latest/download$') { $dlBase = ($base -replace '/latest/download$', '/download') }
    if ($Version -in @('stable','beta','nightly')) {
      $chFirst = if ($base -match '/releases/download$') { ($base -replace '/releases/download$', '') + "/releases/latest/download/channel-$Version.json" } else { "$base/channel-$Version.json" }
      Write-Output "  url=$chFirst (fallback releases/latest/download/SHA256SUMS) -> $dlBase/v<ver>/visup-<ver>-$target.exe"
    } else {
      $ver = $Version.TrimStart('v')
      Write-Output "  url=$dlBase/v$ver/visup-$ver-$target.exe"
    }
  }
  Write-Output ("  modify_path=" + ($(if ($NoModifyPath) { "no" } else { "yes" })))
  $tcDry = if ($NoToolchain -or $FromDir -or $Url) { "skip" } else { "auto ($Version)" }
  Write-Output "  toolchain=$tcDry"
  exit 0
}

if ($Key -and $Key.Count -gt 0) {
  throw "install.ps1: từ chối -Key vì bootstrap chưa xác minh được chữ ký Ed25519 của binary visup (chỉ có SHA256SUMS qua HTTPS) — bỏ -Key, hoặc cài visup sẵn có rồi dùng 'visup install/update --key'"
}
if ($env:VISUP_DIST_KEY) {
  throw "install.ps1: từ chối VISUP_DIST_KEY vì cùng lý do bootstrap ở trên — bỏ env này trong lúc chạy installer, hoặc cài visup sẵn có rồi dùng 'visup install/update --key'"
}

$binDir = Join-Path $HomeDir "bin"
New-Item -ItemType Directory -Force -Path $binDir | Out-Null

$tmpDl = $null
try {
  $visupSrc = $null

  if ($FromDir) {
    # **ST-1266**: ưu tiên visup-*-$target đúng OS/arch; tránh chọn nhầm target khác.
    $visupSrc = $null
    $cands = @(Get-ChildItem -Path $FromDir -File | Where-Object {
        $_.Name -like "visup-*-$target" -or $_.Name -like "visup-*-$target.exe"
      })
    if ($cands.Count -gt 1) { throw "install.ps1: có nhiều visup khớp target $target trong $FromDir — chỉ giữ một bản" }
    if ($cands.Count -eq 1) { $visupSrc = $cands[0].FullName }
    if (-not $visupSrc) {
      foreach ($plain in @("visup.exe", "visup")) {
        $p = Join-Path $FromDir $plain
        if (Test-Path -Path $p -PathType Leaf) { $visupSrc = $p; break }
      }
    }
    if (-not $visupSrc) {
      $other = Get-ChildItem -Path $FromDir -File -Filter "visup*" | Select-Object -First 1
      if ($other) { throw "install.ps1: không tìm thấy visup cho target $target trong $FromDir (thấy $($other.Name))" }
      throw "install.ps1: không tìm thấy visup trong $FromDir"
    }

    $sumsPath = Join-Path $FromDir "SHA256SUMS"
    if (Test-Path $sumsPath) {
      $baseName = [System.IO.Path]::GetFileName($visupSrc)
      $want = Find-Sha256InSums $sumsPath $baseName
      if (-not $want) { throw "install.ps1: không tìm thấy SHA-256 cho $baseName trong SHA256SUMS" }
      Assert-Sha256 $visupSrc $want
    }
  } else {
    $tmpDl = Join-Path ([System.IO.Path]::GetTempPath()) ("visup-install-" + [System.Guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Force -Path $tmpDl | Out-Null

    if ($Url) {
      $out = Join-Path $tmpDl "visup.dl.exe"
      Invoke-SafeWebRequest -Uri $Url -OutFile $out
      if ($Sha256) {
        Assert-Sha256 $out $Sha256
      } else {
        $urlDir = $Url.Substring(0, $Url.LastIndexOf('/'))
        $name = $Url.Substring($Url.LastIndexOf('/') + 1)
        $want = $null
        try {
          $shaUrl = "$urlDir/$name.sha256"
          $shaOut = Join-Path $tmpDl "file.sha256"
          Invoke-SafeWebRequest -Uri $shaUrl -OutFile $shaOut
          $want = ((Get-Content $shaOut | Where-Object { $_.Trim() } | Select-Object -First 1) -split '\s+')[0].ToLower()
        } catch {
          try {
            $sumsUrl = "$urlDir/SHA256SUMS"
            $sumsOut = Join-Path $tmpDl "SHA256SUMS"
            Invoke-SafeWebRequest -Uri $sumsUrl -OutFile $sumsOut
            $want = Find-Sha256InSums $sumsOut $name
          } catch {}
        }
        if (-not $want) { throw "install.ps1: tải mạng yêu cầu -Sha256 hoặc SHA256SUMS/.sha256 cùng URL để xác thực" }
        Assert-Sha256 $out $want
      }
      $visupSrc = $out
    } else {
      $base = $DistServer.TrimEnd('/')
      $dlBase = $base
      if ($base -match '/releases/latest/download$') {
        $dlBase = ($base -replace '/latest/download$', '/download')
      }
      if ($Version -in @('stable','beta','nightly')) {
        $ver = $null
        $chUrls = @()
        if ($base -match '/releases/download$') {
          $latestRoot = $base -replace '/releases/download$', ''
          $chUrls += "$latestRoot/releases/latest/download/channel-$Version.json"
          $chUrls += "$base/channel-$Version.json"
        } else {
          $chUrls += "$base/channel-$Version.json"
        }
        foreach ($chUrl in $chUrls) {
          $chOut = Join-Path $tmpDl "channel-$Version.json"
          try {
            Invoke-SafeWebRequest -Uri $chUrl -OutFile $chOut
            $ch = Get-Content $chOut -Raw | ConvertFrom-Json
            $ver = [string]$ch.version
          } catch { $ver = $null }
          if ($ver) { break }
        }
        if (-not $ver) {
          # GitHub Releases không lưu asset ở gốc download/: phân giải qua latest/SHA256SUMS.
          $latestRoot = $base -replace '/releases/download$', ''
          $sumsLatest = Join-Path $tmpDl "SHA256SUMS.latest"
          try { Invoke-SafeWebRequest -Uri "$latestRoot/releases/latest/download/SHA256SUMS" -OutFile $sumsLatest }
          catch { Invoke-SafeWebRequest -Uri "$base/latest/download/SHA256SUMS" -OutFile $sumsLatest }
          $m = Select-String -Path $sumsLatest -Pattern ("visup-([0-9][^ \t]*?)-" + [regex]::Escape($target)) | Select-Object -First 1
          if ($m) { $ver = $m.Matches[0].Groups[1].Value }
        }
        if (-not $ver) { throw "install.ps1: không đọc được version từ channel-$Version.json hay releases/latest" }
        Assert-SafeVersion $ver
      } else {
        $ver = $Version.TrimStart('v')
        Assert-SafeVersion $ver
      }
      $name = "visup-$ver-$target.exe"
      $binUrl = "$dlBase/v$ver/$name"
      $sumUrl = "$dlBase/v$ver/SHA256SUMS"
      $out = Join-Path $tmpDl "visup.dl.exe"
      $sumsOut = Join-Path $tmpDl "SHA256SUMS"
      Invoke-SafeWebRequest -Uri $binUrl -OutFile $out
      Invoke-SafeWebRequest -Uri $sumUrl -OutFile $sumsOut
      $want = Find-Sha256InSums $sumsOut $name
      if (-not $want) { throw "install.ps1: không tìm thấy SHA-256 cho $name trong SHA256SUMS" }
      if ($Sha256) {
        if ($Sha256.Trim().ToLower() -ne $want.Trim().ToLower()) { throw "install.ps1: -Sha256 không khớp SHA256SUMS từ dist" }
      }
      Assert-Sha256 $out $want
      $visupSrc = $out
    }
  }

  $dest = Join-Path $binDir "visup.exe"
  $tmpDest = Join-Path $binDir ("visup.exe.new." + [System.Guid]::NewGuid().ToString("N"))
  Copy-Item -Force -Path $visupSrc -Destination $tmpDest
  if (Test-Path $dest) {
    $oldDest = "$dest.old"
    if (Test-Path $oldDest) { Remove-Item -Force $oldDest }
    try {
      Move-Item -Force -Path $dest -Destination $oldDest
      Move-Item -Force -Path $tmpDest -Destination $dest
    } catch {
      if (-not (Test-Path $dest) -and (Test-Path $oldDest)) { Move-Item -Force $oldDest $dest }
      Remove-Item -Force -ErrorAction SilentlyContinue $tmpDest
      throw
    }
  } else {
    Move-Item -Force -Path $tmpDest -Destination $dest
  }

  $oldVisHome = $env:VIS_HOME
  try {
    $env:VIS_HOME = $HomeDir
    $shimCode = 0
    try { & $dest shim sync | Out-Null; $shimCode = $LASTEXITCODE }
    catch { try { & $dest shim sync; $shimCode = $LASTEXITCODE } catch { $shimCode = 1 } }
    if ($shimCode -ne 0) { [Console]::Error.WriteLine("cảnh báo: visup shim sync hỏng (mã $shimCode); chạy lại 'visup shim sync' sau") }
  } finally {
    $env:VIS_HOME = $oldVisHome
  }

  if (-not $NoModifyPath) {
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if (-not $userPath) { $userPath = "" }
    if ($userPath -notlike "*$binDir*") {
      $newPath = if ($userPath) { "$binDir;$userPath" } else { $binDir }
      [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
    }
  }

  # Tự tải toolchain và đặt mặc định để `vis` chạy ngay sau cài 1 dòng:
  # máy mới hay máy đã có bản cũ chạy lại installer này là đủ.
  # `visup update` chỉ nhận tên kênh; nhà chưa có default thì nó tự đặt version
  # vừa cài làm default, đã có default thì giữ nguyên — nên bản ghim
  # phải đi qua kênh stable trên dist của chính bản đó rồi mới `default <ver>`.
  if (-not $NoToolchain -and -not $FromDir -and -not $Url) {
    $isChannel = $Version -in @('stable', 'beta', 'nightly')
    $tcSpec = if ($isChannel) { $Version } else { $ver }
    $tcDefault = $tcSpec
    $baseTc = $DistServer.TrimEnd('/')
    $tcBases = @("$baseTc")
    $tcDone = $false
    $oldVisHome2 = $env:VIS_HOME
    try {
      $env:VIS_HOME = $HomeDir
      # ST-1257: visup có khoá nhúng (marker (+embedded-key …)) ⇒ không truyền --allow-unsigned.
      $verOut = & $dest --version 2>$null
      $embedded = $verOut -match '\(\+embedded-key'
      $unsignedArg = @()
      $unsignedHint = ""
      if (-not $embedded) {
        [Console]::Error.WriteLine("cảnh báo: tải toolchain với --allow-unsigned vì bootstrap visup chỉ neo bằng SHA256SUMS qua HTTPS (chưa có khoá Ed25519 nhúng); khi bản phát hành đã ký, cài tay bằng 'visup install --key <64-hex>'")
        $unsignedArg = @('--allow-unsigned')
        $unsignedHint = " --allow-unsigned"
      }
      Write-Output "đang tải toolchain kênh $tcSpec ..."
      foreach ($tcBase in $tcBases) {
        & $dest install $tcSpec --dist-server $tcBase @unsignedArg
        if ($LASTEXITCODE -eq 0) { $tcDone = $true; break }
      }
      if (-not $tcDone) {
        & $dest install $tcSpec @unsignedArg
        if ($LASTEXITCODE -eq 0) { $tcDone = $true }
      }
      if ($tcDone) {
        & $dest default $tcDefault
        if ($LASTEXITCODE -eq 0) {
          Write-Output "toolchain mặc định: $tcDefault"
        } else { $tcDone = $false }
      }
    } catch {
      $tcDone = $false
    } finally {
      $env:VIS_HOME = $oldVisHome2
    }
    if (-not $tcDone) {
      [Console]::Error.WriteLine("cảnh báo: tự tải toolchain thất bại (visup đã cài; 'vis' có thể chưa chạy được). Chạy tay:")
      [Console]::Error.WriteLine("  & `"$dest`" install $tcSpec --dist-server $($tcBases[0])$unsignedHint")
      [Console]::Error.WriteLine("  & `"$dest`" default $tcDefault")
    }
  } elseif (-not $NoToolchain -and ($FromDir -or $Url)) {
    $verOutFd = & $dest --version 2>$null
    $unsignedHintFd = if ($verOutFd -match '\(\+embedded-key') { "" } else { " --allow-unsigned" }
    [Console]::Error.WriteLine("cảnh báo: bỏ qua tự tải toolchain ở chế độ ngoại tuyến/URL trực tiếp; khi có mạng chạy tay: & `"$dest`" install stable$unsignedHintFd; & `"$dest`" default stable")
  }
  if (-not $NoModifyPath -and $env:Path -notlike "*$binDir*") {
    $env:Path = "$binDir;$env:Path"
  }

  Write-Output "visup đã được cài vào $dest"
} finally {
  if ($tmpDl -and (Test-Path $tmpDl)) {
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $tmpDl
  }
}
