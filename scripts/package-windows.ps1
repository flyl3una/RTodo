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
        # 在常见安装位置、注册表、PATH 中查找 Inno Setup 6 的 ISCC.exe。
        #
        # 注意：Inno Setup 的 exe 不带版本资源，ISCC.exe 的
        # ProductMajorPart / FileVersion 全是 0.0.0.0，所以不能用
        # `VersionInfo.ProductMajorPart >= 6` 判断版本——真实安装的
        # Inno Setup 6 也会被判成 0，从而永远找不到编译器。
        # 版本号改从卸载注册表的 DisplayVersion 读取。
        function Get-InnoSetupVersionFromRegistry {
            param([string]$IsccPath)
            $dir = Split-Path -Parent $IsccPath
            foreach ($root in @(
                    "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
                    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
                    "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"
                )) {
                foreach ($key in Get-ChildItem $root -ErrorAction SilentlyContinue) {
                    if ($key.PSChildName -notlike "*Inno Setup*") { continue }
                    $props = Get-ItemProperty $key.PSPath -ErrorAction SilentlyContinue
                    if (-not $props) { continue }
                    # 位置匹配或目录名匹配即认为同一次安装。
                    $location = $props.InstallLocation
                    if ($location) {
                        $normalized = $location.TrimEnd('\')
                        if ($normalized -and ($dir -like "$normalized*")) {
                            return $props.DisplayVersion
                        }
                    }
                }
            }
            return $null
        }

        # 兜底：用 ISCC 自身报告支持的命令行构造来间接确认它是 6+。
        # 6.x 支持 /D 预处理器定义（iss 脚本也依赖），5.x 同样支持，
        # 因此这里以目录名 / 版本字符串为准，最后再看 ProductVersion。
        function Test-InnoSetupSix {
            param([string]$IsccPath)
            $version = Get-InnoSetupVersionFromRegistry -IsccPath $IsccPath
            if (-not $version) {
                $version = (Get-Item $IsccPath).VersionInfo.ProductVersion
            }
            if ($version -and $version -match '^\s*(\d+)\.') {
                $major = [int]$Matches[1]
                # 0.x 表示 exe 里根本没有版本资源（Inno Setup 的通病），
                # 不能据此判定版本，继续走目录名兜底。
                if ($major -gt 0) {
                    return $major -ge 6
                }
            }
            # 版本信息缺失：以目录名判断，这是 Inno Setup 唯一稳定的线索。
            return (Split-Path -Parent $IsccPath) -match 'Inno Setup 6'
        }

        function Get-InnoCompiler {
            $candidates = [System.Collections.Generic.List[string]]::new()

            foreach ($root in @(
                    $env:ProgramFiles,
                    ${env:ProgramFiles(x86)},
                    $env:LOCALAPPDATA,
                    $env:ProgramData
                )) {
                if (-not $root) { continue }
                $candidates.Add((Join-Path $root "Inno Setup 6\ISCC.exe"))
                $candidates.Add((Join-Path $root "Programs\Inno Setup 6\ISCC.exe"))
            }

            # 注册表里的安装位置最可靠，choco/winget 都写这里。
            foreach ($root in @(
                    "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
                    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
                    "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"
                )) {
                foreach ($key in Get-ChildItem $root -ErrorAction SilentlyContinue) {
                    if ($key.PSChildName -notlike "*Inno Setup 6*") { continue }
                    $location = (Get-ItemProperty $key.PSPath -ErrorAction SilentlyContinue).InstallLocation
                    if ($location) {
                        $candidates.Add((Join-Path $location "ISCC.exe"))
                    }
                }
            }

            $pathIscc = Get-Command "ISCC.exe" -ErrorAction SilentlyContinue
            if ($pathIscc) {
                $candidates.Add($pathIscc.Source)
            }

            foreach ($candidate in $candidates) {
                if (-not $candidate -or -not (Test-Path $candidate)) {
                    continue
                }
                if (Test-InnoSetupSix -IsccPath $candidate) {
                    Write-Host "使用 Inno Setup：$candidate"
                    return $candidate
                }
            }
            return $null
        }

        $isccPath = Get-InnoCompiler
        if (-not $isccPath) {
            # 找不到 Inno Setup 时不让整个构建失败：安装包只是可选的
            # 交付形式，便携 ZIP 已经生成。CI 里矩阵会继续而不是全红。
            Write-Warning "未找到 Inno Setup 6 的 ISCC.exe，跳过 setup.exe，仅保留便携 ZIP。"
            Write-Warning "如需安装包，请安装 Inno Setup 6 后重新运行，或使用 -SkipInstaller 显式跳过。"
            Write-Host ""
            Write-Host "产物："
            Get-ChildItem $dist -Filter "RTodo-*-windows-*" |
                Sort-Object Name |
                ForEach-Object { Write-Host "  $($_.FullName)" }
        } else {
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
