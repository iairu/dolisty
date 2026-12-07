# Install the Dolisty MSI on a real Windows machine and check the result.
# CI runs this on windows-latest (see .github/workflows/dolisty-msi.yml).
#
# Usage: verify-install.ps1 -Msi <path to .msi> -Out <folder for screenshots and logs>
param(
  [Parameter(Mandatory = $true)][string]$Msi,
  [Parameter(Mandatory = $true)][string]$Out
)
$ErrorActionPreference = 'Stop'
$Msi = (Resolve-Path $Msi).Path
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Native -Name Shell -MemberDefinition @'
[DllImport("shell32.dll", CharSet = CharSet.Unicode)]
public static extern uint ExtractIconEx(string file, int index, IntPtr[] large, IntPtr[] small, uint count);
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
[System.Drawing.Icon]::ExtractAssociatedIcon($lnk).ToBitmap().Save((Join-Path $Out 'shortcut-icon.png'))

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

$app = Start-Process $exe -PassThru -RedirectStandardError "$Out\app-stderr.txt" -RedirectStandardOutput "$Out\app-stdout.txt"
Start-Sleep -Seconds 12
Save-Screenshot 'app-running.png'
if ($app.HasExited) {
  # Dolisty draws with OpenGL 2+. A machine with only Windows' built-in
  # OpenGL 1.1 (such as a hosted CI runner without a GPU driver) cannot open
  # the window; that is the machine, not the installer. Anything else fails.
  $stderr = Get-Content "$Out\app-stderr.txt" -Raw -ErrorAction SilentlyContinue
  Write-Host "dolisty.exe exited with code $($app.ExitCode). stderr:`n$stderr"
  Assert ($stderr -match '(?i)opengl|glutin|\bgl\b|wgl|pixel ?format|glow') 'the app exited only because this machine has no OpenGL 2 driver'
  Write-Host '::warning::The app window could not be checked: this machine has no OpenGL 2 driver.'
} else {
  Write-Host 'ok    the installed Dolisty is still running after 12 seconds'
  Stop-Process -Id $app.Id -Force
}
Start-Sleep -Seconds 2

# 5. Uninstall removes it again.
$p = Start-Process msiexec.exe -ArgumentList '/x', "`"$Msi`"", '/qn', '/l*v', "`"$Out\uninstall.log`"" -Wait -PassThru
Assert ($p.ExitCode -eq 0) "msiexec uninstall exit code is 0 (got $($p.ExitCode))"
Assert (-not (Test-Path $exe)) 'uninstall removed dolisty.exe'
Assert (-not (Test-Path $lnk)) 'uninstall removed the Start menu shortcut'

Write-Host 'All installer checks passed.'
