# Repository Guidelines

## Project Structure

The default app runs from the repository root. Start in `src/App.svelte` for browsing, search, and downloads. `src/main.ts` mounts the app and `src/style.css` defines the theme.

Rust commands in `src-tauri/src/main.rs` connect the UI to the filesystem and MEGA. The `src-tauri/cloud/` crate handles listings, safe paths, and file verification. See [DEVELOPMENT.md](DEVELOPMENT.md) before updating the patched MEGA client in `src-tauri/vendor/mega/`.

Keep the original WPF solution in [legacy/schema/](legacy/README.md). Preserve `schema/schema/ver.txt` for existing C# clients.

## Build and Development

Run commands from the root after installing the [Windows prerequisites](README.md#run-on-windows).

- `npm ci` installs locked frontend dependencies.
- `npm run tauri dev` starts Vite on port 1420 and launches the desktop client.
- `npm run build` checks Svelte and builds the frontend.
- `npm run tauri build -- --no-bundle` builds the Windows executable.

## Coding Style

Use two spaces for TypeScript, Svelte, and CSS. Format with Prettier and `prettier-plugin-svelte`. Use PascalCase for components and camelCase for functions. Format Rust with `cargo fmt` in each crate. Use snake_case for functions and PascalCase for types. Keep path validation and file writes in Rust.

## Testing

Run `node --test tests/queue.test.mjs` for queue logic. Run `cargo test --manifest-path src-tauri/cloud/Cargo.toml` for offline cloud tests and `cargo test --manifest-path src-tauri/Cargo.toml` for desktop tests. Add descriptive Rust tests beside the code they exercise. Run the [live MEGA test](DEVELOPMENT.md#verify-and-build) for transfer changes.

Manually verify nested navigation, search with and without results, clearing the search, changing destinations, and revealing downloaded files.

## Commits and Pull Requests

Use a short, descriptive subject such as `Fix search after folder navigation`. Describe the change, link related issues, list checks performed, and include screenshots for visible changes. Exclude generated builds and local settings.
