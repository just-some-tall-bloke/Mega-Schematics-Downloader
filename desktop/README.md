# Schematics desktop

The Tauri 2 rewrite lives here. The original Windows application remains in `../schema/`.

## Run on Windows

Install Node.js with npm, stable Rust (MSVC), Visual Studio C++ Build Tools with the Windows SDK, and WebView2. From this directory run

```powershell
npm ci
npm run tauri dev
```

The app loads the public MEGA collection at startup. Search matches filenames throughout the collection. Clear the query to return to the current folder. Downloads preserve the shared folder tree under your Downloads directory. **Change folder** selects another base for this session. **Show** reveals a local file with the expected name and size.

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
