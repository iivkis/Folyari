# Execute the actual debug-preview WebView; isolate outbound traffic for the tested EXE and WebView2.
$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path (Join-Path $PSScriptRoot '..\target\x86_64-pc-windows-msvc\debug\folyari-desktop.exe')).Path
$report = Join-Path $env:RUNNER_TEMP 'folyari-render-report.json'
$env:FOLYARI_SMOKE_REPORT = $report
$webviews = @(Get-ChildItem (Join-Path ${env:ProgramFiles(x86)} 'Microsoft\EdgeWebView\Application') -Recurse -Filter msedgewebview2.exe -File -ErrorAction Stop)
if (!$webviews.Count) { throw 'WebView2 runtime not found' }
if (Test-Path $report) { Remove-Item $report }
$ruleGroup = 'FOLYARI-CI-' + [guid]::NewGuid().ToString()
$process = $null
try {
    foreach ($path in @($exe) + @($webviews | ForEach-Object FullName)) {
        New-NetFirewallRule -DisplayName $ruleGroup -Group $ruleGroup -Direction Outbound -Action Block -Program $path -Profile Any | Out-Null
    }
    $rules = @(Get-NetFirewallRule -Group $ruleGroup)
    if ($rules.Count -ne ($webviews.Count + 1)) { throw 'Offline firewall setup incomplete' }
    $process = Start-Process -FilePath $exe -ArgumentList '--foundation-smoke' -PassThru
    if (-not $process.WaitForExit(120000)) { throw 'Native smoke exceeded timeout' }
    if ($process.ExitCode -ne 42) { throw "Desktop smoke failed: $($process.ExitCode)" }
    if (!(Test-Path $report)) { throw 'Performance report missing' }
    $data = Get-Content $report -Raw | ConvertFrom-Json
    if ($data.rows.Count -ne 12) { throw 'Incomplete performance matrix' }
    if ($data.liveRaf.count -lt 60) { throw 'Missing live RAF sample' }
    foreach ($row in $data.rows) { if ($row.submit.count -ne 20 -or $row.uncachedSubmit.count -ne 20) { throw 'Incomplete renderer comparison' } }
    Write-Output ("LIVE RAF " + ($data.liveRaf | ConvertTo-Json -Compress))
    Write-Output "BUILD_PROFILE dev (opt-level=0, debug assertions enabled)"
    if ($data.renderer -ne 'Three.js / WebGL 2' -or !$data.adapter) { throw 'WebGL 2 renderer evidence missing' }
    Write-Output "RENDER_ENV $($data.userAgent) | $($data.renderer) | $($data.adapter)"
    foreach ($row in $data.rows) { Write-Output ("PERF " + ($row | ConvertTo-Json -Compress -Depth 5)) }
    Write-Output 'Native WebView/IPC, diagnostics and scoped offline smoke passed'
} finally {
    if ($process -and !$process.HasExited) { Stop-Process -Id $process.Id -Force }
    Get-NetFirewallRule -Group $ruleGroup -ErrorAction SilentlyContinue | Remove-NetFirewallRule -ErrorAction SilentlyContinue
    Remove-Item Env:FOLYARI_SMOKE_REPORT -ErrorAction SilentlyContinue
}
