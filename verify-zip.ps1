param(
    [string]$ZipPath = ".\Workstations-CPNS-v1.0.0-Windows-x64.zip",
    [string]$SumsPath = ".\SHA256SUMS.txt"
)

if (-not (Test-Path $ZipPath) -or -not (Test-Path $SumsPath)) {
    Write-Output "FAIL: File missing"
    exit 1
}
$row = Get-Content $SumsPath | Where-Object { $_ -match "^[0-9a-fA-F]{64}\s+" } | Select-Object -First 1
if (-not $row) {
    Write-Output "FAIL: Invalid hash"
    exit 1
}
$exp = ($row -split "\s+")[0].ToLower()
$act = (Get-FileHash $ZipPath -Algorithm SHA256).Hash.ToLower()
if ($act -eq $exp) {
    Write-Output "PASS: $act"
    exit 0
}
Write-Output "FAIL: $act != $exp"
exit 1
