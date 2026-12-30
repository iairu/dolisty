<#
.SYNOPSIS
Signs a published Dolisty release with the key that only you have.

.DESCRIPTION
Run it on your own computer, never in GitHub Actions: the point of the key is
that GitHub does not have it. Works in Windows PowerShell and PowerShell 7,
and needs only ssh-keygen, which Windows 10 and 11, macOS and Linux bring.
See docs/RELEASING.md.

  Scripts\sign_release.ps1 -NewKey     once: make the key
  Scripts\sign_release.ps1             sign the newest release
  Scripts\sign_release.ps1 0.9.2       sign that version

It downloads every package of the release, compares them with the checksums
the build wrote, signs the list and adds SHA256SUMS.txt and
SHA256SUMS.txt.sig to the release (with the gh command, or by hand in the
browser when gh is not there).
#>
[CmdletBinding()]
param(
  [Parameter(Position = 0)][string]$Version,
  [string]$Key = (Join-Path (Join-Path $HOME '.dolisty') 'release-key'),
  [switch]$NewKey,
  # Sign without asking, also when a package is missing.
  [switch]$Yes,
  # Only leave the two files in this folder.
  [string]$Out,
  [string]$Api = 'https://api.github.com/repos/iairu/dolisty'
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'  # its bar makes downloads very slow
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
$Namespace = 'dolisty-release'
$Repo = 'iairu/dolisty'

if (-not (Get-Command ssh-keygen -ErrorAction SilentlyContinue)) {
  throw 'ssh-keygen is missing. On Windows: Settings > System > Optional features > OpenSSH Client.'
}

if ($NewKey) {
  if (Test-Path $Key) { throw "There is a key already: $Key. It is not replaced." }
  New-Item -ItemType Directory -Force -Path (Split-Path $Key) | Out-Null
  Write-Host 'Choose a passphrase. Without it and the key file, nobody can sign a release, you included.'
  & ssh-keygen -t ed25519 -C 'Dolisty releases' -f $Key
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path "$Key.pub")) { throw 'No key was made.' }
  Write-Host ''
  Write-Host 'The public half. Add this line to Native/packaging/release-key.pub:'
  Write-Host ''
  Write-Host (Get-Content "$Key.pub" -Raw).Trim()
  Write-Host ''
  Write-Host "Keep $Key and its passphrase to yourself: never on GitHub, in a chat or in a synced folder."
  Write-Host 'Copy the file to a USB stick as well: when it is lost, installed copies stop hearing of new versions.'
  return
}

if (-not (Test-Path $Key)) { throw "No key at $Key. Make one with -NewKey, or name it with -Key." }

$headers = @{ Accept = 'application/vnd.github+json' }
if ($Version) {
  $release = Invoke-RestMethod -Headers $headers -Uri "$Api/releases/tags/dolisty-v$($Version -replace '^(dolisty-)?v', '')"
} else {
  $all = Invoke-RestMethod -Headers $headers -Uri "$Api/releases?per_page=20"
  $release = $all | Where-Object { $_.tag_name -match '^dolisty-v\d+\.\d+\.\d+$' -and -not $_.draft -and -not $_.prerelease } |
    Sort-Object { [version]($_.tag_name -replace '^dolisty-v', '') } -Descending | Select-Object -First 1
}
if (-not $release) { throw 'No release found.' }
$tag = $release.tag_name
$v = $tag -replace '^dolisty-v', ''
if ($v -notmatch '^\d+\.\d+\.\d+$') { throw "Not a version: $tag" }
Write-Host "Dolisty $v, published $($release.published_at)"

