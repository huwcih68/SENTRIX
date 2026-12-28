[CmdletBinding()]
param([string]$MakeNsis)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$exe = Join-Path $root 'target/release/sentrix-app.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) {
    throw 'Build the native release first with cargo build --release --locked -p sentrix-app'
}
if (!$MakeNsis) {
    $portable = Join-Path $root '.local/nsis/nsis-3.13/Bin/makensis.exe'
    if (Test-Path -LiteralPath $portable) {
        $MakeNsis = $portable
    } else {
        $MakeNsis = (Get-Command makensis.exe -CommandType Application -ErrorAction Stop).Source
    }
}
$manifest = Get-Content -LiteralPath "$root/crates/sentrix-app/Cargo.toml" -Raw
if ($manifest -notmatch '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"') {throw 'Missing numeric package version'}
$version = $Matches[1]
$dist = Join-Path $root dist
New-Item -ItemType Directory -Path $dist -Force | Out-Null
$output = Join-Path $dist "SENTRIX-$version-windows-x64-setup.exe"
& $MakeNsis '/V3' "/DVERSION=$version" "/DOUTPUT=$output" "/DBINARY=$exe" "$PSScriptRoot/sentrix.nsi"
if ($LASTEXITCODE -ne 0) {throw "NSIS returned $LASTEXITCODE"}
$hash = (Get-FileHash -LiteralPath $output -Algorithm SHA256).Hash.ToLowerInvariant()
"$hash  $([IO.Path]::GetFileName($output))" | Set-Content -LiteralPath "$output.sha256" -Encoding Ascii
Write-Output "Built $output ($hash)"
