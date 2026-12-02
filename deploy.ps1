param([switch]$Run, [switch]$Background)

$ErrorActionPreference = 'Stop'
$manifest = Join-Path $PSScriptRoot 'src-tauri\Cargo.toml'
& cargo build --locked --release --features tauri/custom-protocol --manifest-path $manifest
if ($LASTEXITCODE -ne 0) { throw "Build failed with exit code $LASTEXITCODE." }

$source = Join-Path $PSScriptRoot 'src-tauri\target\release\openrgb-studio.exe'
$destinationDir = Join-Path $env:LOCALAPPDATA 'Programs\OpenRGBDisplaySync'
$destination = Join-Path $destinationDir 'OpenRGBStudio.exe'
$backupDir = Join-Path $destinationDir 'backups'
New-Item -ItemType Directory -Force -Path $destinationDir, $backupDir | Out-Null
$stage = Join-Path $destinationDir "OpenRGBStudio.stage-$PID.exe"
$replaceBackup = Join-Path $destinationDir "OpenRGBStudio.replace-$PID.exe"
$previous = $null
if (Test-Path -LiteralPath $destination) {
    $previous = Join-Path $backupDir ("OpenRGBStudio-{0}.exe" -f (Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
    Copy-Item -LiteralPath $destination -Destination $previous
}
Copy-Item -LiteralPath $source -Destination $stage
$sourceHash = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash
if ((Get-FileHash -LiteralPath $stage -Algorithm SHA256).Hash -ne $sourceHash) { throw 'Staged executable checksum mismatch.' }

$running = @(Get-CimInstance Win32_Process -Filter "Name='OpenRGBStudio.exe'" | Where-Object { $_.ExecutablePath -eq $destination })
$stopped = $false
$replaced = $false
try {
    foreach ($process in $running) { Stop-Process -Id $process.ProcessId; $stopped = $true }
    foreach ($process in $running) { Wait-Process -Id $process.ProcessId -Timeout 10 -ErrorAction SilentlyContinue }
    if ($previous) {
        [IO.File]::Replace($stage, $destination, $replaceBackup, $true)
    } else {
        Move-Item -LiteralPath $stage -Destination $destination
    }
    $replaced = $true
    if ((Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash -ne $sourceHash) { throw 'Installed executable checksum mismatch.' }
    if ($Run) {
        if ($Background) { Start-Process -FilePath $destination -ArgumentList '--background' -WindowStyle Hidden | Out-Null }
        else { Start-Process -FilePath $destination -WindowStyle Hidden | Out-Null }
    }
    if (Test-Path -LiteralPath $replaceBackup) { Remove-Item -LiteralPath $replaceBackup }
    Write-Host "Installed: $destination"
    if ($previous) { Write-Host "Previous version: $previous" }
} catch {
    if ($replaced -and $previous) { Copy-Item -LiteralPath $previous -Destination $destination -Force }
    if ($stopped -and $previous) { Start-Process -FilePath $destination -WindowStyle Hidden | Out-Null }
    throw
}
