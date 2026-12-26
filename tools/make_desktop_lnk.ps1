# tools/make_desktop_lnk.ps1 - create/update the FreescapeBevy desktop shortcut.
$ws = New-Object -ComObject WScript.Shell
$sc = $ws.CreateShortcut('C:\Users\Caldor\Desktop\FreescapeBevy.lnk')
$sc.TargetPath = 'C:\Devstuff\Tools\Amiga-spil\FreescapeBevy\freescape-engine.exe'
$sc.WorkingDirectory = 'C:\Devstuff\Tools\Amiga-spil\FreescapeBevy'
$sc.IconLocation = 'C:\Devstuff\Tools\Amiga-spil\FreescapeBevy\castlemaster-icon.ico,0'
$sc.Save()
if (Test-Path 'C:\Users\Caldor\Desktop\FreescapeBevy.lnk') { Write-Output 'LNK-OK' } else { Write-Output 'LNK-FAIL' }
