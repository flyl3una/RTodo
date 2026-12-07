# RTodo local self-test
# Usage: powershell -ExecutionPolicy Bypass -File scripts\self-test.ps1

$ErrorActionPreference = "Stop"
$toolchain = "+stable"

Write-Host "== 1/6 fmt =="
cargo $toolchain fmt --all --check

Write-Host "== 2/6 clippy =="
cargo $toolchain clippy --workspace --all-targets -- -D warnings

Write-Host "== 3/6 core tests =="
cargo $toolchain test -p rtodo-core

Write-Host "== 4/6 platform check =="
cargo $toolchain check -p rtodo-platform

Write-Host "== 5/6 ui demo build =="
cargo $toolchain build -p rtodo-ui --example demo

Write-Host "== 6/6 app build =="
cargo $toolchain build -p rtodo-app

Write-Host "ALL SELF-TESTS PASSED"
