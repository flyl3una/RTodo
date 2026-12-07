# 打包与发布

支持 Windows / Linux / macOS 的 x86_64 与 arm64 安装包，构建入口统一为
`scripts/package-*`，CI 入口为 `.github/workflows/package.yml`。

## 产物命名

| 平台 | 产物 |
|---|---|
| Windows x86_64 / arm64 | `RTodo-<version>-windows-<arch>-setup.exe`、`...-portable.zip` |
| Linux x86_64 / arm64 | `RTodo-<version>-linux-<arch>.deb`、`...-linux-<arch>.tar.gz` |
| macOS x86_64 / arm64 | `RTodo-<version>-macos-<arch>.dmg`、`...-macos-<arch>.tar.gz` |

`<arch>` 为 `x86_64` 或 `arm64`。

## 本地构建

版本号默认从工作区 `Cargo.toml` 读取，也可显式传入。

### Windows

要求：VS 2022 Build Tools（MSVC + Windows SDK）、Inno Setup 6.3+。

```powershell
# 当前架构（x86_64）
.\scripts\package-windows.ps1

# 指定版本 / 架构
.\scripts\package-windows.ps1 -Version 0.2.0 -Arch arm64

# 只生成便携 ZIP，不调用 Inno Setup
.\scripts\package-windows.ps1 -SkipInstaller
```

跨架构构建前需要安装目标：

```powershell
rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc
```

#### 安装包语言

Inno Setup 6 **不自带**简体中文语言包（`ChineseSimplified.isl` 属于
"Unofficial translations"），官方安装包的 `Languages` 目录里没有这个文件。
`rtodo.iss` 用预处理按顺序探测：

1. 编译器 `Languages` 目录下的 `ChineseSimplified.isl`；
2. `packaging/windows/ChineseSimplified.isl`（仓库内，可选）；
3. 都没有时只产出英文界面安装包，**构建不会失败**。

需要中文安装包时，把官方翻译放到 `packaging/windows/ChineseSimplified.isl`：

```
https://raw.githubusercontent.com/jrsoftware/issrc/main/Files/Languages/Unofficial/ChineseSimplified.isl
```

CI 会自动尝试下载到该位置，下载失败则退回英文界面，不影响出包。

### Linux

要求：Rust stable、`dpkg-deb`，以及 GPUI 的构建依赖：

```bash
sudo apt-get install -y \
  build-essential pkg-config clang cmake ninja-build \
  libfontconfig1-dev libfreetype6-dev \
  libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libx11-dev libx11-xcb-dev libxcb1-dev libxcb-render0-dev \
  libxcb-shape0-dev libxcb-xfixes0-dev \
  libegl1-mesa-dev libgl1-mesa-dev libvulkan-dev vulkan-tools \
  libzstd-dev
```

```bash
bash scripts/package-linux.sh
bash scripts/package-linux.sh --version 0.2.0 --arch arm64
```

`.tar.gz` 内附带 `install.sh`，可安装到当前用户目录：

```bash
tar -xzf RTodo-0.2.0-linux-x86_64.tar.gz
cd RTodo-0.2.0-linux-x86_64
./install.sh                    # 安装到 ~/.local
sudo PREFIX=/usr ./install.sh   # 系统级安装
```

`.deb` 安装：

```bash
sudo dpkg -i RTodo-0.2.0-linux-x86_64.deb
```

### macOS

要求：Xcode Command Line Tools。

```bash
bash scripts/package-macos.sh
bash scripts/package-macos.sh --version 0.2.0 --arch x86_64
```

默认使用 ad-hoc 签名（`codesign --sign -`），保证本机可运行。正式发布建议在 CI 中
配置 Apple Developer ID 证书并对 `.app` 做 notarization；未签名的 DMG 首次打开需要
右键“打开”或在“系统设置 → 隐私与安全性”中允许。

## CI

### `ci.yml`

只在 `pull_request` 与 `workflow_dispatch` 时运行，在 `windows-latest`、
`ubuntu-24.04`、`macos-15` 上执行：

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- UI 示例与主程序构建

> `ci.yml` **不监听 push**。push 到 `main`/`master` 由 `package.yml` 负责，
> 它内部已有同样的 `check` job。两个 workflow 都监听 push 会让同一次提交
> 出现两条重复流水线，所以这里刻意收敛到 PR。

### `package.yml`

触发条件：

- push 到 `main` / `master`：先跑 `check`，再构建全部平台产物，作为 Actions
  artifact 保存 30 天；
- push tag `v*`：构建并创建 GitHub Release（附带 `SHA256SUMS.txt`）；
- `workflow_dispatch`：手动构建。

流程是 `check → meta → package → release`：`check` 做格式/Clippy/测试门禁，
`meta` 只读一次 `Cargo.toml` 版本号，6 个 `package` 任务并行构建，
`release` 仅在 tag 触发时汇总全部产物发版。`package` 依赖 `check`，检查失败
不会打包。

矩阵：

| runner | target | 产物 |
|---|---|---|
| `windows-latest` | `x86_64-pc-windows-msvc` | setup.exe + portable.zip |
| `windows-11-arm` | `aarch64-pc-windows-msvc` | setup.exe + portable.zip |
| `ubuntu-24.04` | `x86_64-unknown-linux-gnu` | deb + tar.gz |
| `ubuntu-24.04-arm` | `aarch64-unknown-linux-gnu` | deb + tar.gz |
| `macos-15-intel` | `x86_64-apple-darwin` | dmg + tar.gz |
| `macos-15` | `aarch64-apple-darwin` | dmg + tar.gz |

> `windows-11-arm` 与 `ubuntu-24.04-arm` 属于 GitHub Actions 的 arm64 托管 runner，
> 仅在**公开仓库**（或已开放 arm64 大规格 runner 的私有仓库）可用。
> 如果仓库所在组织尚未开放对应 runner，可删除矩阵项，或改为在 x64 runner 上交叉编译。
> Windows arm64 安装包需要 Inno Setup 6.3+；workflow 在未安装成功时会自动退化为
> 只生成便携 ZIP，不会让整个矩阵失败。

发布前请把 `Cargo.toml` 的 workspace 版本与 tag 保持一致，例如版本 `0.2.0` 对应 tag
`v0.2.0`；`release` job 会校验二者。

发布命令：

```bash
git tag v0.2.0
git push origin v0.2.0
```

## 签名

- **Windows**：默认未签名，SmartScreen 会提示未知发布者。正式发布建议配置代码签名证书，
  在 `package-windows.ps1` 生成 `setup.exe` 后追加 `signtool sign`。
- **macOS**：默认 ad-hoc 签名。正式发布建议使用 Developer ID Application 证书签名，
  并通过 `notarytool` 做 notarization；CI 中可通过 Secrets 注入证书与 Apple ID。
- **Linux**：`.deb` 未签名；如需仓库分发，建议使用 `dpkg-sig` 或自建 APT 仓库签名。

## 数据目录

安装包只写入程序文件，不写入/删除用户数据：

- Windows/macOS：`%APPDATA%\rtodo` 或 `~/Library/Application Support/rtodo`
- Linux：`~/.local/share/rtodo`
- 配置：`%APPDATA%\com.rtodo.app\config.json`（macOS/Linux 对应配置目录）

升级或卸载安装包不会删除数据库、附件与配置。
