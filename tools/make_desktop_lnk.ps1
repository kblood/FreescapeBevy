# tools/make_desktop_lnk.ps1 - create/update the FreescapeBevy desktop shortcut.
$ws = New-Object -ComObject WScript.Shell
# User preference (turn 56): game shortcuts live in the AI folder, not the
# bare desktop root.
$lnkPath = 'C:\Users\Caldor\Desktop\AI-projekter\FreescapeBevy.lnk'
$sc = $ws.CreateShortcut($lnkPath)
$sc.TargetPath = 'C:\Devstuff\Tools\Amiga-spil\FreescapeBevy\freescape-engine.exe'
$sc.WorkingDirectory = 'C:\Devstuff\Tools\Amiga-spil\FreescapeBevy'
$sc.IconLocation = 'C:\Devstuff\Tools\Amiga-spil\FreescapeBevy\castlemaster-icon.ico,0'
$sc.Save()
if (Test-Path $lnkPath) { Write-Output 'LNK-OK' } else { Write-Output 'LNK-FAIL' }
# Remove the stale root shortcut created in turn 55.
Remove-Item 'C:\Users\Caldor\Desktop\FreescapeBevy.lnk' -ErrorAction SilentlyContinue
