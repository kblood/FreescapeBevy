<#
.SYNOPSIS
  Restarts a pi session process so it re-reads ~/.pi/agent/models.json
  (e.g. after adding "image" to a model's input array).

.DESCRIPTION
  pi runs as:  node cli.js --mode rpc --session <file>.jsonl --extension <t3-ext>
  launched by the T3 Code app. The conversation is persisted in the .jsonl
  session file, so killing the process is safe: T3 normally relaunches pi
  (usually on the next message you send in the thread). The fresh process
  re-reads models.json, which is what a restart is for.

  Run from the machine where pi runs (4CE for the Basalt-on-N09 setup).

.PARAMETER TargetPid   Kill this specific pi process id instead of searching.
.PARAMETER DryRun      Only show what would be killed; kill nothing.
.PARAMETER Yes         Skip the confirmation prompt.

.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File restart-pi-session.ps1 -DryRun
#>
param(
  [int]$TargetPid = 0,
  [switch]$DryRun,
  [switch]$Yes
)
$ErrorActionPreference = 'Stop'

function Get-PiProcesses {
  @(Get-CimInstance Win32_Process -Filter "Name='node.exe'" | Where-Object {
    $_.CommandLine -and
    $_.CommandLine -match 'pi-coding-agent' -and
    $_.CommandLine -match '--mode"?\s+"?rpc'
  })
}

if ($TargetPid) { $procs = @(Get-PiProcesses | Where-Object { $_.ProcessId -eq $TargetPid }) }
else            { $procs = @(Get-PiProcesses) }
if ($procs.Count -eq 0) { Write-Host 'No pi RPC process found.'; exit 1 }

Write-Host 'pi RPC processes found:'
foreach ($p in $procs) {
  $sess = if ($p.CommandLine -match '--session"?\s+"?([^"\s]+\.jsonl)') { $Matches[1] } else { '(unknown session)' }
  Write-Host ("  PID {0}  session: {1}" -f $p.ProcessId, (Split-Path $sess -Leaf))
}

$target = $procs
if ($procs.Count -gt 1 -and -not $TargetPid) {
  $sel = Read-Host 'More than one pi process. Which PID should be killed? (enter PID, or q to abort)'
  if ($sel -eq 'q') { Write-Host 'Aborted.'; exit 0 }
  $target = @($procs | Where-Object { "$($_.ProcessId)" -eq $sel })
  if ($target.Count -eq 0) { Write-Host 'PID not in list.'; exit 1 }
}

if ($DryRun) { Write-Host 'Dry run - nothing killed.'; exit 0 }

Write-Host 'WARNING: this kills the pi process. The conversation stays saved in the session file;'
Write-Host 'T3 relaunches pi (normally on your next message in the thread).'
if (-not $Yes) {
  $ans = Read-Host 'Continue? (y/N)'
  if ($ans -ne 'y') { Write-Host 'Aborted.'; exit 0 }
}

foreach ($p in $target) {
  Write-Host ("Killing PID {0} ..." -f $p.ProcessId)
  Stop-Process -Id $p.ProcessId -Force
}

Write-Host 'Waiting up to 60 s for T3 to respawn pi ...'
$deadline = (Get-Date).AddSeconds(60)
while ((Get-Date) -lt $deadline) {
  Start-Sleep -Seconds 3
  $new = Get-PiProcesses
  if ($new.Count -gt 0) {
    Write-Host ("pi respawned: PID " + (($new | ForEach-Object { $_.ProcessId }) -join ', '))
    Write-Host 'Done - the fresh process has re-read models.json.'
    exit 0
  }
}
Write-Warning 'No respawn within 60 s.'
Write-Host 'Send any message in the T3 thread - T3 normally relaunches pi on the next message.'
Write-Host 'If the thread stays dead, reopen it from the T3 UI (the session file is preserved).'
exit 2