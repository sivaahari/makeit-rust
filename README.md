# rust-convert

Native Windows utilities rewritten in Rust for speed, low memory footprint, and zero bloat.

## Apps

### 1. fastNotepad (`notepad/`)
Minimalistic, dark-mode native Windows text editor built in Rust with `eframe`/`egui`.

### 2. fastSearch (`search/`)
Instant Windows Search & Launcher with `Ctrl+Space` / ``Alt+` `` / `Ctrl+Alt+Space` global hotkeys, parallel app/file indexing, fuzzy matching, live file preview, inline DEC/HEX/BIN calculator (`=`), and PowerShell runner (`>`).

### 3. fastImage (`image/`)
Minimal, fast native Windows image viewer with smooth pan/zoom, folder navigation (`Left`/`Right`), rotate (`R`), flip (`H`/`V`), format-converting Save As, clipboard copy (`Ctrl+C`), info overlay (`I`), and fullscreen (`F11`).

## Build
```powershell
cargo build --release --workspace
```
