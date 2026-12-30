# Install the Dolisty MSI on a real Windows machine and check the result.
# CI runs this on windows-latest (see .github/workflows/dolisty.yml).
#
# Usage: verify-install.ps1 -Msi <path to .msi> -Out <folder for screenshots and logs>
#                           [-PreviousMsi <an older Dolisty .msi to upgrade from>]
param(
  [Parameter(Mandatory = $true)][string]$Msi,
  [Parameter(Mandatory = $true)][string]$Out,
  [string]$PreviousMsi
)
$ErrorActionPreference = 'Stop'
$Msi = (Resolve-Path $Msi).Path
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Native -Name Shell -MemberDefinition @'
[DllImport("shell32.dll", CharSet = CharSet.Unicode)]
public static extern uint ExtractIconEx(string file, int index, IntPtr[] large, IntPtr[] small, uint count);
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
public static extern uint PrivateExtractIcons(string file, int index, int cx, int cy, IntPtr[] icons, int[] ids, uint count, uint flags);
[DllImport("user32.dll")]
public static extern IntPtr SendMessage(IntPtr hwnd, uint msg, IntPtr wparam, IntPtr lparam);
[DllImport("user32.dll")]
public static extern IntPtr GetClassLongPtr(IntPtr hwnd, int index);
[DllImport("user32.dll")]
public static extern bool ShowWindow(IntPtr hwnd, int cmd);
[DllImport("user32.dll")]
public static extern bool SetForegroundWindow(IntPtr hwnd);
'@

