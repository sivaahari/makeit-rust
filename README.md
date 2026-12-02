# rust-convert

Native Windows utilities rewritten in Rust for speed, low memory footprint, and zero bloat.

## Apps

### 1. fastNotepad (`notepad/`)
A minimalistic, blazing-fast native Windows text editor built in Rust with `eframe`/`egui`.

```powershell
cargo build --release -p fast-notepad
.\target\release\fastNotepad.exe
```

### 2. fastSearch (`search/`)
A hacker-style, instant Windows Search & Launcher with `Alt+Space` global hotkey, parallel app/file indexing, fuzzy matching, live file inspector, inline hex/bin/dec calculator, and PowerShell command runner.

**Shortcuts & Modes:**
- `Alt + Space` — Toggle `fastSearch` from anywhere
- `= <expr>` or math expression (e.g. `2^16 + 0xff`) — Live calculator with DEC / HEX / BIN output (`Enter` copies result)
- `> <command>` — Run PowerShell command directly
- `g <query>` / `gh <query>` — Quick Google / GitHub search
- `Enter` — Launch app / open file / run action
- `Ctrl + Enter` — Reveal file in Windows Explorer
- `Ctrl + C` — Copy path to clipboard
- `Esc` — Clear query or hide window

```powershell
cargo build --release -p fast-search
.\target\release\fastSearch.exe
```
