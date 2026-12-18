# MEGA Schematics Downloader

Browse and download laptop, GPU, and motherboard schematics and boardviews from a public MEGA collection. The default Windows app uses Tauri 2, Svelte, TypeScript, and Rust.

## Run on Windows

Install Node.js with npm, stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools with the Windows SDK, and Microsoft Edge WebView2.

From the repository root, run

```powershell
npm ci
npm run tauri dev
```

To build a standalone executable, run `npm run tauri build -- --no-bundle`. The output is `src-tauri/target/release/schematics.exe`. Check [Releases](https://github.com/just-some-tall-bloke/Mega-Schematics-Downloader/releases) for published builds.

## Find and download files

- The app loads the collection on startup. Use **Refresh** to fetch changes.
- Browse folders or search all filenames by model or board number. Clear the search to return to the current folder.
- Select **Download** on several files to queue them in order. You can continue browsing while one file downloads at a time.
- Open **Downloads** to see progress, cancel a transfer or remove a waiting file. The app retries network and integrity failures up to twice. **Retry** starts a failed or cancelled file again from the beginning. **Clear finished** removes finished rows without deleting files.
- **Change folder** remembers your selection across launches. If the saved folder is unavailable at startup, the app uses your system Downloads folder and displays a warning. Finish or cancel pending downloads before changing folders or refreshing.
- **Show** reveals a local file with the expected name and size. Downloads preserve the collection's folder structure and never overwrite existing files.

The queue lasts for the current session. Finish or cancel downloads before closing the app.

Use **Submit files** to open the MEGA upload page. [Report a misplaced file to the original collection maintainer](https://github.com/KiKiHUN1/Mega-Schematics-Downloader/issues/new/choose) with the relevant folder path.

## Development

See the [development guide](DEVELOPMENT.md) for builds, tests, and MEGA compatibility details, and [repository guidelines](AGENTS.md) for contribution conventions.

The [original C# and WPF application](legacy/README.md) remains available for reference.
