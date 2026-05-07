# Peel

Peel is a Rust archive extractor with a macOS desktop app, CLI, file associations, and Finder Quick Action integration.

The repo is organized as a workspace:

- `crates/peel-core`: archive detection and extraction
- `crates/peel-cli`: terminal interface
- `apps/desktop/src-tauri`: Tauri desktop app
- `macos/quick-actions`: Finder Quick Action templates

The first supported formats are the common pure archive and tar-compressed formats:

- `.zip`
- `.tar`
- `.tar.gz` / `.tgz`
- `.tar.bz2` / `.tbz2`
- `.tar.xz` / `.txz`
- `.tar.zst` / `.tzst`

## Usage

CLI:

```sh
cargo run -p peel-cli -- extract archive.zip --output ./out
cargo run -p peel-cli -- detect archive.tar.gz
cargo run -p peel-cli -- formats
```

Desktop app:

```sh
cd apps/desktop/src-tauri
cargo tauri dev
```

macOS app bundle:

```sh
cd apps/desktop/src-tauri
cargo tauri build --bundles app
```

## Development

Peel targets Rust 1.88 or newer.

```sh
cargo fmt --all
cargo test -p peel-core -p peel-cli
cargo clippy -p peel-core -p peel-cli --all-targets --all-features -- -D warnings
cargo check -p peel-desktop
```

See `docs/macos-integration.md` for default-app and right-click behavior.

## Roadmap

- Add archive listing without extraction.
- Add overwrite and conflict policies.
- Add progress reporting for large archives.
- Add native file/folder pickers to the desktop app.
- Package the Finder Quick Action in the app installer.
- Evaluate 7z and rar support separately, including licensing and native dependency tradeoffs.

## License

TBD. Pick this before publishing the repository publicly.
