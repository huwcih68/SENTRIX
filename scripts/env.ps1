$root = (Resolve-Path "$PSScriptRoot/..").Path
if (Test-Path "$root/.local/cargo/bin/cargo.exe") {
    $env:CARGO_HOME="$root\.local\cargo"
    $env:RUSTUP_HOME="$root\.local\rustup"
    $env:Path="$env:CARGO_HOME\bin;$env:Path"
    $env:TEMP="$root\.local"
    $env:TMP=$env:TEMP
}
$env:CARGO_BUILD_JOBS="7"
$env:CARGO_HTTP_MULTIPLEXING="false"
$env:CARGO_NET_RETRY="5"
$env:PYTHONUTF8="1"

$qtBin = "$root\.local\Qt\6.8.3\msvc2022_64\bin"
if (Test-Path "$qtBin\qmake.exe") {
    $env:QMAKE = "$qtBin\qmake.exe"
    $env:Path = "$qtBin;$env:Path"
}
