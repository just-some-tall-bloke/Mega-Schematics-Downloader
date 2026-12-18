# MEGA Schematics Downloader

Browse and download laptop, GPU, and motherboard schematics and boardviews from a public MEGA collection. The default Windows app uses Tauri 2, Svelte, TypeScript, and Rust.

## Run on Windows

Install Node.js with npm, stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools with the Windows SDK, and Microsoft Edge WebView2.

From the repository root, run

```powershell
npm ci
npm run tauri dev
```

To build a standalone executable, run `npm run tauri build -- --no-bundle`. The output is `src-tauri/target/release/schematics.exe`. Check [Releases](https://github.com/KiKiHUN1/Mega-Schematics-Downloader/releases) for published builds.

## Find and download files

- The app loads the collection on startup. Use **Refresh** to fetch changes.
- Browse folders or search all filenames by model or board number. Clear the search to return to the current folder.
- **Download** saves a file under your Downloads directory and preserves the collection's folder structure. **Change folder** selects another destination for this session.
- **Show** reveals a local file with the expected name and size. Downloads run one at a time and never overwrite existing files.

Use **Submit files** to open the MEGA upload page. [Report a bug or misplaced file](https://github.com/KiKiHUN1/Mega-Schematics-Downloader/issues/new/choose) with the relevant folder path.

## Development

See the [development guide](DEVELOPMENT.md) for builds, tests, and MEGA compatibility details, and [repository guidelines](AGENTS.md) for contribution conventions.

The [original C# and WPF application](legacy/README.md) remains available for reference.
