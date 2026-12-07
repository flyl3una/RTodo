$iscc = @(
  "${env:ProgramFiles}\Inno Setup 6\ISCC.exe",
  "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1

$params = @{
  Version = "${{ needs.meta.outputs.version }}"
  Arch    = "${{ matrix.arch }}"
  Target  = "${{ matrix.target }}"
}
if (-not $iscc) {
  # 没有 Inno Setup 时退化为只出便携 ZIP，避免整个矩阵失败。
  Write-Host "::warning::未找到 Inno Setup，${{ matrix.platform }}-${{ matrix.arch }} 只生成便携 ZIP"
  "Inno Setup 缺失：${{ matrix.platform }}-${{ matrix.arch }} 只生成便携 ZIP" >> $env:GITHUB_STEP_SUMMARY
  $params["SkipInstaller"] = $true
}

./scripts/package-windows.ps1 @params
