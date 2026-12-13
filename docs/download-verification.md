# Verify an official download

Use only the release page under https://github.com/CookiePiano/Pinboard/releases .
MIT permits forks and modified redistributions; those are not official builds.

## Windows 11 x64

Download `Pinboard_0.1.0_x64-setup.exe` or `Pinboard_0.1.0_windows-x64-portable.zip`
together with `SHA256SUMS.txt` and `release-manifest.json`. Compare its SHA-256
against the entry in `SHA256SUMS.txt` before running it. A checksum obtained from
an untrusted mirror is insufficient.

With the official GitHub CLI installed, check both the published release and
the build provenance. Replace the filename with the actual downloaded asset:

```powershell
gh release verify-asset v0.1.0-r3 .\Pinboard_0.1.0_x64-setup.exe --repo CookiePiano/Pinboard
gh attestation verify .\Pinboard_0.1.0_x64-setup.exe --repo CookiePiano/Pinboard --signer-workflow CookiePiano/Pinboard/.github/workflows/release.yml
Get-FileHash .\Pinboard_0.1.0_x64-setup.exe -Algorithm SHA256
```

`release-manifest.json` must identify the `v0.1.0-r3` tag and its exact source
commit. Check the workflow run linked by that manifest and the successful
security/build jobs. For a full local receipt check, download all five Windows
assets (`Pinboard_0.1.0_x64-setup.exe`, `Pinboard_0.1.0_windows-x64-portable.zip`,
`release-manifest.json`, `SHA256SUMS.txt`, and `sbom.spdx.json`), extract the
portable ZIP into that same directory, and run
`node scripts/release-manifest.mjs verify <directory>` from the matching source
checkout. Add `--source` to compare the source inputs too.

## Linux (Ubuntu 24.04 / 26.04 LTS x64)

Download `Pinboard_0.1.0_amd64.deb` together with `SHA256SUMS-linux.txt` and
`release-manifest-linux.json`. Verify checksums, the published release asset, and
GitHub build provenance before installing:

```bash
sha256sum -c SHA256SUMS-linux.txt
gh release verify-asset v0.1.0-r3 ./Pinboard_0.1.0_amd64.deb --repo CookiePiano/Pinboard
gh attestation verify ./Pinboard_0.1.0_amd64.deb --repo CookiePiano/Pinboard --signer-workflow CookiePiano/Pinboard/.github/workflows/release-linux.yml
```

`release-manifest-linux.json` must identify the `v0.1.0-r3` tag, the exact same
source commit as `release-manifest.json`, and the `Release Linux` workflow run.
For a local receipt check with `scripts/release-manifest.mjs`, copy
`release-manifest-linux.json` to `release-manifest.json` in a temporary directory
alongside `Pinboard_0.1.0_amd64.deb`, then run
`node scripts/release-manifest.mjs verify <directory>` (add `--source` from the
matching source checkout).

## Signing status and failures

The 0.1.0 Windows application and installer are not Authenticode-signed, and the
Linux `.deb` package is not GPG-signed. Windows may warn about an unknown
publisher. Do not turn off antivirus, SmartScreen or reputation protection. A
future signed version (`0.1.1` or later) will document the approved signer
separately. Neither a signature nor an antivirus scan guarantees that software is
harmless.

If verification fails, do not execute the file. Use the repository's private
vulnerability reporting channel to share the version, filename and observed
verification failure without exposing private notes or credentials.
