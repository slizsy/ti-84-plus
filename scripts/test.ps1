# Runs every expression in tests/cases.tsv through the calculator engine and
# compares the result with the expected output. Rows expected as "?" are printed
# for manual review. Usage:  powershell -File scripts\test.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    cargo build --quiet
    $tmp = Join-Path $env:TEMP "gx84-tests"
    New-Item -ItemType Directory -Force $tmp | Out-Null
    $env:GX84_STATE = Join-Path $tmp "state.json"
    Remove-Item $env:GX84_STATE -ErrorAction SilentlyContinue

    $utf8 = New-Object System.Text.UTF8Encoding $false
    $cases = [IO.File]::ReadAllLines((Join-Path $root "tests\cases.tsv"), $utf8)
    $inputs = foreach ($c in $cases) { $c.Split("`t")[0] }
    [IO.File]::WriteAllLines("$tmp\in.txt", [string[]]$inputs, $utf8)

    $exe = Join-Path $root "target\debug\gx84.exe"
    Start-Process -FilePath $exe -Wait -ArgumentList "--shot", "$tmp\x.png", "--eval", "$tmp\in.txt", "--evalout", "$tmp\out.txt"
    $results = [IO.File]::ReadAllLines("$tmp\out.txt", $utf8)

    $pass = 0; $fail = 0
    for ($i = 0; $i -lt $cases.Count; $i++) {
        $parts = $cases[$i].Split("`t")
        $got = $results[$i].Split("`t")[1]
        if ($parts[1] -eq '?') { Write-Host ("  ?   {0}  =>  {1}" -f $parts[0], $got) -ForegroundColor DarkGray }
        elseif ($parts[1] -ceq $got) { $pass++ }
        else { $fail++; Write-Host ("FAIL  {0}  =>  {1}   (expected {2})" -f $parts[0], $got, $parts[1]) -ForegroundColor Red }
    }
    Write-Host ""
    Write-Host ("{0} passed, {1} failed" -f $pass, $fail) -ForegroundColor $(if ($fail) { 'Red' } else { 'Green' })
    if ($fail) { exit 1 }
}
finally { Pop-Location }
