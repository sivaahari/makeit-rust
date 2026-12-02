<div align="center">

<h1>makeit-rust</h1>

<p>
  <strong>Windows default apps, rebuilt in Rust because life is too short to wait for WinUI to cold-start.</strong>
</p>

<p>
  <a href="#the-apps">The Apps</a> ·
  <a href="#why-this-exists">Why This Exists</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#make-them-your-defaults">Set as Defaults</a>
</p>

<br/>

<img src="assets/demos/hero.gif" alt="makeit-rust showcase" width="820"/>

</div>

---

## Why This Exists

Windows 11 Notepad shouldn't feel heavy. Windows Search shouldn't stall for a second and then hand you Bing results when you just wanted a file on your own SSD. Windows Photos shouldn't take two seconds to render a 400 KB screenshot.

This repo is an ongoing experiment in replacing the everyday Windows utilities you open fifty times a day with single-binary, GPU-rendered Rust apps. No Electron. No WebView2. No telemetry. Just native code that opens before your finger leaves the key.

| Stock Windows App | Replacement | What Changes |
| :--- | :--- | :--- |
| **Notepad** | **fastNotepad** | Dark-only, tabs, hot-exit session restore, regex find/replace, syntax highlighting, command palette |
| **Windows Search** | **fastSearch** | Local fuzzy search, zero Bing, inline DEC/HEX/BIN calculator, PowerShell runner, live file preview |
| **Windows Photos** | **fastImage** | Instant cold start, smooth pan/zoom, folder cycling, lossless rotate/flip, format-converting save |
| **Edge / Chrome** | **fastBrowse** | 3.1 MB minimal shell, tabs, omnibar, bookmarks, built-in tracker shield, zero background bloat |

---

## The Apps

