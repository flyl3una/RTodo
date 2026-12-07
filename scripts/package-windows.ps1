#requires -Version 5.1
<#
.SYNOPSIS
    构建 Windows 便携包与 Inno Setup 安装包。

.DESCRIPTION
    默认从工作区 Cargo.toml 读取版本号，构建指定架构的 rtodo.exe，
    生成：
      dist/RTodo-<version>-windows-<arch>-portable.zip
      dist/RTodo-<version>-windows-<arch>-setup.exe

.PARAMETER Version
    版本号；为空时读取 Cargo.toml。

.PARAMETER Arch
    x86_64 或 arm64，默认 x86_64。

.PARAMETER Target
    Rust target triple；为空时按 Arch 推断。

.PARAMETER SkipInstaller
    只生成便携 ZIP，不调用 Inno Setup。
#>
[CmdletBinding()]
param(
    [string]$Version = "",
    [ValidateSet("x86_64", "arm64")]
    [string]$Arch = "x86_64",
    [string]$Target = "",
    [switch]$SkipInstaller
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
if (-not (Test-Path (Join-Path $Root "Cargo.toml"))) {
    throw "无法定位工作区根目录（缺少 Cargo.toml）：$Root"
}

function Get-WorkspaceVersion {
    param([string]$Manifest)
    $line = Select-String -Path $Manifest -Pattern '^version\s*=\s*"([^"]+)"' |
        Select-Object -First 1
    if (-not $line) {
        throw "无法从 $Manifest 读取版本号"
    }
    return $line.Matches[0].Groups[1].Value
}

Push-Location $Root
try {
    if ([string]::IsNullOrWhiteSpace($Version)) {
        $Version = Get-WorkspaceVersion -Manifest (Join-Path $Root "Cargo.toml")
    }
    $Version = $Version.TrimStart("v")

    if ([string]::IsNullOrWhiteSpace($Target)) {
        $Target = if ($Arch -eq "arm64") {
            "aarch64-pc-windows-msvc"
        } else {
            "x86_64-pc-windows-msvc"
        }
    }

    $dist = Join-Path $Root "dist"
    New-Item -ItemType Directory -Force -Path $dist | Out-Null

    Write-Host "构建 RTodo $Version ($Arch / $Target)"
    cargo build --release --locked -p rtodo-app --target $Target
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build 失败，退出码 $LASTEXITCODE"
    }

    $exe = Join-Path $Root (Join-Path "target" (Join-Path $Target "release\rtodo.exe"))
    if (-not (Test-Path $exe)) {
        throw "未找到构建产物：$exe"
    }

    $portableName = "RTodo-$Version-windows-$Arch"
    $stage = Join-Path $dist $portableName
    Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force -Path $stage | Out-Null

    Copy-Item $exe (Join-Path $stage "rtodo.exe")
    Copy-Item (Join-Path $Root "README.md") (Join-Path $stage "README.md")
    $packagingReadme = Join-Path $Root "packaging\README.md"
    if (Test-Path $packagingReadme) {
        Copy-Item $packagingReadme (Join-Path $stage "PACKAGING.md")
    }

    $zip = Join-Path $dist "$portableName-portable.zip"
    Remove-Item $zip -Force -ErrorAction SilentlyContinue
    Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip
    Remove-Item $stage -Recurse -Force

    if (-not $SkipInstaller) {
        function Get-InnoCompiler {
            $candidates = @(
                "${env:ProgramFiles}\Inno Setup 6\ISCC.exe",
                "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
            )
            $pathIscc = Get-Command "ISCC.exe" -ErrorAction SilentlyContinue
            if ($pathIscc) {
                $candidates += $pathIscc.Source
            }

            foreach ($candidate in $candidates) {
                if (-not $candidate -or -not (Test-Path $candidate)) {
                    continue
                }
                $major = (Get-Item $candidate).VersionInfo.ProductMajorPart
                if ($major -ge 6) {
                    return $candidate
                }
            }
            return $null
        }

        $isccPath = Get-InnoCompiler
        if (-not $isccPath) {
            throw "未找到 Inno Setup 6.3+ 的 ISCC.exe。请安装 Inno Setup 6，或使用 -SkipInstaller 只生成便携包。"
        }

        $setupName = "$portableName-setup"
        $iss = Join-Path $Root "packaging\windows\rtodo.iss"
        & $isccPath `
            "/DAppVersion=$Version" `
            "/DAppArch=$Arch" `
            "/DSourceExe=$exe" `
            "/DOutputDir=$dist" `
            "/DOutputBaseFilename=$setupName" `
            $iss
        if ($LASTEXITCODE -ne 0) {
            throw "Inno Setup 构建失败，退出码 $LASTEXITCODE"
        }
    }

    Write-Host ""
    Write-Host "产物："
    Get-ChildItem $dist -Filter "RTodo-*-windows-*" |
        Sort-Object Name |
        ForEach-Object { Write-Host "  $($_.FullName)" }
} finally {
    Pop-Location
}

exit 0
