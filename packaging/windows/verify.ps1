[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$Installer,
    [string]$SevenZip = '7z.exe'
)

# Inspect only. Never execute the installer or the application.
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$setup = (Resolve-Path -LiteralPath $Installer).Path
$source = Join-Path $root 'target/release/sentrix-app.exe'
$expected = ((Get-Content -LiteralPath "$setup.sha256" -Raw) -split '\s+')[0]
if ((Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash -ne $expected) {
    throw 'Unexpected installer SHA-256'
}
$tool = (Get-Command $SevenZip -CommandType Application -ErrorAction Stop).Source
& $tool 't' '--' $setup
if ($LASTEXITCODE -ne 0) {throw '7-Zip archive test failed'}

# The PowerShell 5 pipeline converts binary stdout to text. Use a byte stream
# directly so the digest is computed on the exact payload without writing to disk.
$process = [System.Diagnostics.Process]::new()
$process.StartInfo.FileName = $tool
$process.StartInfo.Arguments = 'x -so -- "' + $setup + '" sentrix-app.exe'
$process.StartInfo.UseShellExecute = $false
$process.StartInfo.CreateNoWindow = $true
$process.StartInfo.RedirectStandardOutput = $true
try {
    [void]$process.Start()
    $actual = (Get-FileHash -InputStream $process.StandardOutput.BaseStream -Algorithm SHA256).Hash
    $process.WaitForExit()
    if ($process.ExitCode -ne 0 -or $actual -ne (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash) {
        throw 'Installer payload differs from target/release/sentrix-app.exe'
    }
    Write-Output "Verified native payload SHA-256 $actual"
} finally {
    $process.Dispose()
}
