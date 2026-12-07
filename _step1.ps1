if (Get-Command choco -ErrorAction SilentlyContinue) {
  choco install innosetup --no-progress -y
} elseif (Get-Command winget -ErrorAction SilentlyContinue) {
  winget install --id JRSoftware.InnoSetup -e --silent `
    --accept-package-agreements --accept-source-agreements
} else {
  throw "未找到 choco 或 winget，无法安装 Inno Setup 6"
}
