# Installs or updates 151W from the latest GitHub release (Windows 10/11, x64).
# The same command is used for the first install and for every update.
$ErrorActionPreference = 'Stop'

$Repo = 'it31wasdrexm/151W'
$LatestReleaseApi = "https://api.github.com/repos/$Repo/releases/latest"

$release = Invoke-RestMethod $LatestReleaseApi -Headers @{ 'User-Agent' = '151W-installer' }
$asset = $release.assets | Where-Object name -like '*-setup.exe' | Select-Object -First 1
if (-not $asset) {
    throw "No Windows installer found in the latest release of $Repo."
}

$installer = Join-Path $env:TEMP $asset.name
Write-Host "Downloading $($asset.name)..."
Invoke-WebRequest $asset.browser_download_url -OutFile $installer -UseBasicParsing

# A running copy would block the update of its files.
Get-Process 151W -ErrorAction SilentlyContinue | Stop-Process

Write-Host 'Installing...'
Start-Process $installer -ArgumentList '/S' -Wait
Remove-Item $installer
Write-Host 'Done. Start 151W from the Start menu.'
