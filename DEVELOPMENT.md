# Desktop development

Run all commands from the repository root. See the [legacy guide](legacy/README.md) for the original WPF solution.

## Run on Windows

Install the [Windows prerequisites](README.md#run-on-windows), then run

```powershell
npm ci
npm run tauri dev
```

Tauri starts Vite on port 1420. Avoid starting a second Vite server. If `beforeDevCommand` exits, check the first error above that message. Run `npm run dev` to isolate frontend startup, then stop it before restarting Tauri.

## Verify and build

```powershell
npm run build
node --test tests/queue.test.mjs
cargo test --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/cloud/Cargo.toml
cargo test --manifest-path src-tauri/cloud/Cargo.toml -- --ignored --nocapture
npm run tauri build -- --no-bundle
```

Use Node.js 24 or newer for the queue tests. The desktop Rust test checks folder preference storage and fallback. The ignored cloud test contacts MEGA, cancels a 1–2 MB PDF after the first chunk, checks cleanup, then downloads it again and verifies overwrite protection. The last command builds `src-tauri/target/release/schematics.exe`.

For a manual check, choose a destination and restart to verify the folder persists. Queue several files, cancel one active and one waiting download, then retry both. Verify that Show reveals the completed files and Clear finished leaves them on disk.

`src/queue.ts` schedules transfers and handles retries. Each attempt uses a unique request ID and a Tauri channel for byte counts. Rust stores the chosen path in `download-folder.txt` under the app configuration directory.

## MEGA compatibility

`src-tauri/cloud/` owns listing and download logic. `src-tauri/vendor/mega/` contains the source and licenses from mega 0.8.0. In public folder listings the patched client selects the key matching the root handle, since some entries list other owners first. Invalid attribute headers return an error. Run the live test before replacing this copy with upstream.

Transfers run one at a time. The app checks MEGA's file MAC and size before publishing a temporary file. The Releases link provides manual update checks.
