param([string]$Binary="target/debug/sentrix-app.exe")
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/..").Path
$env:SENTRIX_DATA_DIR = Join-Path $root (".local/uitest-" + [guid]::NewGuid())
$env:SLINT_BACKEND = 'winit-software'
$env:SENTRIX_SCREENSHOTS = "$root/docs/screenshots"
$case = New-Item -ItemType Directory -Path "$env:SENTRIX_DATA_DIR/input" -Force
# Explicitly isolated fixtures. No adapter or network access.
[IO.File]::WriteAllText("$case/sshd_config", "PermitRootLogin yes" + [Environment]::NewLine + "PasswordAuthentication yes")
[IO.File]::WriteAllText("$case/test.eve", '{"event_type":"alert","timestamp":"2026-01-01T00:00:00Z","src_ip":"192.0.2.4","alert":{"signature":"SENTRIX test fixture","severity":2}}')
$hex = 'D4C3B2A1020004000000000000000000FFFF00000100000001000000000000002A0000002A00000000112233445566778899AABB08004500001C0001000040110000C0000201C000020204D2003500080000'
[byte[]]$data = for ($i=0;$i -lt $hex.Length;$i+=2) { [Convert]::ToByte($hex.Substring($i,2),16) }
[IO.File]::WriteAllBytes("$case/test.pcap", $data)
$env:SENTRIX_TEST_IMPORT = "$case/sshd_config;$case/test.eve;$case/test.pcap;$root/docs/RESEARCH.md"
& $Binary
if ($LASTEXITCODE -ne 0) { throw 'Native UI failed' }
Start-Sleep -Seconds 3
0..21 | ForEach-Object {
    $file = Get-Item ("$env:SENTRIX_SCREENSHOTS/page-{0:D2}.png" -f $_)
    if ($file.Length -lt 5000) { throw "Invalid snapshot $file" }
}
Write-Output "UI data: $env:SENTRIX_DATA_DIR"

