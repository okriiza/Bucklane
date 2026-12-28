# Releasing Bucklane

Installers are built by GitHub Actions (`.github/workflows/release.yml`) and attached to a **draft** GitHub release. Nothing is published until you publish the draft.

## 0. Check ignored advisories

`src-tauri/.cargo/audit.toml` lists advisories that CI's `cargo audit` ignores because no fix can be taken yet. Before each release, check whether one can be taken now and, if so, upgrade and remove the entry:

- **RUSTSEC-2026-0724** (`zbus` < 6.9.0, Linux only): needs `tauri-plugin-opener` and `keyring` releases that use `zbus` 6; `tauri-plugin-opener` 2.7.3 and `keyring` 4.2 require 5. Update both in `src-tauri`, then check that `cargo tree -i zbus --target all` shows 6.9 or later.

## 1. Bump the version

The version must match in three files:

- `package.json` → `"version"`
- `src-tauri/Cargo.toml` → `version`
- `src-tauri/tauri.conf.json` → `"version"` (this one names the installers)

In `CHANGELOG.md`, rename **Unreleased** to the new version and date (`## 0.9.0 — 2026-11-02`). Commit the change on `main`.

That entry is what users see: the app bundles `CHANGELOG.md` and shows the new version's entry in **What's new** after updating, and the updater manifest carries the same entry so **About → Updates** can show it before installing. Write it for users, with `### Added` / `### Changed` / `### Fixed` / `### Security` headings and one bullet per change.

## 2. Tag and push

```bash
git tag v0.1.0
git push origin v0.1.0
```

The tag must start with `v`. Pushing it starts the **Release** workflow, which builds in parallel:

| Runner | Output |
| --- | --- |
| macOS (Apple Silicon) | `Bucklane_<version>_aarch64.dmg`, `.app.tar.gz` |
| macOS (Intel) | `Bucklane_<version>_x64.dmg`, `.app.tar.gz` |
| Windows x64 | `Bucklane_<version>_x64-setup.exe` (NSIS), `Bucklane_<version>_x64_en-US.msi` |
| Linux x64 | `.AppImage`, `.deb`, `.rpm` |

A run takes roughly 15–25 minutes. It has three stages:

1. **Create draft release** creates one draft for the tag, or reuses this tag's existing draft.
2. **Build** (four jobs in parallel) uploads each platform's installers and `.sig` files into that draft by its ID. A build never creates its own release, so parallel builds cannot produce duplicate drafts.
3. **Updater manifest** runs once, after every build has finished. It writes `latest.json` from the uploaded packages and signatures with `scripts/updater-manifest.py`, and fails if any platform is missing. Its `notes` are the version's `CHANGELOG.md` entry (from the tagged commit), or a link to the release if there is none.

You can also start it manually from the Actions tab (**Release → Run workflow**) for an existing tag.

## 3. Publish

1. Open **Releases** on GitHub and find the draft named `Bucklane v<version>`.
2. Check that every platform's files are attached, including `latest.json` and the `.sig` files, and edit the notes if needed.
3. Click **Publish release**. The files are now downloadable by anyone who can see the repository.

Publishing also releases the update: installed copies of Bucklane read `releases/latest/download/latest.json`, so they see the new version on their next check. A draft is invisible to the updater.

## In-app updates

Bucklane updates itself with the Tauri updater (v0.4.0 and later; older versions must be updated by hand once). Every update package is signed, and the app refuses packages that do not match the public key in `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`).

The release workflow signs with two repository secrets:

| Secret | Value |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | Contents of the private key file (e.g. `~/.tauri/bucklane.key`) |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | The key's password |

The build fails without them, because `bundle.createUpdaterArtifacts` is on.

**Keep a backup of the private key and its password.** If the key is lost, existing installs can no longer verify updates and every user has to reinstall manually with a new key. To rotate keys, generate a new pair with `pnpm tauri signer generate -w ~/.tauri/bucklane.key`, update the secrets and the public key, and ship one release signed with the old key that carries the new public key.

If a build fails because of a flaky runner, re-run the failed jobs: the draft is reused and `latest.json` is rebuilt. If the code needs a fix, fix it, delete the draft release and the tag (`git push --delete origin v0.1.0` and `git tag -d v0.1.0`), and tag again.

## Code signing (not configured yet)

Builds are currently unsigned, so users see a warning on first launch (the release notes explain how to proceed).

- **macOS** signing and notarization need an Apple Developer account. Add the certificate and credentials as repository secrets (`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`) and pass them to `tauri-action` as environment variables.
- **Windows** signing needs a code-signing certificate configured under `bundle.windows` in `tauri.conf.json`.

See the Tauri distribution guides for details.
