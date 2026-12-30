# Releasing Dolisty

A release comes from merging a `develop` → `master` pull request; GitHub
Actions builds and publishes it (`.github/workflows/builds.yml`). Before that,
give it a version of its own: `Scripts/version.sh bump` on `develop`.

What is left to do by hand is signing it.

## Signing a release

Every release has `SHA256SUMS.txt`, the checksum of each package. That alone
proves little: whoever took over the GitHub account could change it together
with the packages. So the list is signed with a key GitHub never sees, and
Dolisty tells people about a new version only when that signature is right.

### Once: make the key

On your own computer, in the repository's folder (Windows PowerShell, or
`pwsh` elsewhere):

```
Scripts\sign_release.ps1 -NewKey
```

If Windows says that running scripts is disabled, use
`powershell -ExecutionPolicy Bypass -File Scripts\sign_release.ps1 -NewKey`.

1. Choose a passphrase. The key is saved in `.dolisty\release-key` in your
   user folder.
2. Add the line it prints to `Native/packaging/release-key.pub`, on `develop`.
   This half is public.
3. Copy `release-key` (the file without `.pub`) to a USB stick, and keep the
   passphrase in your password manager.

The key and its passphrase never go to GitHub (not as a secret either), into a
chat or into a synced folder.

**From the first version with a key in it, releases have to be signed.** Those
installed copies do not mention a version without a good signature.

### Each time

When every job of the release has finished, the Mac and iPhone apps included:

```
Scripts\sign_release.ps1
```

It downloads the packages of the newest release, compares them with the
checksums from the build, shows them, asks, signs the list and puts
`SHA256SUMS.txt` and `SHA256SUMS.txt.sig` into the release. Without the `gh`
command it opens the release in the browser for you to add the two files. If it
says that a package is not the one that was built, do not sign: find out why.

A package added or replaced afterwards needs the release signed again.

Signing says "this is what I released". It cannot tell whether someone changed
the code or the build before that, so sign only a release you started yourself,
soon after it was built.

### A new key

`release-key.pub` may hold several keys. To change the key, release a version
that has the old and the new one, signed with the old one. Later versions can
be signed with the new key and leave the old one out. If the key is lost or
stolen, installed copies cannot be told by themselves: publish a version with
another key and announce it on the website.

## Checking a download

The checksum of a file, to compare with its line in `SHA256SUMS.txt`:

```
sha256sum Dolisty-*                                   Linux
shasum -a 256 Dolisty-*                               Mac
Get-FileHash .\Dolisty-0.9.2-x64.msi                  Windows PowerShell
```

And the signature of that list, for a release that has `SHA256SUMS.txt.sig`,
with the key from `Native/packaging/release-key.pub`:

```
echo "dolisty ssh-ed25519 AAAA..." > signers
ssh-keygen -Y verify -f signers -I dolisty -n dolisty-release -s SHA256SUMS.txt.sig < SHA256SUMS.txt
```

## winget

`packaging/winget/` holds the texts of the winget package `iairu.Dolisty`.
After a release, `.github/workflows/winget.yml` fills in the version and
checksums and opens a pull request at
[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs). It does
nothing until you switch it on:

1. Make a [classic GitHub token](https://github.com/settings/tokens/new) with
   only the scope `public_repo` (fine-grained tokens do not work for this).
2. Add it to the repository as the secret `WINGET_TOKEN` (Settings → Secrets
   and variables → Actions).

The pull requests come from the account the token belongs to. Microsoft reviews
the first one by hand and may ask you to accept its contributor agreement
there. To submit a release that is already out, start the workflow by hand with
its tag.

## Signing the Windows installer

Windows SmartScreen warns about programs without a code signing certificate.
[SignPath Foundation](https://signpath.org) signs open source projects for free.
The build is prepared for it and goes on unsigned until this is done:

1. Read their [terms](https://signpath.org/terms) and apply. They ask, among
   other things, for two-factor sign-in on GitHub and for a "Code signing
   policy" on the website and the release page, naming who approves releases.
2. At SignPath, make the project `dolisty` with the signing policy
   `release-signing`, and paste `packaging/windows/signpath.xml` as its artifact
   configuration. Try it on an installer there first: it has not been tried
   against SignPath yet.
3. In the repository, add the secret `SIGNPATH_API_TOKEN` and the variable
   `SIGNPATH_ORGANIZATION_ID`.
4. In `.github/workflows/dolisty.yml`, name the SignPath action by its commit
   instead of `v3`, like the other actions there.

From then on a release waits up to an hour for you to approve the request at
SignPath. Without an approval its installer is published unsigned.