$work = Join-Path ([IO.Path]::GetTempPath()) "dolisty-sign-$([Guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path $work | Out-Null
$keep = $false
try {
  # Every package, and the checksums the build wrote for them.
  $built = @{}
  $lines = @()
  $names = @()
  foreach ($asset in ($release.assets | Sort-Object { if ($_.name -eq 'SHA256SUMS.txt') { 0 } else { 1 } }, name)) {
    $name = $asset.name
    if ($name -eq 'SHA256SUMS.txt.sig') { Write-Host 'It was signed before; this replaces that signature.'; continue }
    if ($name -notmatch '^[A-Za-z0-9._+-]+$') { throw "Odd file name in the release: $name" }
    $file = Join-Path $work $name
    Invoke-WebRequest -UseBasicParsing -Uri $asset.browser_download_url -OutFile $file
    if ($name -eq 'SHA256SUMS.txt') {
      foreach ($l in [IO.File]::ReadAllLines($file)) {
        if ($l -match '^([0-9a-f]{64}) [ *](.+)$') { $built[$Matches[2]] = $Matches[1] }
      }
      continue
    }
    # The app only accepts a list whose files are all of this version.
    if ($name -notmatch "^(Dolisty-|dolisty_)$([regex]::Escape($v))[-_]") { throw "$name is not a package of $v. Remove it from the release first." }
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $file).Hash.ToLowerInvariant()
    if ($built.ContainsKey($name) -and $built[$name] -ne $hash) {
      throw "$name is not the file that was built: its checksum differs from SHA256SUMS.txt. Do not sign this release; find out who changed it."
    }
    $note = if ($built.ContainsKey($name)) { '' } else { '   (not in SHA256SUMS.txt yet)' }
    Write-Host "  $hash  $name$note"
    $lines += "$hash  $name"
    $names += $name
  }
  if (-not $names) { throw 'The release has no packages.' }
  foreach ($name in $built.Keys) { if ($names -notcontains $name) { throw "$name is in SHA256SUMS.txt but not in the release." } }

  $wanted = [ordered]@{ 'Windows' = '-x64\.msi$'; 'Mac' = '-macos\.dmg$'; 'AppImage' = '\.AppImage$'; '.deb' = '\.deb$'; 'Android' = '-android\.apk$'; 'iPhone' = '\.ipa$' }
  $missing = @($wanted.Keys | Where-Object { $re = $wanted[$_]; -not ($names -match $re) })
  if ($missing) {
    Write-Warning "Not in the release: $($missing -join ', '). A package added after signing needs signing again. The Mac and iPhone apps arrive last; wait until the build on GitHub is done."
  }
  if (-not $Yes) {
    Write-Host ''
    Write-Host 'Sign only a release you made yourself, just now.'
    if ((Read-Host "Sign Dolisty ${v}? (y/n)") -notmatch '^y') { Write-Host 'Nothing was signed.'; return }
  }

  # LF line ends and no byte order mark, the same on every system.
  $sums = Join-Path $work 'SHA256SUMS.txt'
  [Array]::Sort($lines, [Comparison[string]] { param($a, $b) [string]::CompareOrdinal($a.Substring(66), $b.Substring(66)) })
  [IO.File]::WriteAllText($sums, (($lines -join "`n") + "`n"), (New-Object Text.UTF8Encoding $false))
  & ssh-keygen -Y sign -f $Key -n $Namespace $sums
  $sig = "$sums.sig"
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path $sig)) { throw 'Signing failed.' }

  # Check it the way Dolisty will: against the public key in the app.
  $public = "$Key.pub"
  if ($PSScriptRoot) {
    $inApp = Join-Path (Split-Path $PSScriptRoot) (Join-Path 'Native' (Join-Path 'packaging' 'release-key.pub'))
    if (Test-Path $inApp) {
      if (Select-String -LiteralPath $inApp -Pattern '^\s*ssh-ed25519 ' -Quiet) { $public = $inApp }
      else { Write-Warning 'Native/packaging/release-key.pub has no key yet, so Dolisty does not check signatures.' }
    }
  }
  $signers = Join-Path $work 'signers'
  $allowed = @(Get-Content $public | Where-Object { $_ -match '^\s*ssh-ed25519 ' } | ForEach-Object { "dolisty $($_.Trim())" })
  [IO.File]::WriteAllText($signers, (($allowed -join "`n") + "`n"), (New-Object Text.UTF8Encoding $false))
  # Through the system's shell: PowerShell's own redirection changes bytes.
  $verify = "ssh-keygen -Y verify -f signers -I dolisty -n $Namespace -s SHA256SUMS.txt.sig < SHA256SUMS.txt"
  Push-Location $work
  try { if ($env:OS -eq 'Windows_NT') { & cmd /c $verify } else { & sh -c $verify } } finally { Pop-Location }
  if ($LASTEXITCODE -ne 0) { throw "This key is not the one in Dolisty ($public). Nothing was uploaded." }

  if ($Out) {
    New-Item -ItemType Directory -Force -Path $Out | Out-Null
    Copy-Item $sums, $sig $Out
    Write-Host "Signed. The two files are in $Out"
    return
  }
  if (Get-Command gh -ErrorAction SilentlyContinue) {
    & gh release upload $tag $sums $sig --clobber --repo $Repo
    if ($LASTEXITCODE -eq 0) { Write-Host "Dolisty $v is signed."; return }
    Write-Warning 'gh could not add the files.'
  }
  $keep = $true
  Get-ChildItem $work | Where-Object { $_.Name -notlike 'SHA256SUMS.txt*' } | Remove-Item
  $page = "https://github.com/$Repo/releases/edit/$tag"
  Write-Host "Signed. Now put the two files in $work into the release, in place of the ones there: $page"
  Start-Process $page -ErrorAction SilentlyContinue
  Start-Process $work -ErrorAction SilentlyContinue
} finally {
  if (-not $keep) { Remove-Item -Recurse -Force $work }
}
