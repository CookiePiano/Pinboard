# Release process

## Supported initial release

The maintainer uses the verified **v0.1.0-r3** distribution as the current public
release, presented as **Pinboard 0.1.0** for **Windows 11 x64** and **Linux
(Ubuntu 24.04 / 26.04 LTS x64)** under MIT. Application, installer and package
versions remain **0.1.0**. The immutable tag identifies the exact tested files and
their provenance. The unsigned 0.1.0 exception applies; later application versions
(`0.1.1` and later) still require signing.

The earlier GitHub **v0.1.0** release was removed at the maintainer's request, and
its existing Git tag and historical verification records are preserved.
**v0.1.0-r2** remains preserved as the immutable earlier Windows-only 0.1.0 public
release with its own tag, assets and verification records; the current public
download is **v0.1.0-r3**.

Local historical 0.1.1 builds were development artifacts. Do not force an existing
higher-version installation to downgrade. Preserve user data and historical
verification records.

The maintainer verifies all public files, licenses, secrets scanning and tests
before pushing release commits. Protect main with required PRs, `security-windows`,
`security-linux` and resolved conversations; disable force pushes and branch
deletion. With one maintainer, PR approvals are not mandatory, but external changes
are reviewed.
Use CODEOWNERS for visibility. Restrict version-tag creation to administrators,
and deny updates/deletion of version tags. Enable private vulnerability reporting,
Dependabot, secret scanning/push protection and immutable releases.

## Build gates

`scripts/release.ps1` requires an isolated TargetDirectory and an empty
OutputDirectory. It never overwrites existing distribution files. The default
SigningPolicy is Signed and requires an expected signer thumbprint plus valid
timestamped signatures. UnsignedInitial is an explicit exception for 0.1.0 only.

The script provisions SHA-256-pinned tools, audits dependencies, scans secrets,
runs frontend/Rust regressions, builds with locked dependencies, tests signature
validation, installers and packaged MCP, produces the portable ZIP and SPDX SBOM,
and scans the final files with updated Defender definitions without remediation.
Any failure blocks release output. Download and scanner failures are failures.
The disposable hosted Windows image disables Defender features and excludes its
drives by default. `prepare-ci-defender.ps1` restores scanning only on that hosted
runner, clears exclusions and disables automatic sample submission. Security CI
tests scanner readiness before tagging; the release scans the final payloads and
requires archive scanning and a non-excluded artifact directory. Developer PC
security settings are never changed by these scripts.
The SPDX file inventories source dependencies, including development and other-OS
lockfile entries; it is not an assertion that all entries ship in the Windows EXE.

Known maintenance notices are recorded by advisory/package/version in
scripts/audit-maintenance.json with a review deadline. No vulnerability or yanked
crate is exempt. New notices require review. Keep the GLib vendor integrity guard.

On Linux, `.github/workflows/release-linux.yml` builds on `ubuntu-24.04` with
`--remap-path-prefix` and locked dependencies, verifies that `npm run build` leaves
`THIRD-PARTY-NOTICES.txt` unchanged, runs `scripts/security-check-linux.sh`
(dependency audit, ACL/vendored-GLib checks, release `glib_variant` test, Rust
tests and Clippy), packages `Pinboard_0.1.0_amd64.deb`, validates package metadata
(`dpkg-deb -I`), dependency resolution (`apt-get -s install`), desktop entry
(`desktop-file-validate`), bundled notices, and shared-library links (`ldd`), and
emits `release-manifest-linux.json` and `SHA256SUMS-linux.txt`.

## Official publication

1. Commit the tested source and lockfiles. Wait for both `security-windows` and
   `security-linux` on that commit.
2. Create `v0.1.0-r3` at that exact `main` commit. Do not move an existing tag.
3. CookiePiano dispatches **Release Windows** (`.github/workflows/release.yml`) and
   **Release Linux** (`.github/workflows/release-linux.yml`) from `main` for
   `v0.1.0-r3`. PRs and forks cannot publish. Both workflows check the tag, `main`
   ancestry and successful `security-windows` and `security-linux` checks, and
   safely compose into the same draft release regardless of completion order.
4. The GitHub-hosted Windows job rebuilds the release and installs the exact final
   setup, including same-version reinstallation and data preservation, in a
   disposable environment; the GitHub-hosted Linux job builds and validates the
   exact `.deb` package on `ubuntu-24.04`. Attestation runs with narrowly scoped
   permissions in each workflow; publication permissions exist only in each
   workflow's final `draft` job.
5. Download all eight draft files, verify hashes, manifests
   (`release-manifest.json` and `release-manifest-linux.json`) and build
   attestations from both workflows. Run the exact downloaded Windows app with
   isolated synthetic data and a separate WebView2 profile (verify settings X
   closes, can reopen, and preserves pending edits; save errors must keep settings
   open), and verify the downloaded Linux `.deb` package in an isolated
   environment. Publish the completed draft only after all checks pass. Immutable
   releases lock assets and the tag; changes require a new release tag. Never
   silently replace a published download.
6. Download the public assets again and verify the release attestations and build
   attestations against `CookiePiano/Pinboard` and both
   `.github/workflows/release.yml` and `.github/workflows/release-linux.yml`.

The eight public assets are `Pinboard_0.1.0_x64-setup.exe`,
`Pinboard_0.1.0_windows-x64-portable.zip`, `Pinboard_0.1.0_amd64.deb`,
`release-manifest.json`, `release-manifest-linux.json`, `SHA256SUMS.txt`,
`SHA256SUMS-linux.txt` and `sbom.spdx.json`. Keep build provenance for each. Never
upload developer executables, app data, tokens, raw verification logs or signing
keys.

If a public release is suspected to be compromised, mark it unsafe in the release
notes, warn users through the official repository, investigate the originating
commit/workflow and publish a corrected version. Do not silently replace files.
Revoke affected credentials/certificates only after establishing their exposure.
