# tools/make_debug_lnk.ps1 - FreescapeBevy DEBUG build shortcut (AI-projekter).
$lnkPath = 'C:\Users\Caldor\Desktop\AI-projekter\FreescapeBevy-Debug.lnk'
$ws = New-Object -ComObject WScript.Shell
$sc = $ws.CreateShortcut($lnkPath)
$sc.TargetPath = 'C:\Devstuff\GameDev\FreescapeBevy\target\fixbuild\debug\freescape-engine.exe'
$sc.WorkingDirectory = 'C:\Devstuff\GameDev\FreescapeBevy'
$sc.IconLocation = 'C:\Devstuff\Tools\Amiga-spil\FreescapeBevy\castlemaster-icon.ico,0'
$sc.Save()
if (Test-Path $lnkPath) { Write-Output 'DEBUG-LNK-OK' } else { Write-Output 'DEBUG-LNK-FAIL' }
