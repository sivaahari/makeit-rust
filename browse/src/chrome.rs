pub const CHROME_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
  * { box-sizing: border-box; user-select: none; margin: 0; padding: 0; }
  html, body {
    width: 100%; height: 100%; overflow: hidden;
    background: #12141a; color: #e2e8f0;
    font-family: "Segoe UI", system-ui, sans-serif;
    font-size: 12.5px;
  }
  .wrap { display: flex; flex-direction: column; height: 74px; border-bottom: 1px solid #232834; }
  .tabs-row {
    height: 34px; display: flex; align-items: center; gap: 4px;
    padding: 4px 8px 0 8px; background: #0e1015; overflow-x: auto;
  }
  .tabs-row::-webkit-scrollbar { display: none; }
  .tab {
    display: flex; align-items: center; gap: 6px;
    height: 28px; max-width: 190px; min-width: 80px;
    padding: 0 8px 0 10px; border-radius: 6px 6px 0 0;
    background: transparent; color: #8b95a8; cursor: pointer;
    border: 1px solid transparent; border-bottom: none;
  }
  .tab:hover { background: #181c25; color: #cbd5e1; }
  .tab.active {
    background: #161922; color: #f1f5f9;
    border-color: #252b38;
  }
  .tab-title { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tab-close {
    width: 16px; height: 16px; border: none; background: transparent;
    color: #64748b; border-radius: 4px; cursor: pointer; font-size: 13px; line-height: 16px;
  }
  .tab-close:hover { background: #2c3344; color: #f8fafc; }
  .new-tab {
    width: 26px; height: 26px; border: none; background: transparent;
    color: #94a3b8; border-radius: 6px; cursor: pointer; font-size: 16px;
  }
  .new-tab:hover { background: #1e232f; color: #f8fafc; }

  .nav-row {
    height: 40px; display: flex; align-items: center; gap: 6px;
    padding: 0 10px; background: #161922;
  }
  .btn {
    width: 28px; height: 28px; border: none; background: transparent;
    color: #94a3b8; border-radius: 6px; cursor: pointer; font-size: 14px;
    display: flex; align-items: center; justify-content: center;
  }
  .btn:hover { background: #232836; color: #f8fafc; }
  .btn.on { color: #38bdf8; }
  .omnibar {
    flex: 1; height: 28px; padding: 0 12px;
    background: #0d0f14; color: #e2e8f0;
    border: 1px solid #262c3a; border-radius: 6px;
    outline: none; font-family: "Consolas", "Segoe UI", monospace; font-size: 12.5px;
    user-select: text;
  }
  .omnibar:focus { border-color: #38bdf8; }
  .bm-strip { display: flex; align-items: center; gap: 4px; max-width: 280px; overflow: hidden; }
  .bm {
    padding: 3px 8px; border-radius: 5px; background: #1d222e; color: #94a3b8;
    border: none; cursor: pointer; font-size: 11.5px; white-space: nowrap;
  }
  .bm:hover { background: #283042; color: #f1f5f9; }
</style>
</head>
<body>
<div class="wrap">
  <div class="tabs-row" id="tabs"></div>
  <div class="nav-row">
    <button class="btn" title="Back (Alt+Left)" onclick="send('back')">&#8592;</button>
    <button class="btn" title="Forward (Alt+Right)" onclick="send('forward')">&#8594;</button>
    <button class="btn" title="Reload (Ctrl+R)" onclick="send('reload')">&#8635;</button>
    <input class="omnibar" id="url" placeholder="Search or enter URL..." spellcheck="false" />
    <button class="btn" id="star" title="Bookmark" onclick="send('toggle_bookmark')">&#9734;</button>
    <button class="btn" id="shield" title="Tracker Shield" onclick="send('toggle_shield')">S</button>
    <div class="bm-strip" id="bookmarks"></div>
  </div>
</div>
<script>
  const urlInput = document.getElementById('url');
  function send(msg) { window.ipc.postMessage(msg); }

  urlInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      send('navigate:' + urlInput.value);
      urlInput.blur();
    } else if (e.key === 'Escape') {
      urlInput.blur();
    }
  });
  urlInput.addEventListener('focus', () => urlInput.select());

  window.focusUrl = () => { urlInput.focus(); urlInput.select(); };

  window.renderChrome = (state) => {
    const tabsEl = document.getElementById('tabs');
    tabsEl.innerHTML = '';
    for (const t of state.tabs) {
      const div = document.createElement('div');
      div.className = 'tab' + (t.id === state.active_id ? ' active' : '');
      div.onclick = () => send('switch:' + t.id);
      const span = document.createElement('span');
      span.className = 'tab-title';
      span.textContent = t.title || 'New Tab';
      const cls = document.createElement('button');
      cls.className = 'tab-close';
      cls.textContent = '×';
      cls.onclick = (ev) => { ev.stopPropagation(); send('close:' + t.id); };
      div.appendChild(span);
      div.appendChild(cls);
      tabsEl.appendChild(div);
    }
    const add = document.createElement('button');
    add.className = 'new-tab';
    add.textContent = '+';
    add.onclick = () => send('new_tab');
    tabsEl.appendChild(add);

    if (document.activeElement !== urlInput) {
      urlInput.value = state.active_url === 'about:blank' ? '' : state.active_url;
    }
    const star = document.getElementById('star');
    star.innerHTML = state.bookmarked ? '&#9733;' : '&#9734;';
    star.className = 'btn' + (state.bookmarked ? ' on' : '');

    const shield = document.getElementById('shield');
    shield.className = 'btn' + (state.shield ? ' on' : '');

    const bmEl = document.getElementById('bookmarks');
    bmEl.innerHTML = '';
    for (const b of state.bookmarks.slice(0, 4)) {
      const btn = document.createElement('button');
      btn.className = 'bm';
      btn.textContent = b.title;
      btn.onclick = () => send('navigate:' + b.url);
      bmEl.appendChild(btn);
    }
  };
</script>
</body>
</html>
"#;

pub const KEY_BRIDGE_JS: &str = r#"
window.addEventListener('keydown', (e) => {
  const ctrl = e.ctrlKey || e.metaKey;
  if (ctrl && e.key.toLowerCase() === 't') { e.preventDefault(); window.ipc.postMessage('new_tab'); }
  else if (ctrl && e.key.toLowerCase() === 'w') { e.preventDefault(); window.ipc.postMessage('close_active'); }
  else if (ctrl && e.key.toLowerCase() === 'l') { e.preventDefault(); window.ipc.postMessage('focus_url'); }
  else if ((ctrl && e.key.toLowerCase() === 'r') || e.key === 'F5') { e.preventDefault(); window.ipc.postMessage('reload'); }
  else if (ctrl && e.key === 'Tab') { e.preventDefault(); window.ipc.postMessage('next_tab'); }
  else if (e.key === 'F11') { e.preventDefault(); window.ipc.postMessage('fullscreen'); }
});
"#;
