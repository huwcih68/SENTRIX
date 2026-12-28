param([string]$Binary = "target/release/sentrix-app.exe", [int]$Seconds = 12)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/env.ps1"
$root = (Resolve-Path "$PSScriptRoot/..").Path
$env:SENTRIX_DATA_DIR = Join-Path $root (".local/perf-" + [guid]::NewGuid())
$env:QT_QUICK_BACKEND = "software"
$clock = [Diagnostics.Stopwatch]::StartNew()
$process = Start-Process -FilePath (Resolve-Path $Binary) -PassThru
try {
    do {
        Start-Sleep -Milliseconds 25
        $process.Refresh()
        if ($process.HasExited -or $clock.Elapsed.TotalSeconds -gt 30) { throw "No window" }
    } until ($process.MainWindowHandle -ne [IntPtr]::Zero)
    $start = $clock.ElapsedMilliseconds
    Start-Sleep -Seconds 3
    $process.Refresh()
    $before = $process.TotalProcessorTime.TotalSeconds
    $memory = $process.WorkingSet64
    $timer = [Diagnostics.Stopwatch]::StartNew()
    Start-Sleep -Seconds $Seconds
    $process.Refresh()
    $cpu = 100 * ($process.TotalProcessorTime.TotalSeconds - $before) / $timer.Elapsed.TotalSeconds
    [pscustomobject]@{
        WindowMs = $start
        WorkingSetStartMiB = [math]::Round($memory / 1MB, 1)
        WorkingSetEndMiB = [math]::Round($process.WorkingSet64 / 1MB, 1)
        PctSingleCore = [math]::Round($cpu, 2)
        PctMachine = [math]::Round($cpu / [Environment]::ProcessorCount, 2)
        Seconds = $Seconds
        Responding = $process.Responding
    } | ConvertTo-Json
} finally {
    if (!$process.HasExited) { $null = $process.CloseMainWindow(); $null = $process.WaitForExit(8000) }
}
