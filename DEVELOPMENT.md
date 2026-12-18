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
cargo test --manifest-path src-tauri/cloud/Cargo.toml
cargo test --manifest-path src-tauri/cloud/Cargo.toml -- --ignored --nocapture
npm run tauri build -- --no-bundle
```

The ignored test contacts MEGA, downloads a 1–2 MB PDF into a temporary directory, and checks saved-file detection and overwrite protection. The last command builds `src-tauri/target/release/schematics.exe`. No installer or signing credentials are required.

For a manual check, navigate two levels deep, search for a board number, clear the query, and use Back. Download a file, reveal it, then change destinations and check that the download status updates.

## MEGA compatibility

`src-tauri/cloud/` owns listing and download logic. `src-tauri/vendor/mega/` contains the source and licenses from mega 0.8.0. In public folder listings the patched client selects the key matching the root handle, since some entries list other owners first. Invalid attribute headers return an error. Run the live test before replacing this copy with upstream.

Transfers run one at a time. The app checks MEGA's file MAC and size before publishing a temporary file. The Releases link provides manual update checks.
