# CI-only, match the installed WebView2 version, verify the downloaded Microsoft signature.
$ErrorActionPreference = 'Stop'
$root = Join-Path ${env:ProgramFiles(x86)} 'Microsoft\EdgeWebView\Application'
$runtime = Get-ChildItem $root -Directory | Where-Object {
    $_.Name -match '^\d+\.\d+\.\d+\.\d+$' -and (Test-Path (Join-Path $_.FullName 'msedgewebview2.exe'))
} | Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1
if (!$runtime) { throw 'Installed WebView2 runtime not found' }
$version = $runtime.Name
$directory = Join-Path $env:RUNNER_TEMP "folyari-webdriver-$version"
New-Item $directory -ItemType Directory -Force | Out-Null
$zip = Join-Path $directory 'driver.zip'
Invoke-WebRequest -Uri "https://msedgedriver.microsoft.com/$version/edgedriver_win64.zip" -OutFile $zip
Expand-Archive $zip -DestinationPath $directory -Force
$driver = Join-Path $directory 'msedgedriver.exe'
$signature = Get-AuthenticodeSignature $driver
if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'CN=Microsoft Corporation(?:,|$)') {
    throw 'Edge WebDriver signature verification failed'
}
$actual = & $driver --version
if ($LASTEXITCODE -ne 0 -or $actual -notmatch [regex]::Escape($version)) { throw 'Edge WebDriver version mismatch' }
Write-Output "Matching WebView2/EdgeDriver: $version"
python tests/desktop_e2e.py $driver $runtime.FullName
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
