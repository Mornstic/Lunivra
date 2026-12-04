param([switch]$Run, [switch]$Background, [string]$SourceExecutable)

$ErrorActionPreference = 'Stop'

function Sync-LunivraLoginStartup {
    param([string]$RegistryPath, [hashtable]$Entries, [string]$Command,
          $ServiceConfig, $Service, [string]$OwnerSid, [hashtable]$Changes = @{})
    $managed = $null -ne $ServiceConfig -and $ServiceConfig.version -eq 1 -and
        $ServiceConfig.enabled -is [bool] -and $ServiceConfig.enabled -and
        $ServiceConfig.owner_sid -eq $OwnerSid -and
        $null -ne $Service -and [string]$Service.Status -eq 'Running' -and
        [string]$Service.StartType -eq 'Automatic'
    # Re-read before changing anything: do not overwrite a concurrent user edit.
    foreach ($name in $Entries.Keys) {
        $key = Get-Item -LiteralPath $RegistryPath -ErrorAction SilentlyContinue
        $current = if ($key) { $key.GetValue($name) } else { $null }
        if ($current -ne $Entries[$name]) { throw "The startup entry '$name' changed during installation." }
    }
    foreach ($name in $Entries.Keys) {
        if ($managed) {
            Remove-ItemProperty -LiteralPath $RegistryPath -Name $name
            $Changes[$name] = $null
        } elseif ($Entries[$name] -ne $Command) {
            Set-ItemProperty -LiteralPath $RegistryPath -Name $name -Value $Command
            $Changes[$name] = $Command
        }
    }
}

if (-not $SourceExecutable) {
    & cargo build --locked --release --features tauri/custom-protocol --manifest-path (Join-Path $PSScriptRoot 'src-tauri\Cargo.toml')
    if ($LASTEXITCODE -ne 0) { throw "Build failed with exit code $LASTEXITCODE." }
    $SourceExecutable = Join-Path $PSScriptRoot 'src-tauri\target\release\openrgb-studio.exe'
}
$source = (Resolve-Path -LiteralPath $SourceExecutable).Path
if ((Get-Item -LiteralPath $source).VersionInfo.ProductName -ne 'Lunivra') { throw 'The executable is not a Lunivra build.' }
$destinationDir = Join-Path $env:LOCALAPPDATA 'Programs\Lunivra'
$destination = Join-Path $destinationDir 'Lunivra.exe'
$legacy = Join-Path $env:LOCALAPPDATA 'Programs\OpenRGBDisplaySync\OpenRGBStudio.exe'
$runPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$startupNames = @('Lunivra', 'OpenRGBDisplaySync', 'OpenRGBStudio')
$originalStartup = @{}
$startupValues = Get-ItemProperty -LiteralPath $runPath -ErrorAction SilentlyContinue
foreach ($name in $startupNames) {
    $property = if ($startupValues) { $startupValues.PSObject.Properties[$name] } else { $null }
    $value = if ($property) { $property.Value } else { $null }
    if ($null -ne $value) {
        $commandMatch = [regex]::Match($value, '^\s*"?([^"\r\n]+?\.exe)"?(?:\s|$)', 'IgnoreCase')
        if (-not $commandMatch.Success -or [IO.Path]::GetFileName($commandMatch.Groups[1].Value) -notin @('Lunivra.exe', 'OpenRGBStudio.exe', 'openrgb-studio.exe')) {
            throw "The startup entry '$name' is not owned by Lunivra. No installation changes made."
        }
        $originalStartup[$name] = $value
    }
}
# Updating the command under its existing name preserves Task Manager's decision.
# A fresh installation never enables login startup implicitly.
$startupCommand = '"' + $destination + '" --startup'
if ($originalStartup.Count -and $startupCommand.Length -gt 260) { throw 'The installation path exceeds the Windows Run command limit.' }

