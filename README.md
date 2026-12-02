# rust-convert

Native Windows utilities rewritten in Rust for speed, low memory footprint, and zero bloat.

## Apps

### 1. Rust Notepad (`notepad/`)
A fast, multi-tab Windows Notepad replacement built with `eframe`/`egui`.

**Features:**
- Multi-tab editing (`Ctrl+N`/`Ctrl+T`, `Ctrl+W`, `Ctrl+Tab`) with unsaved-changes guard
- Native Windows file dialogs (`Ctrl+O`, `Ctrl+S`, `Ctrl+Shift+S`), drag-and-drop, and CLI file arguments
- Encoding detection & conversion (`UTF-8`, `UTF-8 BOM`, `UTF-16 LE`, `UTF-16 BE`) and line ending toggle (`CRLF` / `LF`)
- Find & Replace (`Ctrl+F`, `Ctrl+H`, `F3`/`Shift+F3`, case-sensitive toggle, Replace All)
- Go to Line (`Ctrl+G`), Line Numbers, Word Wrap (`Alt+Z`), Zoom (`Ctrl++`/`Ctrl+-`/`Ctrl+0`/`Ctrl+Scroll`)
- Dark/Light mode and recent files persisted to `%APPDATA%\sivaahari\rust-notepad\config\config.json`

**Build & Run:**
```powershell
cargo build --release -p rust-notepad
.\target\release\rust-notepad.exe
```
