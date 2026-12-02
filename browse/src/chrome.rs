pub const TOPBAR_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
  * { box-sizing: border-box; user-select: none; margin: 0; padding: 0; }
  html, body {
    width: 100%; height: 100%; overflow: hidden;
    background: #090b10; color: #e2e8f0;
    font-family: "Segoe UI", system-ui, sans-serif;
  }
  .bar {
    height: 46px; display: flex; align-items: center; gap: 6px;
    padding: 0 8px 0 10px;
    background: linear-gradient(180deg, #0e121b 0%, #090b10 100%);
    border-bottom: 1px solid #1c2333;
  }
  .btn {
    position: relative; width: 30px; height: 30px; border: none;
    background: transparent; color: #8b98ae; border-radius: 7px;
    cursor: pointer; display: flex; align-items: center; justify-content: center;
    transition: transform 140ms cubic-bezier(0.22,1,0.36,1), color 140ms ease, background 140ms ease;
  }
  .btn svg { width: 15px; height: 15px; stroke: currentColor; fill: none; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .btn:hover { background: #171d2b; color: #f8fafc; transform: translateY(-1px); }
  .btn:active { transform: scale(0.92); }
  .btn.on { color: #22d3ee; background: rgba(34, 211, 238, 0.10); }
  .btn.close:hover { background: #dc2626; color: #ffffff; }

  .reload-spin svg { transition: transform 380ms cubic-bezier(0.22,1,0.36,1); }
  .reload-spin.loading svg { transform: rotate(360deg); color: #22d3ee; }

  .omni-wrap {
    flex: 1; max-width: 680px; margin: 0 auto; position: relative;
    display: flex; align-items: center;
  }
  .omni {
    width: 100%; height: 30px; padding: 0 38px 0 12px;
    background: #0b0e16; color: #e2e8f0;
    border: 1px solid #1c2333; border-radius: 8px;
    outline: none; font-family: "Consolas", "Segoe UI", monospace; font-size: 12.5px;
    user-select: text;
    transition: border-color 160ms ease, background 160ms ease;
  }
  .omni:focus { border-color: #22d3ee; background: #0d121d; }
  .zoom-pill {
    position: absolute; right: 8px; padding: 1px 6px; border-radius: 4px;
    background: #171d2b; color: #22d3ee; font-size: 10.5px; font-family: "Consolas", monospace;
    cursor: pointer; opacity: 0; pointer-events: none;
    transition: opacity 150ms ease;
  }
  .zoom-pill.show { opacity: 1; pointer-events: auto; }

  .shield-btn { width: auto; padding: 0 8px; gap: 5px; font-size: 11px; font-family: "Consolas", monospace; }
  .sep { width: 1px; height: 18px; background: #1c2333; margin: 0 2px; }
  .win-ctrls { display: flex; align-items: center; gap: 2px; }
</style>
</head>
<body>
<div class="bar" id="dragBar">
  <button class="btn" title="Back (Alt+Left)" onclick="send('back')">
    <svg viewBox="0 0 24 24"><path d="M15 18l-6-6 6-6"/></svg>
  </button>
  <button class="btn" title="Forward (Alt+Right)" onclick="send('forward')">
    <svg viewBox="0 0 24 24"><path d="M9 18l6-6-6-6"/></svg>
  </button>
  <button class="btn reload-spin" id="reloadBtn" title="Reload (Ctrl+R)" onclick="send('reload')">
    <svg viewBox="0 0 24 24"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/></svg>
  </button>

  <div class="omni-wrap">
    <input class="omni" id="url" placeholder="Search or enter URL..." spellcheck="false" />
    <span class="zoom-pill" id="zoomPill" title="Reset Zoom (Ctrl+0)" onclick="send('zoom_reset')">100%</span>
  </div>

  <button class="btn" id="starBtn" title="Bookmark" onclick="send('toggle_bookmark')">
    <svg viewBox="0 0 24 24"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
  </button>
  <button class="btn shield-btn" id="shieldBtn" title="Tracker Shield" onclick="send('toggle_shield')">
    <svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
    <span id="blockedCount">0</span>
  </button>

  <div class="sep"></div>

  <div class="win-ctrls">
    <button class="btn" id="scaffoldBtn" title="Sidebar Layout (Left / Right / Hide)" onclick="send('cycle_dock')">
      <svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><line x1="9" y1="4" x2="9" y2="20"/></svg>
    </button>
    <button class="btn" id="pinBtn" title="Always on Top" onclick="send('toggle_pin')">
      <svg viewBox="0 0 24 24"><path d="M12 17v5"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/></svg>
    </button>
    <button class="btn" title="Minimize" onclick="send('win_min')">
      <svg viewBox="0 0 24 24"><line x1="5" y1="12" x2="19" y2="12"/></svg>
    </button>
    <button class="btn" id="maxBtn" title="Maximize / Restore" onclick="send('win_max')">
      <svg viewBox="0 0 24 24"><rect x="5" y="5" width="14" height="14" rx="2"/></svg>
    </button>
    <button class="btn close" title="Close" onclick="send('win_close')">
      <svg viewBox="0 0 24 24"><line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/></svg>
    </button>
  </div>
</div>

<script>
  const urlInput = document.getElementById('url');
  const dragBar = document.getElementById('dragBar');
  function send(msg) { window.ipc.postMessage(msg); }

  dragBar.addEventListener('mousedown', (e) => {
    if (e.button === 0 && !e.target.closest('button, input, .zoom-pill')) {
      send('win_drag');
    }
  });
  dragBar.addEventListener('dblclick', (e) => {
    if (!e.target.closest('button, input, .zoom-pill')) {
      send('win_max');
    }
  });

  urlInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') { send('navigate:' + urlInput.value); urlInput.blur(); }
    else if (e.key === 'Escape') { urlInput.blur(); }
  });
  urlInput.addEventListener('focus', () => urlInput.select());
  window.focusUrl = () => { urlInput.focus(); urlInput.select(); };

  window.renderTopBar = (state) => {
    if (document.activeElement !== urlInput) {
      urlInput.value = state.active_url === 'about:blank' ? '' : state.active_url;
    }
    document.getElementById('starBtn').className = 'btn' + (state.bookmarked ? ' on' : '');
    const sb = document.getElementById('shieldBtn');
    sb.className = 'btn shield-btn' + (state.shield ? ' on' : '');
    document.getElementById('blockedCount').textContent = state.blocked_count;

    document.getElementById('pinBtn').className = 'btn' + (state.pinned ? ' on' : '');
    document.getElementById('reloadBtn').className = 'btn reload-spin' + (state.active_loading ? ' loading' : '');

    const zp = document.getElementById('zoomPill');
    const pct = Math.round(state.zoom * 100);
    zp.textContent = pct + '%';
    zp.className = 'zoom-pill' + (pct !== 100 ? ' show' : '');

    const sc = document.getElementById('scaffoldBtn');
    sc.className = 'btn' + (state.dock !== 'collapsed' ? ' on' : '');
    if (state.dock === 'right') {
      sc.innerHTML = '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><line x1="15" y1="4" x2="15" y2="20"/></svg>';
    } else {
      sc.innerHTML = '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><line x1="9" y1="4" x2="9" y2="20"/></svg>';
    }
  };
</script>
</body>
</html>
"#;

pub const SIDEBAR_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
  * { box-sizing: border-box; user-select: none; margin: 0; padding: 0; }
  html, body {
    width: 100%; height: 100%; overflow: hidden;
    background: #0b0e16; color: #e2e8f0;
    font-family: "Segoe UI", system-ui, sans-serif; font-size: 12.5px;
  }
  .rail {
    width: 100%; height: 100%; display: flex; flex-direction: column;
    padding: 10px 8px; gap: 8px;
    border-right: 1px solid #1c2333;
  }
  .rail.right { border-right: none; border-left: 1px solid #1c2333; }

  .new-btn {
    height: 32px; border: 1px dashed #242d42; border-radius: 8px;
    background: #0e131f; color: #94a3b8; cursor: pointer;
    display: flex; align-items: center; justify-content: center; gap: 6px;
    font-size: 12px;
    transition: transform 150ms cubic-bezier(0.22,1,0.36,1), border-color 150ms ease, color 150ms ease;
  }
  .new-btn:hover { border-color: #22d3ee; color: #f8fafc; transform: translateY(-1px); }
  .new-btn:active { transform: scale(0.97); }

  .tabs-list {
    flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 4px;
    padding-right: 2px;
  }
  .tabs-list::-webkit-scrollbar { width: 4px; }
  .tabs-list::-webkit-scrollbar-thumb { background: #1e2638; border-radius: 4px; }

  @keyframes tabIn {
    from { opacity: 0; transform: translateX(-10px) scale(0.97); }
    to   { opacity: 1; transform: translateX(0) scale(1); }
  }
  @keyframes pulse {
    0%, 100% { opacity: 0.35; transform: scale(0.85); }
    50%      { opacity: 1;    transform: scale(1.15); }
  }

  .tab {
    position: relative; height: 34px; padding: 0 8px 0 11px;
    border-radius: 8px; background: transparent; color: #8b98ae;
    display: flex; align-items: center; gap: 8px; cursor: pointer;
    animation: tabIn 160ms cubic-bezier(0.22,1,0.36,1);
    transition: transform 140ms cubic-bezier(0.22,1,0.36,1), background 140ms ease, color 140ms ease;
  }
  .tab::before {
    content: ""; position: absolute; left: 3px; top: 7px; bottom: 7px; width: 2.5px;
    border-radius: 2px; background: linear-gradient(180deg, #22d3ee, #818cf8);
    opacity: 0; transform: scaleY(0.4);
    transition: opacity 160ms ease, transform 160ms cubic-bezier(0.22,1,0.36,1);
  }
  .tab:hover { background: #131826; color: #cbd5e1; transform: translateX(2px); }
  .tab.active { background: #151c2c; color: #f8fafc; }
  .tab.active::before { opacity: 1; transform: scaleY(1); }

  .dot {
    width: 6px; height: 6px; border-radius: 50%; background: #334155; flex-shrink: 0;
    transition: background 150ms ease;
  }
  .tab.active .dot { background: #22d3ee; }
  .tab.loading .dot { background: #22d3ee; animation: pulse 900ms ease-in-out infinite; }

  .tab-title { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tab-close {
    width: 18px; height: 18px; border: none; border-radius: 5px;
    background: transparent; color: #64748b; cursor: pointer;
    opacity: 0; font-size: 13px; line-height: 18px;
    transition: opacity 120ms ease, background 120ms ease, color 120ms ease;
  }
  .tab:hover .tab-close, .tab.active .tab-close { opacity: 1; }
  .tab-close:hover { background: #263047; color: #f8fafc; }

  .bm-title {
    font-size: 10.5px; letter-spacing: 0.08em; text-transform: uppercase;
    color: #526079; padding: 4px 4px 2px 4px;
  }
  .bm-list { display: flex; flex-wrap: wrap; gap: 4px; }
  .bm {
    padding: 4px 8px; border-radius: 6px; border: 1px solid #1c2333;
    background: #0e131f; color: #94a3b8; cursor: pointer; font-size: 11px;
    transition: transform 130ms ease, border-color 130ms ease, color 130ms ease;
  }
  .bm:hover { border-color: #22d3ee; color: #f8fafc; transform: translateY(-1px); }
</style>
</head>
<body>
<div class="rail" id="rail">
  <button class="new-btn" onclick="send('new_tab')">+ New Tab</button>
  <div class="tabs-list" id="tabs"></div>
  <div class="bm-title">Bookmarks</div>
  <div class="bm-list" id="bookmarks"></div>
</div>
<script>
  function send(msg) { window.ipc.postMessage(msg); }

  window.renderSidebar = (state) => {
    const rail = document.getElementById('rail');
    rail.className = 'rail' + (state.dock === 'right' ? ' right' : '');

    // Keyed DOM patching so CSS transitions survive state syncs
    const tabsEl = document.getElementById('tabs');
    const existing = new Map();
    for (const child of Array.from(tabsEl.children)) {
      existing.set(child.dataset.id, child);
    }

    const wantedIds = new Set(state.tabs.map(t => String(t.id)));
    for (const [id, el] of existing.entries()) {
      if (!wantedIds.has(id)) el.remove();
    }

    state.tabs.forEach((t) => {
      const idStr = String(t.id);
      let el = existing.get(idStr);
      if (!el) {
        el = document.createElement('div');
        el.dataset.id = idStr;
        el.onclick = () => send('switch:' + t.id);
        const dot = document.createElement('span');
        dot.className = 'dot';
        const title = document.createElement('span');
        title.className = 'tab-title';
        const cls = document.createElement('button');
        cls.className = 'tab-close';
        cls.textContent = '×';
        cls.onclick = (ev) => { ev.stopPropagation(); send('close:' + t.id); };
        el.appendChild(dot);
        el.appendChild(title);
        el.appendChild(cls);
        tabsEl.appendChild(el);
      }
      el.className = 'tab' + (t.id === state.active_id ? ' active' : '') + (t.loading ? ' loading' : '');
      el.querySelector('.tab-title').textContent = t.title || 'New Tab';
    });

    const bmEl = document.getElementById('bookmarks');
    bmEl.innerHTML = '';
    for (const b of state.bookmarks) {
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
  else if (ctrl && e.key.toLowerCase() === 'b') { e.preventDefault(); window.ipc.postMessage('cycle_dock'); }
  else if ((ctrl && e.key.toLowerCase() === 'r') || e.key === 'F5') { e.preventDefault(); window.ipc.postMessage('reload'); }
  else if (ctrl && (e.key === '=' || e.key === '+')) { e.preventDefault(); window.ipc.postMessage('zoom_in'); }
  else if (ctrl && e.key === '-') { e.preventDefault(); window.ipc.postMessage('zoom_out'); }
  else if (ctrl && e.key === '0') { e.preventDefault(); window.ipc.postMessage('zoom_reset'); }
  else if (ctrl && e.key === 'Tab') { e.preventDefault(); window.ipc.postMessage('next_tab'); }
  else if (e.key === 'F11') { e.preventDefault(); window.ipc.postMessage('fullscreen'); }
  else if (e.key === 'F12') { e.preventDefault(); window.ipc.postMessage('devtools'); }
});
"#;
