# Run the real deployment helper against isolated registry keys. No services or lights are changed.
$ErrorActionPreference = 'Stop'
$scriptPath = Join-Path $PSScriptRoot '..\deploy.ps1'
$tokens = $null; $parseErrors = $null
$ast = [Management.Automation.Language.Parser]::ParseFile($scriptPath, [ref]$tokens, [ref]$parseErrors)
if ($parseErrors.Count) { throw ($parseErrors | Out-String) }
$helper = $ast.Find({ param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -eq 'Sync-LunivraLoginStartup' }, $true)
if (-not $helper) { throw 'Deployment startup helper is missing.' }
. ([scriptblock]::Create($helper.Extent.Text))

$sandbox = 'HKCU:\Software\LunivraDeployTests\' + [guid]::NewGuid().ToString('N')
$runPath = Join-Path $sandbox 'Run'
$approvalPath = Join-Path $sandbox 'Approval'
$old = '"C:\Old\OpenRGBStudio.exe" --startup'
$updated = '"C:\Apps\Lunivra\Lunivra.exe" --startup'
$ownerSid = 'test-owner'
$config = [pscustomobject]@{ version = 1; enabled = $true; owner_sid = $ownerSid }
$service = [pscustomobject]@{ Status = 'Running'; StartType = 'Automatic' }
$checks = [Collections.Generic.List[string]]::new()
function Assert-True($Value, [string]$Message) { if (-not $Value) { throw $Message } }
function Set-RunValue([string]$Name, [string]$Value) { Set-ItemProperty -LiteralPath $runPath -Name $Name -Value $Value }
function Read-RunValue([string]$Name) { (Get-Item -LiteralPath $runPath).GetValue($Name) }
function Sync-Entries([hashtable]$Entries, $ConfigValue = $config, $ServiceValue = $service) {
    Sync-LunivraLoginStartup -RegistryPath $runPath -Entries $Entries -Command $updated `
        -ServiceConfig $ConfigValue -Service $ServiceValue -OwnerSid $ownerSid
}
try {
    New-Item -Path $runPath, $approvalPath -Force | Out-Null
    $blocked = [byte[]](3,0,0,0,0,0,0,0,0,0,0,0)
    New-ItemProperty -LiteralPath $approvalPath -Name Lunivra -PropertyType Binary -Value $blocked | Out-Null
    Set-RunValue OtherApp 'unchanged'
    $entries = @{}
    foreach ($name in @('Lunivra','OpenRGBDisplaySync','OpenRGBStudio')) {
        Set-RunValue $name $old; $entries[$name] = $old
    }
    Sync-Entries $entries
    foreach ($name in $entries.Keys) { Assert-True ($null -eq (Read-RunValue $name)) "Managed deployment retained $name" }
    Assert-True ((Read-RunValue OtherApp) -eq 'unchanged') 'Unrelated startup value changed.'
    $actual = Get-ItemPropertyValue -LiteralPath $approvalPath -Name Lunivra
    Assert-True ([Convert]::ToBase64String($actual) -eq [Convert]::ToBase64String($blocked)) 'Windows approval state changed.'
    $checks.Add('Managed deployment removes owned login items and preserves other apps and Windows approval')

    foreach ($scenario in @(
        @{ Name='no service'; ConfigValue=$null; ServiceValue=$null },
        @{ Name='disabled recovery'; ConfigValue=[pscustomobject]@{version=1;enabled=$false;owner_sid=$ownerSid}; ServiceValue=$service },
        @{ Name='stopped service'; ConfigValue=$config; ServiceValue=[pscustomobject]@{Status='Stopped';StartType='Automatic'} },
        @{ Name='manual service'; ConfigValue=$config; ServiceValue=[pscustomobject]@{Status='Running';StartType='Manual'} },
        @{ Name='another owner'; ConfigValue=[pscustomobject]@{version=1;enabled=$true;owner_sid='someone-else'}; ServiceValue=$service },
        @{ Name='invalid enabled field'; ConfigValue=[pscustomobject]@{version=1;enabled='true';owner_sid=$ownerSid}; ServiceValue=$service }
    )) {
        Set-RunValue Lunivra $old
        Sync-Entries @{Lunivra=$old} $scenario.ConfigValue $scenario.ServiceValue
        Assert-True ((Read-RunValue Lunivra) -eq $updated) "Lost standalone startup for $($scenario.Name)"
    }
    $checks.Add('Standalone, stopped, manual, unowned and invalid service states preserve existing login choice')

    Remove-ItemProperty -LiteralPath $runPath -Name Lunivra
    Sync-Entries @{}
    Sync-Entries @{} $null $null
    Assert-True ($null -eq (Read-RunValue Lunivra)) 'Fresh installation enabled login startup.'
    $checks.Add('Fresh installation does not add login startup')

    Set-RunValue Lunivra $old
    Set-RunValue OpenRGBStudio 'user-changed-command'
    $failed = $false
    try { Sync-Entries @{Lunivra=$old; OpenRGBStudio=$old} } catch { $failed = $true }
    Assert-True $failed 'Concurrent registry edit was overwritten.'
    Assert-True ((Read-RunValue Lunivra) -eq $old) 'Partial cleanup before conflict validation.'
    Assert-True ((Read-RunValue OpenRGBStudio) -eq 'user-changed-command') 'Concurrent user edit was changed.'
    $checks.Add('Concurrent user edits fail before any startup values change')
    [pscustomobject]@{passed=$true;checks=$checks} | ConvertTo-Json -Depth 3
} finally {
    # Only this unique, explicitly bounded test key is removed.
    if (-not $sandbox.StartsWith('HKCU:\Software\LunivraDeployTests\')) { throw 'Invalid test cleanup path.' }
    Remove-Item -LiteralPath $sandbox -Recurse -Force -ErrorAction SilentlyContinue
}
