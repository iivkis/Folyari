# Verify the actual packaged WebView and IPC, including invalid/valid login, session reset, component and Canvas checks.
$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot '..\target\x86_64-pc-windows-msvc\release\folyari-desktop.exe'
$process = Start-Process -FilePath $exe -ArgumentList '--foundation-smoke' -PassThru
try {
    if (-not $process.WaitForExit(60000)) {
        throw 'Desktop login did not complete native smoke within 60 seconds'
    }
    if ($process.ExitCode -ne 42) { throw "Desktop smoke failed: $($process.ExitCode)" }
    Write-Output 'Native WebView/IPC login, spatial Atlas, component and Canvas smoke passed'
} finally {
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
}