<table>
  <tr>
    <td width="92" align="center">
      <img src="assets/icons/fastNotepad.svg" width="64" alt="fastNotepad"/>
    </td>
    <td>
      <h3>fastNotepad</h3>
      <p>
        A quiet, dark-only text editor built for both quick scratchpads and real code. Opens blank and ready to type, remembers your unsaved tabs across restarts, and keeps power-user tools tucked inside a fuzzy command palette instead of crowding the screen.
      </p>
      <details>
        <summary><strong>Shortcuts &amp; features</strong></summary>
        <br/>
        <ul>
          <li><code>Ctrl+Shift+P</code> or <code>F1</code> — Command Palette</li>
          <li><code>Ctrl+F</code> / <code>Ctrl+H</code> — Find &amp; Replace with regex (<code>.*</code>), whole-word (<code>W</code>), case (<code>Aa</code>), and inline match highlights</li>
          <li><code>F11</code> — Zen Mode (hides everything except the text)</li>
          <li><code>Ctrl+D</code> / <code>Ctrl+Shift+K</code> / <code>Alt+Up</code> / <code>Alt+Down</code> — Duplicate, delete, and move lines</li>
          <li><code>F5</code> — Insert timestamp; also includes trim whitespace, sort lines, and case transforms</li>
          <li>Auto-detects and round-trips <code>UTF-8</code>, <code>UTF-8 BOM</code>, <code>UTF-16 LE/BE</code>, and <code>CRLF</code>/<code>LF</code></li>
          <li>Built-in lightweight syntax highlighting for Rust, Python, JS/TS, JSON, TOML, Markdown, HTML/XML, C/C++/Go, SQL, and Shell</li>
        </ul>
      </details>
    </td>
  </tr>
  <tr>
    <td width="92" align="center">
      <img src="assets/icons/fastSearch.svg" width="64" alt="fastSearch"/>
    </td>
    <td>
      <h3>fastSearch</h3>
      <p>
        An obsidian-and-cyan launcher pinned cleanly to the top-left corner. Indexes Start Menu apps and user directories in the background so the UI is responsive the millisecond it appears.
      </p>
      <details>
        <summary><strong>Wake keys, modes &amp; live demo</strong></summary>
        <br/>
        <img src="assets/demos/fastsearch-demo.gif" alt="fastSearch live demo" width="700"/>
        <br/><br/>
        <ul>
          <li><code>Ctrl+Space</code>, <code>Alt+`</code>, or <code>Ctrl+Alt+Space</code> — Toggle launcher from anywhere</li>
          <li><code>= &lt;expr&gt;</code> or any math expression (e.g. <code>2^16 + 0xff</code>) — Inline calculator with DEC / HEX / BIN readout (<code>Enter</code> copies)</li>
          <li><code>&gt; &lt;cmd&gt;</code> — Run a PowerShell command directly</li>
          <li><code>g &lt;query&gt;</code> / <code>gh &lt;query&gt;</code> — Jump straight to Google or GitHub search</li>
          <li><code>Enter</code> Open · <code>Ctrl+Enter</code> Reveal in Explorer · <code>Ctrl+C</code> Copy path · <code>Esc</code> Clear or hide</li>
        </ul>
      </details>
    </td>
  </tr>
  <tr>
    <td width="92" align="center">
      <img src="assets/icons/fastImage.svg" width="64" alt="fastImage"/>
    </td>
    <td>
      <h3>fastImage</h3>
      <p>
        An image viewer that gets out of the way. Open a photo, scroll to zoom, drag to pan, tap Left/Right to flip through the folder. Need to rotate, flip, copy to clipboard, or convert a PNG to WebP? Two keystrokes.
      </p>
      <details>
        <summary><strong>Shortcuts &amp; supported formats</strong></summary>
        <br/>
        <ul>
          <li><strong>Formats:</strong> PNG, JPEG, WebP, GIF, BMP, ICO, TIFF, TGA, QOI, PNM</li>
          <li><code>Left</code> / <code>Right</code> or <code>A</code> / <code>D</code> — Cycle images in the current folder</li>
          <li><code>Scroll</code> / <code>Drag</code> / <code>Double-click</code> — Zoom, pan, and toggle Fit vs 100% (<code>0</code> / <code>1</code>)</li>
          <li><code>R</code> / <code>Shift+R</code> — Rotate 90 degrees · <code>H</code> / <code>V</code> — Flip horizontal/vertical</li>
          <li><code>Ctrl+S</code> / <code>Ctrl+Shift+S</code> — Save or export to another format</li>
          <li><code>Ctrl+C</code> — Copy image to clipboard · <code>I</code> — File info overlay · <code>F11</code> — Fullscreen</li>
        </ul>
      </details>
    </td>
  </tr>
  <tr>
    <td width="92" align="center">
      <img src="assets/icons/fastBrowse.svg" width="64" alt="fastBrowse"/>
    </td>
    <td>
      <h3>fastBrowse</h3>
      <p>
        A 3.1 MB minimal browser shell built on Rust + Windows WebView2. No sidebar clutter, no shopping prompts, no background updaters—just tabs, an omnibar, bookmarks, and a built-in tracker shield.
      </p>
      <details>
        <summary><strong>Shortcuts &amp; features</strong></summary>
        <br/>
        <ul>
          <li><code>Ctrl+T</code> / <code>Ctrl+W</code> / <code>Ctrl+Tab</code> — New tab, close tab, cycle tabs</li>
          <li><code>Ctrl+L</code> — Focus omnibar (auto-detects URLs vs DuckDuckGo search)</li>
          <li><code>Ctrl+R</code> / <code>F5</code> · <code>Alt+Left</code> / <code>Alt+Right</code> — Reload, back, forward</li>
          <li><code>F11</code> — Borderless fullscreen</li>
          <li><strong>Tracker Shield (<code>S</code>):</strong> Blocks common ad and analytics domains at navigation</li>
          <li><strong>Bookmarks:</strong> One-click star toggle persisted locally</li>
        </ul>
      </details>
    </td>
  </tr>
</table>

---

## Quick Start

Requires the Rust toolchain (`cargo`) on Windows.

```powershell
git clone https://github.com/sivaahari/makeit-rust.git
cd makeit-rust
cargo test --workspace
cargo build --release --workspace
```

Your binaries will be waiting in `target\release\`:
* `fastNotepad.exe`
* `fastSearch.exe`
* `fastImage.exe`
* `fastBrowse.exe`

---

## Make Them Your Defaults

<details>
<summary><strong>Install to LocalAppData, add to PATH, register file associations, and auto-start fastSearch</strong></summary>

```powershell
$installDir = "$env:LOCALAPPDATA\Programs\makeit-rust"
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Copy-Item ".\target\release\fastNotepad.exe" "$installDir\fastNotepad.exe" -Force
Copy-Item ".\target\release\fastSearch.exe"  "$installDir\fastSearch.exe"  -Force
Copy-Item ".\target\release\fastImage.exe"   "$installDir\fastImage.exe"   -Force

# Add to User PATH
$oldPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($oldPath -notlike "*$installDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$oldPath;$installDir", "User")
}

# Auto-start fastSearch on Windows login
$wsh = New-Object -ComObject WScript.Shell
$lnk = $wsh.CreateShortcut("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Startup\fastSearch.lnk")
$lnk.TargetPath = "$installDir\fastSearch.exe"
$lnk.WorkingDirectory = $installDir
$lnk.Save()
```

You can also right-click any `.txt`, `.md`, `.png`, or `.jpg` file in Explorer, choose **Open with -> Choose another app -> Always**, and point Windows to `fastNotepad.exe` or `fastImage.exe`.

</details>

---

## Built With

* [`eframe` / `egui`](https://github.com/emilk/egui) for instant GPU-accelerated native UI
* [`windows-rs`](https://github.com/microsoft/windows-rs) for Win32 global hotkeys and shell integration
* [`image`](https://github.com/image-rs/image) for multi-format image decoding and export
* [`regex`](https://github.com/rust-lang/regex), [`walkdir`](https://github.com/BurntSushi/walkdir), [`rfd`](https://github.com/PolyMeilex/rfd), [`arboard`](https://github.com/1Password/arboard)

<br/>
<p align="center">
  <sub>Built by <a href="https://github.com/sivaahari">sivaahari</a> — more Windows defaults on the chopping block soon.</sub>
</p>
