$ws = New-Object -ComObject WScript.Shell
foreach ($p in @('C:\Users\Caldor\Desktop\AI-projekter\FreescapeBevy.lnk', 'C:\Users\Caldor\Desktop\AI-projekter\FreescapeBevy-Debug.lnk', 'C:\Users\Caldor\Desktop\Castle Master (ScummVM).lnk')) {
    if (Test-Path $p) {
        $s = $ws.CreateShortcut($p)
        Write-Output ($p + ' -> ' + $s.TargetPath + ' | WD=' + $s.WorkingDirectory)
    } else {
        Write-Output ($p + ' -> MISSING')
    }
}
