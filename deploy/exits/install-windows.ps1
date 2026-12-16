# Run from the trusted release folder as administrator for the current user.
#Requires -RunAsAdministrator
param([Parameter(Mandatory=$true)][string]$RouterSha256)
$ErrorActionPreference = 'Stop'
$Root = Join-Path $env:ProgramFiles 'Anima Exit'
$SID = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$Arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'amd64' }
$Hashes = @{
    amd64 = '51fe912f6b357aca1863a747e9e521603c922fdc1557eecbef5f1271186c76f1'
    arm64 = '6b7e7f617d02b80d62ea6c8feac940cfa476fd6c3006d75365caa38014a07d2d'
}
$Bundle = "sing-box-1.14.9-windows-$Arch"
if (Get-Service AnimaExit -ErrorAction SilentlyContinue) { throw 'AnimaExit is already installed.' }
New-Item -ItemType Directory -Path $Root | Out-Null
Copy-Item "$PSScriptRoot/router-$Arch.exe" "$Root/router.exe"
if ((Get-FileHash "$Root/router.exe").Hash -ne $RouterSha256) { throw 'Invalid router digest.' }
Copy-Item "$PSScriptRoot/$Bundle.zip" "$Root/engine.zip"
if ((Get-FileHash "$Root/engine.zip").Hash -ne $Hashes[$Arch]) { throw 'Invalid routing engine digest.' }
Expand-Archive "$Root/engine.zip" $Root
Copy-Item "$Root/$Bundle/sing-box.exe" "$Root/sing-box.exe"
New-Service -Name AnimaExit -BinaryPathName ('"' + $Root + '\router.exe" ' + $SID) -StartupType Automatic
Start-Service AnimaExit
