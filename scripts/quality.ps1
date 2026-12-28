$ErrorActionPreference = 'Stop'
Set-Location (Resolve-Path "$PSScriptRoot/..")
. ./scripts/env.ps1
New-Item -ItemType Directory -Force .local/qa | Out-Null
$checks = [ordered]@{
    fmt = @('fmt','--all','--check')
    check = @('check','--workspace','--locked')
    clippy = @('clippy','--workspace','--all-targets','--locked','--','-D','warnings')
    test = @('test','--workspace','--locked')
    audit = @('audit','--db','.local/advisory-db')
    deny = @('deny','check')
}
$failed = @()
foreach ($name in $checks.Keys) {
    $arguments = $checks[$name]
    $ErrorActionPreference = 'Continue'
    & cargo @arguments *> ".local/qa/$name.log"
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    if ($code -ne 0) { $failed += $name }
    Write-Output "$name exit $code"
}
if ($failed.Count -ne 0) { throw "Failed checks $failed" }
