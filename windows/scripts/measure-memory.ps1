<#
.SYNOPSIS
  Замер памяти 151W на Windows с разными флагами WebView2.

.DESCRIPTION
  Считает процесс лаунчера и все его дочерние процессы (msedgewebview2.exe).
  Память = "рабочий набор (частный)", как в столбце "Память" Диспетчера задач.
  Флаги передаются через переменную WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS,
  поэтому пересобирать приложение для каждого варианта не нужно.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\measure-memory.ps1

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\measure-memory.ps1 -Only default,low-end
#>
param(
    [string]$AppPath = "$env:LOCALAPPDATA\151W\151W.exe",
    [string[]]$Only = @(),
    [int]$PlaySeconds = 60,
    [int]$MinimizedSeconds = 30
)

$ErrorActionPreference = 'Stop'

# Флаги, которые Tauri ставит по умолчанию. Переменная окружения заменяет их целиком,
# поэтому добавляем их в каждый вариант.
$TauriDefaults = '--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection'

$Variants = [ordered]@{
    'default'        = $TauriDefaults
    'low-end'        = "$TauriDefaults --enable-low-end-device-mode"
    'in-process-gpu' = "$TauriDefaults --in-process-gpu"
    'no-gpu'         = "$TauriDefaults --disable-gpu --disable-gpu-compositing"
    'js-small'       = "$TauriDefaults --js-flags=--optimize-for-size"
}

function Get-ProcessTree([int]$RootId) {
    $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, Name, CommandLine
    $tree = @($all | Where-Object ProcessId -eq $RootId)
    $queue = [System.Collections.Generic.Queue[int]]::new()
    $queue.Enqueue($RootId)

    while ($queue.Count -gt 0) {
        $parentId = $queue.Dequeue()
        foreach ($child in $all | Where-Object ParentProcessId -eq $parentId) {
            $tree += $child
            $queue.Enqueue([int]$child.ProcessId)
        }
    }
    $tree
}

function Get-ProcessRole($Process) {
    if ($Process.Name -ne 'msedgewebview2.exe') { return 'launcher' }

    $commandLine = [string]$Process.CommandLine
    if ($commandLine -match '--utility-sub-type=([\w.]+)') { return "utility: $($Matches[1])" }
    if ($commandLine -match '--type=([\w-]+)') { return $Matches[1] }
    'browser'
}

function Measure-AppMemory([int]$RootId) {
    $privateBytesById = @{}
    foreach ($counter in Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Property IDProcess, WorkingSetPrivate) {
        $privateBytesById[[int]$counter.IDProcess] = [long]$counter.WorkingSetPrivate
    }

    foreach ($process in Get-ProcessTree $RootId) {
        [pscustomobject]@{
            Role = Get-ProcessRole $process
            Pid  = $process.ProcessId
            MB   = [math]::Round($privateBytesById[[int]$process.ProcessId] / 1MB)
        }
    }
}

# Печатает таблицу по процессам и возвращает сумму в МБ.
function Show-Measurement($Rows, [string]$Title) {
    Write-Host "`n--- $Title ---"
    $Rows | Sort-Object MB -Descending | Format-Table Role, Pid, MB -AutoSize | Out-Host
    $total = ($Rows | Measure-Object MB -Sum).Sum
    Write-Host "Итого: $total МБ" -ForegroundColor Cyan
    $total
}

function Stop-App([System.Diagnostics.Process]$App) {
    $treeIds = @((Get-ProcessTree $App.Id).ProcessId)

    $null = $App.CloseMainWindow()
    if (-not $App.WaitForExit(10000)) { Stop-Process -Id $App.Id -Force }

    # Старый WebView2 должен завершиться, иначе следующий вариант подхватит его со старыми флагами.
    Wait-Process -Id $treeIds -Timeout 15 -ErrorAction SilentlyContinue
    Stop-Process -Id $treeIds -Force -ErrorAction SilentlyContinue
}

if (-not (Test-Path $AppPath)) {
    $besideScript = Join-Path $PSScriptRoot '151W.exe'
    if (-not (Test-Path $besideScript)) {
        throw "Не найден $AppPath. Укажите путь: -AppPath 'C:\путь\151W.exe'"
    }
    $AppPath = $besideScript
}
if (Get-Process 151W -ErrorAction SilentlyContinue) {
    throw 'Сначала закройте 151W.'
}

$selected = if ($Only) { $Only } else { $Variants.Keys }

$results = foreach ($name in $selected) {
    if (-not $Variants.Contains($name)) {
        Write-Warning "Неизвестный вариант: $name"
        continue
    }

    Write-Host "`n===== $name =====" -ForegroundColor Yellow
    Write-Host "Флаги: $($Variants[$name])"
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $Variants[$name]
    $app = Start-Process $AppPath -PassThru

    $null = Read-Host 'Откройте Spotify, включите трек и нажмите Enter (окно не сворачивайте)'
    Write-Host "Ждём $PlaySeconds с, пока память устоится..."
    Start-Sleep -Seconds $PlaySeconds
    $openMB = Show-Measurement (Measure-AppMemory $app.Id) 'окно открыто'

    $null = Read-Host 'Сверните окно лаунчера и нажмите Enter'
    Write-Host "Ждём $MinimizedSeconds с..."
    Start-Sleep -Seconds $MinimizedSeconds
    $minimizedMB = Show-Measurement (Measure-AppMemory $app.Id) 'окно свёрнуто'

    $played = Read-Host 'Музыка играла без сбоев всё это время? (y/n)'
    Stop-App $app

    [pscustomobject]@{
        Variant     = $name
        OpenMB      = $openMB
        MinimizedMB = $minimizedMB
        Played      = $played
    }
}

Remove-Item Env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue

Write-Host "`n===== Сводка =====" -ForegroundColor Yellow
$results | Format-Table -AutoSize | Out-Host

$csvPath = Join-Path $PSScriptRoot 'memory-results.csv'
$results | Export-Csv $csvPath -NoTypeInformation -Encoding UTF8
Write-Host "Сохранено: $csvPath"
