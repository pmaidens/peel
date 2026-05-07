# Quick Actions

`Extract with Peel.workflow` is a Finder Quick Action for archive files.

Install it during development with:

```sh
mkdir -p ~/Library/Services
cp -R "macos/quick-actions/Extract with Peel.workflow" ~/Library/Services/
```

It expects the packaged app at `/Applications/Peel.app` and calls:

```sh
/Applications/Peel.app/Contents/MacOS/peel-desktop --service extract-to-sibling "$@"
```

That service path intentionally uses the desktop app executable, not a separate CLI install, so the right-click workflow can ship with the app distribution later.
