$ws = New-Object -ComObject WScript.Shell
$p = 'C:\Users\Caldor\Desktop\Castle Master (ScummVM).lnk'
if (Test-Path $p) {
    $s = $ws.CreateShortcut($p)
    Write-Output ("EXISTS -> " + $s.TargetPath + " | WD=" + $s.WorkingDirectory)
} else {
    Write-Output 'MISSING'
}
