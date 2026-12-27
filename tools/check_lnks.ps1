$ws = New-Object -ComObject WScript.Shell
foreach ($p in @('C:\Users\Caldor\Desktop\AI-projekter\FreescapeBevy.lnk', 'C:\Users\Caldor\Desktop\AI-projekter\Castle Master (FreescapeBevy).lnk')) {
    $s = $ws.CreateShortcut($p)
    Write-Output ($p + ' -> ' + $s.TargetPath + ' | WD=' + $s.WorkingDirectory)
}