function Save-Screenshot([string]$name) {
  $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bmp = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
  $bmp.Save((Join-Path $Out $name), [System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose(); $bmp.Dispose()
}

function Assert([bool]$ok, [string]$what) {
  if ($ok) { Write-Host "ok    $what" } else { throw "FAILED $what" }
}

$exe = Join-Path $env:ProgramFiles 'Dolisty\dolisty.exe'
$lnk = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\Dolisty.lnk'

# 1. The wizard opens on the license page. Screenshot it, then close it.
$wizard = Start-Process msiexec.exe -ArgumentList '/i', "`"$Msi`"" -PassThru
Start-Sleep -Seconds 20
Save-Screenshot 'wizard-license.png'
Assert (-not $wizard.HasExited) 'the wizard is waiting for the user on its first page'
Stop-Process -Id $wizard.Id -Force
Start-Sleep -Seconds 3
Assert (-not (Test-Path $exe)) 'closing the wizard installed nothing'

# 2. Silent install.
$p = Start-Process msiexec.exe -ArgumentList '/i', "`"$Msi`"", '/qn', '/l*v', "`"$Out\install.log`"" -Wait -PassThru
Assert ($p.ExitCode -eq 0) "msiexec install exit code is 0 (got $($p.ExitCode))"
Assert (Test-Path $exe) "installed $exe"
Assert (Test-Path $lnk) "Start menu shortcut $lnk"

# 3. Icons: in the exe itself, and for Installed apps.
$icons = [Native.Shell]::ExtractIconEx($exe, -1, $null, $null, 0)
Assert ($icons -ge 1) "dolisty.exe carries an icon resource (found $icons)"
[System.Drawing.Icon]::ExtractAssociatedIcon($exe).ToBitmap().Save((Join-Path $Out 'exe-icon.png'))
# Every size Windows asks for is drawn for that size, not scaled from one.
foreach ($size in 16, 20, 24, 32, 40, 48, 64, 256) {
  $handles = New-Object IntPtr[] 1
  $ids = New-Object int[] 1
  $got = [Native.Shell]::PrivateExtractIcons($exe, 0, $size, $size, $handles, $ids, 1, 0)
  Assert ($got -eq 1 -and $handles[0] -ne [IntPtr]::Zero) "dolisty.exe has a ${size} px icon"
  $bmp = [System.Drawing.Icon]::FromHandle($handles[0]).ToBitmap()
  Assert ($bmp.Width -eq $size) "the ${size} px icon is ${size} px wide (got $($bmp.Width))"
  $bmp.Save((Join-Path $Out "exe-icon-$size.png"))
}
[System.Drawing.Icon]::ExtractAssociatedIcon($lnk).ToBitmap().Save((Join-Path $Out 'shortcut-icon.png'))
# The shortcut points straight at the exe, so Start and search use its icon.
$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
Assert ($shortcut.TargetPath -like '*\Dolisty\dolisty.exe') "the shortcut targets dolisty.exe (got '$($shortcut.TargetPath)')"
Assert ($shortcut.IconLocation -eq ',0' -or $shortcut.IconLocation -like '*dolisty.exe,0') "the shortcut takes its icon from the exe (got '$($shortcut.IconLocation)')"

$arp = Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' |
  Where-Object { $_.DisplayName -eq 'Dolisty' }
Assert ($null -ne $arp) 'Dolisty is listed in Installed apps'
# Windows Installer keeps the Installed apps icon as the product's ProductIcon.
$product = Get-ItemProperty 'HKLM:\Software\Classes\Installer\Products\*' |
  Where-Object { $_.ProductName -eq 'Dolisty' }
Assert ($product.ProductIcon -and (Test-Path $product.ProductIcon)) "Installed apps icon file exists ($($product.ProductIcon))"
Assert ($arp.DisplayVersion -match '^\d+\.\d+\.\d+') "Installed apps version ($($arp.DisplayVersion))"

# 4. The installed exe loads and runs, and the app window stays up.
$v = Start-Process $exe -ArgumentList '--version' -Wait -PassThru
Assert ($v.ExitCode -eq 0) "dolisty.exe --version exit code is 0 (got $($v.ExitCode))"

# `dolisty` in a terminal: the install folder is on the system PATH, and
# the console front (dolisty.com) waits for the command and passes its
# output and exit code through.
$com = Join-Path $env:ProgramFiles 'Dolisty\dolisty.com'
$machinePath = [Environment]::GetEnvironmentVariable('Path', 'Machine')
Assert (($machinePath -split ';' | ForEach-Object { $_.TrimEnd('\') }) -contains (Split-Path $exe)) "the system PATH holds $(Split-Path $exe)"
Assert (Test-Path $com) "installed $com"
$env:Path = "$machinePath;$([Environment]::GetEnvironmentVariable('Path', 'User'))"
$found = (Get-Command dolisty -ErrorAction SilentlyContinue).Source
Assert ($found -eq $com) "a terminal runs dolisty.com for dolisty (got '$found')"
$text = & dolisty --version
Assert ($LASTEXITCODE -eq 0 -and "$text" -match '^dolisty \d') "dolisty --version prints the version in the terminal (got '$text', exit code $LASTEXITCODE)"
& dolisty done no-such-task *> $null
Assert ($LASTEXITCODE -ne 0) "dolisty passes a failing command's exit code through (got $LASTEXITCODE)"
# That failing command left $LASTEXITCODE non-zero; the CI step ends with
# `exit $LASTEXITCODE`, so clear it or the job fails after every check passed.
$global:LASTEXITCODE = 0

# A task with a reminder tomorrow morning: the window hands it to Windows.
$add = Start-Process $exe -ArgumentList 'add', '"Install check reminder tomorrow 9:00"' -Wait -PassThru -RedirectStandardOutput "$Out\cli-add.txt"
Assert ($add.ExitCode -eq 0) "dolisty add exit code is 0 (got $($add.ExitCode))"
$taskId = ((Get-Content "$Out\cli-add.txt" -Raw) -split '\s+')[1]
Write-Host "added task $taskId"

$app = Start-Process $exe -PassThru -RedirectStandardError "$Out\app-stderr.txt" -RedirectStandardOutput "$Out\app-stdout.txt"
Start-Sleep -Seconds 12
Save-Screenshot 'app-running.png'
$stderr = Get-Content "$Out\app-stderr.txt" -Raw -ErrorAction SilentlyContinue
if ($stderr) { Write-Host "dolisty.exe stderr:`n$stderr" }
# A machine without an OpenGL 2 driver (this runner) must still get a
# window: the app falls back to Direct3D.
Assert (-not $app.HasExited) "the installed Dolisty is still running after 12 seconds (exit code $(if ($app.HasExited) { $app.ExitCode }))"

# The frameless window carries the Dolisty icon for the taskbar and Alt+Tab.
$app.Refresh()
$hwnd = $app.MainWindowHandle
Assert ($hwnd -ne [IntPtr]::Zero) "Dolisty has a main window ($($app.MainWindowTitle))"
$WM_GETICON = 0x7F
$big = [Native.Shell]::SendMessage($hwnd, $WM_GETICON, [IntPtr]1, [IntPtr]::Zero)
$small = [Native.Shell]::SendMessage($hwnd, $WM_GETICON, [IntPtr]0, [IntPtr]::Zero)
$class = [Native.Shell]::GetClassLongPtr($hwnd, -14)
Assert ($big -ne [IntPtr]::Zero) 'the window has a big (taskbar) icon'
Assert ($small -ne [IntPtr]::Zero) 'the window has a small (Alt+Tab) icon'
Assert ($class -ne [IntPtr]::Zero) 'the window class has the icon too'
[System.Drawing.Icon]::FromHandle($big).ToBitmap().Save((Join-Path $Out 'window-icon-big.png'))
[System.Drawing.Icon]::FromHandle($small).ToBitmap().Save((Join-Path $Out 'window-icon-small.png'))
Stop-Process -Id $app.Id -Force
Start-Sleep -Seconds 2

# Reminders as Windows notifications: the window handed the reminder to
# Windows, which keeps it with Dolisty closed; the notification's links are
# registered; its Done button completes the task.
$sched = Start-Process $exe -ArgumentList '--notifications-scheduled' -Wait -PassThru -RedirectStandardOutput "$Out\notifications-scheduled.txt" -RedirectStandardError "$Out\notifications-scheduled-err.txt"
$scheduled = Get-Content "$Out\notifications-scheduled.txt" -Raw -ErrorAction SilentlyContinue
Write-Host "scheduled notifications:`n$scheduled"
Assert ($sched.ExitCode -eq 0) "reading the scheduled notifications works (exit code $($sched.ExitCode): $(Get-Content "$Out\notifications-scheduled-err.txt" -Raw -ErrorAction SilentlyContinue))"
Assert ($scheduled -match "dolisty\t$taskId") 'the reminder for tomorrow is scheduled with Windows'
$handler = (Get-ItemProperty 'HKCU:\Software\Classes\dolisty\shell\open\command' -ErrorAction SilentlyContinue).'(default)'
Assert ($handler -like '*dolisty.exe*%1*') "dolisty: links open dolisty.exe (got '$handler')"
$aumid = Get-ItemProperty 'HKCU:\Software\Classes\AppUserModelId\app.dolisty.desktop' -ErrorAction SilentlyContinue
Assert ($aumid.DisplayName -eq 'Dolisty') 'notifications are filed under Dolisty'
$test = Start-Process $exe -ArgumentList '--notifications-test' -Wait -PassThru -RedirectStandardError "$Out\notifications-test-err.txt"
Assert ($test.ExitCode -eq 0) "showing a notification works (exit code $($test.ExitCode): $(Get-Content "$Out\notifications-test-err.txt" -Raw -ErrorAction SilentlyContinue))"
Start-Sleep -Seconds 3
Save-Screenshot 'notification.png'
$done = Start-Process $exe -ArgumentList "dolisty:done/$taskId" -Wait -PassThru
Assert ($done.ExitCode -eq 0) "the Done button's link exits cleanly (got $($done.ExitCode))"
Start-Process $exe -ArgumentList 'list', 'all' -Wait -RedirectStandardOutput "$Out\cli-list.txt" | Out-Null
Assert (-not ((Get-Content "$Out\cli-list.txt" -Raw) -match 'Install check reminder')) "the Done button's link completed the task"

# Killed at any moment, also in the middle of a save: a task that was saved
# stays, and the data file is always whole.
$data = Join-Path $env:APPDATA 'Dolisty\data.json'
function Get-Titles { @((Get-Content $data -Raw -Encoding UTF8 | ConvertFrom-Json).tasks | ForEach-Object { $_.title }) }
function Wait-Title([string]$title) {
  foreach ($i in 1..80) {
    # The file can be in the middle of being replaced: look again.
    try { if ((Get-Titles) -contains $title) { return } } catch { }
    Start-Sleep -Milliseconds 250
  }
  Save-Screenshot 'not-saved.png'
  throw "FAILED `"$title`" was not saved"
}
$saved = @()
foreach ($round in 1..5) {
  $app = Start-Process $exe -PassThru
  foreach ($i in 1..60) { $app.Refresh(); if ($app.MainWindowHandle -ne [IntPtr]::Zero) { break }; Start-Sleep -Milliseconds 500 }
  # Killed within its first 5 seconds, Dolisty takes that for a start that
  # failed, and the next one asks in a dialog whether to start safely.
  $starting = Join-Path $env:APPDATA 'Dolisty\starting'
  foreach ($i in 1..80) { if (-not (Test-Path $starting)) { break }; Start-Sleep -Milliseconds 250 }
  Assert (-not (Test-Path $starting)) "round ${round}: Dolisty started well"
  Start-Process $exe -ArgumentList "dolisty:add?title=Saved%20$round" -Wait
  Wait-Title "Saved $round"
  $saved += "Saved $round"
  Start-Process $exe -ArgumentList "dolisty:add?title=Cut%20off%20$round" -Wait
  Start-Sleep -Milliseconds ($round * 160)
  Stop-Process -Id $app.Id -Force
  $app.WaitForExit()
  $titles = Get-Titles
  $lost = @($saved | Where-Object { $titles -notcontains $_ })
  Assert ($lost.Count -eq 0) "killed while saving, round ${round}: nothing lost ($lost)"
}

# Screenshots of the installed app with the sample tasks, for the docs and
# videos (DOLISTY_DEMO never touches the saved file).
# A bigger screen first, where the runner allows it.
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force -ErrorAction Stop; Start-Sleep -Seconds 3 } catch { Write-Host "screen stays at its size: $_" }
foreach ($page in @('today', 'task', 'board', 'calendar')) {
  $env:DOLISTY_DEMO = '1'; $env:DOLISTY_PAGE = $page
  $shot = Start-Process $exe -PassThru
  Start-Sleep -Seconds 8
  # The runner's screen is smaller than the app's default window, so
  # maximize it: the whole window then fits on screen, centred.
  $shot.Refresh()
  if ($shot.MainWindowHandle -ne [IntPtr]::Zero) {
    [Native.Shell]::ShowWindow($shot.MainWindowHandle, 3) | Out-Null
    [Native.Shell]::SetForegroundWindow($shot.MainWindowHandle) | Out-Null
    Start-Sleep -Seconds 2
  }
  Save-Screenshot "app-demo-$page.png"
  Stop-Process -Id $shot.Id -Force
  Start-Sleep -Seconds 2
}
Remove-Item Env:DOLISTY_DEMO, Env:DOLISTY_PAGE

# 5. Uninstall removes it again.
$p = Start-Process msiexec.exe -ArgumentList '/x', "`"$Msi`"", '/qn', '/l*v', "`"$Out\uninstall.log`"" -Wait -PassThru
Assert ($p.ExitCode -eq 0) "msiexec uninstall exit code is 0 (got $($p.ExitCode))"
Assert (-not (Test-Path $exe)) 'uninstall removed dolisty.exe'
Assert (-not (Test-Path $lnk)) 'uninstall removed the Start menu shortcut'
Assert (Test-Path $data) 'uninstall left the tasks'
$machinePath = [Environment]::GetEnvironmentVariable('Path', 'Machine')
Assert (-not (($machinePath -split ';' | ForEach-Object { $_.TrimEnd('\') }) -contains (Split-Path $exe))) 'uninstall took the install folder off the system PATH'

# 6. Upgrade over an older Dolisty: the new exe must be installed in one go,
#    not only after a Repair (0.5.2 and earlier removed the old exe and left
#    none until then).
if ($PreviousMsi) {
  $PreviousMsi = (Resolve-Path $PreviousMsi).Path
  $p = Start-Process msiexec.exe -ArgumentList '/i', "`"$PreviousMsi`"", '/qn', '/l*v', "`"$Out\previous-install.log`"" -Wait -PassThru
  Assert ($p.ExitCode -eq 0) "older Dolisty install exit code is 0 (got $($p.ExitCode))"
  Assert (Test-Path $exe) "older Dolisty installed $exe"
  $oldVersion = (Get-Item $exe).VersionInfo.FileVersion
  Write-Host "older dolisty.exe version: $oldVersion"
  $add = Start-Process $exe -ArgumentList 'add', '"Before the update"' -Wait -PassThru
  Assert ($add.ExitCode -eq 0) 'the older Dolisty adds a task'

  $p = Start-Process msiexec.exe -ArgumentList '/i', "`"$Msi`"", '/qn', '/l*v', "`"$Out\upgrade.log`"" -Wait -PassThru
  Assert ($p.ExitCode -eq 0) "upgrade exit code is 0 (got $($p.ExitCode))"
  Assert (Test-Path $exe) "the upgrade left $exe installed"
  Assert (Test-Path $lnk) 'the upgrade left the Start menu shortcut'
  $arp = @(Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' |
    Where-Object { $_.DisplayName -eq 'Dolisty' })
  Assert ($arp.Count -eq 1) "exactly one Dolisty in Installed apps after the upgrade (found $($arp.Count))"
  $newVersion = (Get-Item $exe).VersionInfo
  $want = ($arp[0].DisplayVersion -split '\.')[0..2] -join '.'
  $got = "$($newVersion.FileMajorPart).$($newVersion.FileMinorPart).$($newVersion.FileBuildPart)"
  Assert ($got -eq $want) "the installed dolisty.exe is the new one ($got, Installed apps says $($arp[0].DisplayVersion))"
  $v = Start-Process $exe -ArgumentList '--version' -Wait -PassThru
  Assert ($v.ExitCode -eq 0) "upgraded dolisty.exe --version exit code is 0 (got $($v.ExitCode))"
  Assert ((Get-Titles) -contains 'Before the update') 'the upgrade kept the tasks'
  $app = Start-Process $exe -PassThru
  Start-Sleep -Seconds 8
  Assert (-not $app.HasExited) 'the upgraded Dolisty starts'
  Assert ((Get-Titles) -contains 'Before the update') 'and still has the tasks'
  Stop-Process -Id $app.Id -Force

  $p = Start-Process msiexec.exe -ArgumentList '/x', "`"$Msi`"", '/qn', '/l*v', "`"$Out\upgrade-uninstall.log`"" -Wait -PassThru
  Assert ($p.ExitCode -eq 0) "uninstall after the upgrade exit code is 0 (got $($p.ExitCode))"
  Assert (-not (Test-Path $exe)) 'uninstall after the upgrade removed dolisty.exe'
}

Write-Host 'All installer checks passed.'
exit 0
# Every failed check throws, so reaching here means success. Exit 0
# explicitly: GitHub's pwsh step ends with `exit $LASTEXITCODE`, which
# would otherwise report the last native command's code (setres, behind
# Set-DisplayResolution, exits 1 even when it applied the resolution).
exit 0
