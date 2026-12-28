[CmdletBinding()]
param([string]$MakeNsis, [switch]$PortableOnly, [string]$CrtDir, [string]$OutputDirectory)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/../../scripts/env.ps1"
$exe = "$root/target/release/sentrix-app.exe"
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) {throw 'Build sentrix-app --release first'}
$manifest = Get-Content -LiteralPath "$root/crates/sentrix-app/Cargo.toml" -Raw
if ($manifest -notmatch '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"') {throw 'Missing numeric package version'}
$version = $Matches[1]
$dist = if ($OutputDirectory) {
    $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
} else {
    Join-Path $root dist
}
$name = "SENTRIX-$version-windows-x64"
$work = Join-Path $root ("target/packaging/qt-" + [guid]::NewGuid())
$stage = Join-Path $work $name
New-Item -ItemType Directory -Path $dist,$stage,"$stage/notices" -Force | Out-Null
Copy-Item -LiteralPath $exe -Destination $stage
$sdk = Get-ChildItem "C:/Program Files (x86)/Windows Kits/10/bin/*/x64/dxcompiler.dll" -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1
if ($sdk) { $env:Path = $sdk.DirectoryName + ';' + $env:Path }
# Qt reports optional deployment warnings on stderr. Its exit status is authoritative.
$ErrorActionPreference = 'Continue'
& windeployqt.exe --release --qmldir "$root/ui" --no-translations --no-compiler-runtime --no-opengl-sw "$stage/sentrix-app.exe"
$result = $LASTEXITCODE
$ErrorActionPreference = 'Stop'
if ($result) {throw "Qt deployment failed ($result)"}
if (!$CrtDir) {
    $CrtDir = Get-ChildItem "$env:ProgramFiles/Microsoft Visual Studio/*/*/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT" -Directory |
      Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
}
if (!$CrtDir) {throw 'Specify -CrtDir with the MSVC x64 redistributable directory'}
Copy-Item "$CrtDir/*.dll" -Destination $stage
Copy-Item "$root/assets/fonts/*-OFL.txt","$root/packaging/notices/*-only.txt" -Destination "$stage/notices"
foreach ($notice in @("$root/docs/THIRD_PARTY_LICENSES.md", "$root/docs/DEPENDENCIES.md")) {
    if (Test-Path -LiteralPath $notice -PathType Leaf) {
        Copy-Item -LiteralPath $notice -Destination "$stage/notices"
    }
}
Copy-Item "$root/assets/icons/LICENSE" -Destination "$stage/notices/lucide-LICENSE.txt"
@('[Paths]','Prefix=.','Plugins=.','QmlImports=qml') | Set-Content "$stage/qt.conf" -Encoding Ascii
foreach ($need in @('Qt6Quick.dll','imageformats/qsvg.dll','platforms/qwindows.dll','qml/QtQuick/Effects/qmldir','qml/QtQuick/Controls/Basic/qmldir')) {
    if (!(Test-Path -LiteralPath "$stage/$need")) {throw "Missing $need"}
}
function Write-SentrixDigest([string]$FilePath) {
    $hash = (Get-FileHash -LiteralPath $FilePath -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $([IO.Path]::GetFileName($FilePath))" | Set-Content -LiteralPath "$FilePath.sha256" -Encoding Ascii
    Write-Output "Built $FilePath ($hash)"
}
Write-Output "Stage $stage"
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($stage,"$work/$name.zip",[IO.Compression.CompressionLevel]::Optimal,$true)
Copy-Item -LiteralPath "$work/$name.zip" -Destination "$dist/$name.zip" -Force
Write-SentrixDigest "$dist/$name.zip"
if ($PortableOnly) {return}
if (!$MakeNsis) {
    $MakeNsis = "$root/.local/nsis/nsis-3.13/Bin/makensis.exe"
    if (!(Test-Path $MakeNsis)) { $MakeNsis = (Get-Command makensis.exe -CommandType Application).Source }
}
# Only remove installed files. Never remove a non-empty user directory recursively.
$delete = foreach ($file in Get-ChildItem -LiteralPath $stage -Recurse -File) {
    $relative = $file.FullName.Substring($stage.Length+1)
    if ($relative -ne 'sentrix-app.exe') {'Delete "$INSTDIR\' + $relative + '"'}
}
$delete += foreach ($folder in Get-ChildItem -LiteralPath $stage -Recurse -Directory | Sort-Object FullName -Descending) {
    'RMDir "$INSTDIR\' + $folder.FullName.Substring($stage.Length+1) + '"'
}
$delete | Set-Content -LiteralPath "$work/uninstall.nsh" -Encoding UTF8
$output = Join-Path $dist "$name-setup.exe"
& $MakeNsis '/V2' "/DVERSION=$version" "/DOUTPUT=$output" "/DBUNDLE=$stage" "/DDELETE_MANIFEST=$work\uninstall.nsh" "$PSScriptRoot/sentrix.nsi"
if ($LASTEXITCODE) {throw "NSIS returned $LASTEXITCODE"}
Write-SentrixDigest $output
