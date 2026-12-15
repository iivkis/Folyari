# Verify the actual packaged WebView and IPC, including rejection of an invalid receipt.
$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot '..\target\x86_64-pc-windows-msvc\release\folyari-desktop.exe'
$process = Start-Process -FilePath $exe -ArgumentList '--foundation-smoke' -PassThru
try {
    if (-not $process.WaitForExit(60000)) {
        throw 'Desktop foundation did not complete native IPC smoke within 60 seconds'
    }
    if ($process.ExitCode -ne 42) { throw "Desktop smoke failed: $($process.ExitCode)" }
    Write-Output 'Native WebView/IPC smoke passed'
} finally {
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
}
