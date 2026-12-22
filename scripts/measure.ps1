$ErrorActionPreference='Stop'
$exe=(Resolve-Path target/release/klavune.exe).Path
New-Item benchmarks -ItemType Directory -Force | Out-Null
Start-Process $exe -ArgumentList '--benchmark benchmarks/mixer.json' -Wait -WindowStyle Hidden
Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter 'IDProcess=0' | Out-Null
foreach ($mode in 'idle','active','ui'){
    $timer=[Diagnostics.Stopwatch]::StartNew()
    $proc=Start-Process $exe -ArgumentList "--smoke --$mode" -PassThru -WindowStyle Hidden
    $ready=$proc.WaitForInputIdle(5000)
    $launch=$timer.ElapsedMilliseconds
    Start-Sleep -Milliseconds 900
    $proc.Refresh()
    $cpu=$proc.TotalProcessorTime.TotalSeconds
    $t=$timer.Elapsed.TotalSeconds
    Start-Sleep -Seconds 4
    $proc.Refresh()
    $wall=$timer.Elapsed.TotalSeconds-$t
    $private=(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess=$($proc.Id)").WorkingSetPrivate
    $row=[ordered]@{mode=$mode;ready=$ready;inputIdleMs=$launch;duration=$wall;cpuPercent=100*($proc.TotalProcessorTime.TotalSeconds-$cpu)/$wall/[Environment]::ProcessorCount;workingSet=$proc.WorkingSet64;privateBytes=$proc.PrivateMemorySize64;privateWorkingSet=$private;threads=$proc.Threads.Count}
    if(!$proc.WaitForExit(6000) -or $proc.ExitCode -ne 0){throw "Smoke test failed for $mode"}
    $row.audio=Get-Content benchmarks/smoke.json -Raw | ConvertFrom-Json
    $row | ConvertTo-Json | Set-Content "benchmarks/$mode.json"
    $row | ConvertTo-Json
}
Get-CimInstance Win32_Processor | Select-Object Name,NumberOfLogicalProcessors | ConvertTo-Json | Set-Content benchmarks/cpu.json
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,BuildNumber | ConvertTo-Json | Set-Content benchmarks/os.json
