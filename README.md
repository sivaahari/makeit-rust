# rust-convert

Native Windows utilities rewritten in Rust for speed, low memory footprint, and zero bloat.

## Apps

### 1. fastNotepad (`notepad/`)
A minimalistic, blazing-fast native Windows text editor built in Rust with `eframe`/`egui`—designed for both everyday note-taking and developer workflows.

**Key Features:**
- **Minimalistic UI:** Unified header bar with compact `☰` menu, pill tabs, quick theme/Zen toggles, subtle empty-state watermark, and warm slate dark / soft paper light themes
- **Command Palette (`Ctrl+Shift+P` / `F1`):** Instant keyboard-driven access to every editor command
- **Zen Mode (`F11`):** Distraction-free writing by hiding header and status bars
- **Hot Exit & Session Restore:** Unsaved scratchpads and open tabs are automatically preserved across restarts
- **Syntax Highlighting:** Lightweight built-in highlighting for Rust, Python, JS/TS, JSON, TOML, Markdown, HTML/XML, C/C++/Go, SQL, and Shell
- **Regex Find & Replace (`Ctrl+F` / `Ctrl+H`):** Inline match highlighting, case-sensitive (`Aa`), whole-word (`W`), and regular expression (`.*`) modes
- **Developer & Notepad Ergonomics:** Duplicate line (`Ctrl+D`), delete line (`Ctrl+Shift+K`), move line up/down (`Alt+Up`/`Alt+Down`), insert timestamp (`F5`), trim trailing whitespace, sort lines, case transforms, auto-save, line numbers, word wrap (`Alt+Z`), encoding (`UTF-8`, `UTF-8 BOM`, `UTF-16 LE/BE`), `CRLF`/`LF` toggle, and zoom

**Build & Run:**
```powershell
cargo build --release -p fast-notepad
.\target\release\fastNotepad.exe
```
