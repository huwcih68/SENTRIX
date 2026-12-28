[CmdletBinding()]
param([string]$Binary="target/debug/sentrix-app.exe",[switch]$Matrix,[switch]$Software)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/env.ps1"
Push-Location $root
try {
    $env:SENTRIX_DATA_DIR = Join-Path $root (".local/uitest-" + [guid]::NewGuid())
    $env:SENTRIX_SCREENSHOTS = "$env:SENTRIX_DATA_DIR/shots"
    $inputDir = "$env:SENTRIX_DATA_DIR/input"
    python scripts/qt-fixtures.py $inputDir
    if ($LASTEXITCODE) {throw 'Could not generate test data'}
    $env:SENTRIX_TEST_IMPORT = "$inputDir/session.pcap;$inputDir/test.eve;$inputDir/sshd_config;$root/README.md"
    $env:QT_FORCE_STDERR_LOGGING = 1
    $env:QSG_INFO = 1
    $env:SENTRIX_QA_SIZE = ''
    if ($Software) { $env:QT_QUICK_BACKEND = 'software' }
    Write-Output "Profile $env:SENTRIX_DATA_DIR"
    python -c "import sys,subprocess,pathlib; p=subprocess.run([sys.argv[1]],capture_output=True,timeout=420); pathlib.Path(sys.argv[2]).write_bytes(p.stderr);sys.exit(p.returncode)" $Binary "$env:SENTRIX_DATA_DIR/qt.log"
    if ($LASTEXITCODE) {throw 'Native Qt run failed. Check qt.log'}
    $log = Get-Content -LiteralPath "$env:SENTRIX_DATA_DIR/qt.log" -Raw
    if (!$log.Contains("evidence graph true")) {throw "Evidence graph navigation failed"}
    foreach ($pattern in @('capture 20 rows 257 frame 2 true','capture 21 rows 127 frame 3 true','float 22 true','float 23 true','isolation QA isolated 0 0 0','trace 18 0 145 selected 145','byte36 Destination port 36 2','capture 36 rows 640 frame 1 true')) {
        if (!$log.Contains($pattern)) {throw "Expected $pattern"}
    }
    if ($log -match 'qrc:/ui/|file:///.*\.qml:|ReferenceError|TypeError|failed to load component') {throw 'Review QML errors in qt.log'}
    if ((Get-ChildItem -LiteralPath $env:SENTRIX_SCREENSHOTS -Filter '*.png').Count -ne 39) {throw 'Missing screenshots'}
    Write-Output "Passed. Screenshots $env:SENTRIX_SCREENSHOTS"
    if ($Matrix) {
        python scripts/verify-qt.py
        if ($LASTEXITCODE) {throw 'Scaling matrix failed'}
    }
} finally { Pop-Location }
