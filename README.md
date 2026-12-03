<div align="center">
  <img src="assets/images/icon.png" alt="Icon" width="96">
  <h1 align="center">MSTSC+</h1>
  <p><strong>A recreation of the Windows remote Desktop Connection client (mstsc) in Rust, with some quality-of-life additions, while maintaining the original app's simplicity.</strong></p>
</div>

---

<p align="center">
  <img src="assets/images/home.png" alt="Screenshot1">
</p>

<p align="center">
  <img src="assets/images/options.png" alt="Screenshot2">
</p>

## Features

- Pixel-accurate recreation of the mstsc dialog - collapsed home page and the full options view.
- Saved connections, stored locally in a SQLite database (`%LOCALAPPDATA%\mstsc+\connections.db`).
- Store several user names per connection.
- Drag & drop `.rdp` files onto the connections table to import them.
- Supports opening .rdp files.
- Live **Online / Offline** status per connection.
- Search the saved connections by name or address.

## Build

Requires Rust (stable, `x86_64-pc-windows-gnu`) and MinGW `windres` on `PATH`.

```powershell
.\build.ps1
.\target\release\mstsc+.exe
```

`cargo build --release` alone produces `mstsc-plus.exe`; `build.ps1` copies it to `mstsc+.exe` (crate names cannot contain a `+`). The icon, banner, toggle patches, page icons and manifest are compiled into the executable as resources (`app.rc` via `build.rs`), so the app ships as a single file and unpacks them to `%LOCALAPPDATA%\mstsc+\assets` on first run.

## Notes
- The artwork in `assets/` was extracted from a Windows installation and remains Microsoft's property. This is a personal front-end, not affiliated with Microsoft.