$backupDir = Join-Path $destinationDir ('backups\update-' + (Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
New-Item -ItemType Directory -Force -Path $destinationDir, $backupDir | Out-Null
$stage = Join-Path $destinationDir "Lunivra.stage-$PID.exe"
$replaceBackup = Join-Path $backupDir 'replacement.exe'
$previous = $null
if (Test-Path -LiteralPath $destination) {
    $previous = Join-Path $backupDir 'Lunivra.exe'
    Copy-Item -LiteralPath $destination -Destination $previous
}
Copy-Item -LiteralPath $source -Destination $stage
$sourceHash = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash
if ((Get-FileHash -LiteralPath $stage -Algorithm SHA256).Hash -ne $sourceHash) { throw 'Staged executable checksum mismatch.' }

$shortcutPath = Join-Path ([Environment]::GetFolderPath('Programs')) 'Lunivra.lnk'
$shortcutBackup = Join-Path $backupDir 'Lunivra.lnk'
if (Test-Path -LiteralPath $shortcutPath) { Copy-Item -LiteralPath $shortcutPath -Destination $shortcutBackup }
$running = @(Get-CimInstance Win32_Process -Filter "Name='Lunivra.exe' OR Name='OpenRGBStudio.exe'" | Where-Object { $_.ExecutablePath -in @($destination, $legacy) })
$replaced = $false
$startupChanges = @{}
try {
    foreach ($process in $running) { Stop-Process -Id $process.ProcessId }
    foreach ($process in $running) { Wait-Process -Id $process.ProcessId -Timeout 10 -ErrorAction SilentlyContinue }
    if ($previous) { [IO.File]::Replace($stage, $destination, $replaceBackup, $true) }
    else { Move-Item -LiteralPath $stage -Destination $destination }
    $replaced = $true
    if ((Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash -ne $sourceHash) { throw 'Installed executable checksum mismatch.' }

    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut($shortcutPath)
    $shortcut.TargetPath = $destination
    $shortcut.WorkingDirectory = $destinationDir
    $shortcut.IconLocation = "$destination,0"
    $shortcut.Description = 'Lunivra'
    $shortcut.Save()
    $serviceConfigPath = Join-Path ([Environment]::GetFolderPath('CommonApplicationData')) 'Lunivra\service.json'
    $serviceConfig = if (Test-Path -LiteralPath $serviceConfigPath) { Get-Content -LiteralPath $serviceConfigPath -Raw | ConvertFrom-Json } else { $null }
    $lightingService = Get-Service -Name LunivraLighting -ErrorAction SilentlyContinue
    Sync-LunivraLoginStartup -RegistryPath $runPath -Entries $originalStartup -Command $startupCommand `
        -ServiceConfig $serviceConfig -Service $lightingService -OwnerSid ([Security.Principal.WindowsIdentity]::GetCurrent().User.Value) -Changes $startupChanges

    if ($Run) {
        if ($Background) { Start-Process -FilePath $destination -ArgumentList '--background' -WindowStyle Hidden | Out-Null }
        else { Start-Process -FilePath $destination -WindowStyle Hidden | Out-Null }
    }
    Write-Host "Installed: $destination"
    Write-Host "Version: $((Get-Item -LiteralPath $destination).VersionInfo.ProductVersion)"
    Write-Host "Backup: $backupDir"
} catch {
    if ($replaced) {
        if ($previous) { Copy-Item -LiteralPath $previous -Destination $destination -Force }
        else { Remove-Item -LiteralPath $destination -ErrorAction SilentlyContinue }
    }
    if (Test-Path -LiteralPath $shortcutBackup) { Copy-Item -LiteralPath $shortcutBackup -Destination $shortcutPath -Force }
    elseif (Test-Path -LiteralPath $shortcutPath) { Remove-Item -LiteralPath $shortcutPath }
    foreach ($name in $startupChanges.Keys) {
        $key = Get-Item -LiteralPath $runPath -ErrorAction SilentlyContinue
        $current = if ($key) { $key.GetValue($name) } else { $null }
        if ($current -eq $startupChanges[$name]) {
            Set-ItemProperty -LiteralPath $runPath -Name $name -Value $originalStartup[$name]
        }
    }
    foreach ($process in $running) { Start-Process -FilePath $process.ExecutablePath -ArgumentList '--background' -WindowStyle Hidden | Out-Null }
    throw
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage }
}
