#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

for tool in node npm cargo cargo-audit pkg-config; do
  command -v "$tool" >/dev/null || { echo "Missing tool: $tool" >&2; exit 1; }
done
pkg-config --exists gtk+-3.0 webkit2gtk-4.1 ayatana-appindicator3-0.1 dbus-1 openssl

npm audit --audit-level=low
audit_json=$(cargo audit --file src-tauri/Cargo.lock --deny yanked --json)
node -e '
  const fs = require("node:fs");
  const audit = JSON.parse(fs.readFileSync(0, "utf8"));
  const maintenance = JSON.parse(fs.readFileSync("scripts/audit-maintenance.json", "utf8"));
  if (Date.now() > Date.parse(`${maintenance.reviewAgainBy}T23:59:59Z`)) {
    throw new Error("Dependency maintenance review has expired");
  }
  let count = 0;
  for (const [category, warnings] of Object.entries(audit.warnings ?? {})) {
    for (const warning of warnings) {
      const id = `${warning.advisory.id}:${warning.package.name}@${warning.package.version}`;
      if (category !== "unmaintained" || !maintenance.accepted.includes(id)) {
        throw new Error(`Unreviewed dependency warning (${category}): ${id}`);
      }
      count++;
    }
  }
  console.log(`Cargo audit: no vulnerabilities/yanked crates; ${count} reviewed maintenance warnings.`);
' <<< "$audit_json"

node scripts/test-security.mjs
node scripts/test-release-manifest.mjs
npm run check
for test in test-links.mjs test-formatting.mjs test-calendar-dates.mjs test-i18n.mjs test-save-queue.mjs test-shortcut-capture.mjs test-window-drag.mjs test-linux-typescript.mjs; do
  node "scripts/$test"
done
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --locked --no-deps -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --test glib_variant
echo "Linux security checks passed."
