# macOS Integration

Peel has three macOS integration surfaces.

## App Bundle

The desktop app lives in `apps/desktop/src-tauri`. Tauri builds the macOS `.app` bundle and writes the generated `Info.plist`.

```sh
cd apps/desktop/src-tauri
cargo tauri build --bundles app
```

## Default Application

Archive file associations are declared in `apps/desktop/src-tauri/tauri.conf.json` under `bundle.fileAssociations`.

The app declares itself as a viewer for:

- `.zip`
- `.tar`
- `.tar.gz` / `.tgz` / `.gz`
- `.tar.bz2` / `.tbz2` / `.bz2`
- `.tar.xz` / `.txz` / `.xz`
- `.tar.zst` / `.tzst` / `.zst`

After `Peel.app` is installed, macOS can launch it from Finder's Open With flow. Users can make Peel the default for a type in Finder with Get Info, Open with, Change All.

When macOS opens Peel with files, Tauri delivers those file URLs through `RunEvent::Opened`; the desktop app stores them until the UI is ready and then shows them in the Opened list.

## Right-Click Actions

macOS does not let a normal app add arbitrary top-level Finder context menu items. The practical first integration is a Finder Quick Action or Service.

The repo includes `macos/quick-actions/Extract with Peel.workflow`. When installed into `~/Library/Services`, it appears from Finder's right-click Quick Actions or Services menu and invokes:

```sh
/Applications/Peel.app/Contents/MacOS/peel-desktop --service extract-to-sibling "$@"
```

For a later direct Finder extension, add a signed Finder Sync or File Provider extension target. That should be treated as a separate macOS-native slice because it brings Xcode project structure, entitlements, signing, and distribution requirements.
