# Builds the release binary and publishes it as "mstsc+.exe"
# (crate names cannot contain '+', so the cargo target is "mstsc-plus").
cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Copy-Item "target\release\mstsc-plus.exe" "target\release\mstsc+.exe" -Force
Write-Host "Built target\release\mstsc+.exe"