# RTodo local self-test
# Usage: powershell -ExecutionPolicy Bypass -File scripts\self-test.ps1

$ErrorActionPreference = "Stop"
$toolchain = "+stable"

Write-Host "== 1/7 Cargo.lock 与 Cargo.toml 同步 =="
# 改版本号后忘记 `cargo update --workspace` 会让 CI 的 --locked 构建失败。
cargo $toolchain metadata --locked --format-version 1 > $null
if ($LASTEXITCODE -ne 0) {
    throw "Cargo.lock 与 Cargo.toml 不同步，请执行：cargo update --workspace"
}

Write-Host "== 2/7 fmt =="
cargo $toolchain fmt --all --check

Write-Host "== 3/7 clippy =="
cargo $toolchain clippy --workspace --all-targets -- -D warnings

Write-Host "== 4/7 core tests =="
cargo $toolchain test -p rtodo-core

Write-Host "== 5/7 platform check =="
cargo $toolchain check -p rtodo-platform

Write-Host "== 6/7 ui demo build =="
cargo $toolchain build -p rtodo-ui --example demo

Write-Host "== 7/7 app build =="
cargo $toolchain build -p rtodo-app

Write-Host "ALL SELF-TESTS PASSED"
