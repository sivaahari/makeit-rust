pub const TOPBAR_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
  :root {
    --accent: #e0532c;
    --accent-soft: rgba(224, 83, 44, 0.14);
    --bg-bar-top: #101218;
    --bg-bar-bot: #090b10;
    --bg-omni: #0b0d13;
    --border: #1e2330;
    --font-ui: "Segoe UI", system-ui, sans-serif;
    --font-size: 15px;
    --anim: 180ms;
  }
  * { box-sizing: border-box; user-select: none; margin: 0; padding: 0; }
  html, body {
    width: 100%; height: 100%; overflow: hidden;
    background: var(--bg-bar-bot); color: #e2e8f0;
    font-family: var(--font-ui); font-size: var(--font-size);
  }
  .bar {
    height: 48px; display: flex; align-items: center; gap: 6px;
    padding: 0 8px 0 10px;
    background: linear-gradient(180deg, var(--bg-bar-top) 0%, var(--bg-bar-bot) 100%);
    border-bottom: 1px solid var(--border);
  }
  .btn {
    position: relative; width: 32px; height: 32px; border: none;
    background: transparent; color: #94a3b8; border-radius: 8px;
    cursor: pointer; display: flex; align-items: center; justify-content: center;
    transition: transform var(--anim) cubic-bezier(0.22,1,0.36,1), color var(--anim) ease, background var(--anim) ease;
  }
  .btn svg { width: 16px; height: 16px; stroke: currentColor; fill: none; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .btn:hover { background: #1a1f2c; color: #f8fafc; transform: translateY(-1.5px) scale(1.04); }
  .btn:active { transform: scale(0.90); }
  .btn.on { color: var(--accent); background: var(--accent-soft); }
  .btn.close:hover { background: #dc2626; color: #ffffff; }

  .reload-spin svg { transition: transform 420ms cubic-bezier(0.22,1,0.36,1); }
  .reload-spin.loading svg { transform: rotate(360deg); color: var(--accent); }

  .omni-wrap {
    flex: 1; max-width: 720px; margin: 0 auto; position: relative;
    display: flex; align-items: center;
  }
  .omni {
    width: 100%; height: 32px; padding: 0 44px 0 13px;
    background: var(--bg-omni); color: #f1f5f9;
    border: 1px solid var(--border); border-radius: 9px;
    outline: none; font-family: var(--font-ui); font-size: calc(var(--font-size) - 1px);
    user-select: text;
    transition: border-color var(--anim) ease, background var(--anim) ease, transform var(--anim) cubic-bezier(0.22,1,0.36,1);
  }
  .omni:focus { border-color: var(--accent); background: #10131c; transform: scale(1.004); }
  .omni-line {
    position: absolute; left: 12px; right: 12px; bottom: 0; height: 2px;
    background: var(--accent); border-radius: 2px;
    transform: scaleX(0); opacity: 0; pointer-events: none;
    transition: transform 220ms cubic-bezier(0.22,1,0.36,1), opacity 180ms ease;
  }
  .omni:focus + .omni-line { transform: scaleX(1); opacity: 1; }

  .zoom-pill {
    position: absolute; right: 8px; padding: 2px 6px; border-radius: 5px;
    background: #1a1f2c; color: var(--accent); font-size: 11px; font-family: "Consolas", monospace;
    cursor: pointer; opacity: 0; transform: scale(0.9); pointer-events: none;
    transition: opacity 160ms ease, transform 160ms cubic-bezier(0.22,1,0.36,1);
  }
  .zoom-pill.show { opacity: 1; transform: scale(1); pointer-events: auto; }

  @keyframes shieldPop {
    0% { transform: scale(1); }
    45% { transform: scale(1.16); }
    100% { transform: scale(1); }
  }
  .shield-btn { width: auto; padding: 0 9px; gap: 5px; font-size: 12px; font-family: "Consolas", monospace; }
  .shield-btn.pop { animation: shieldPop 320ms cubic-bezier(0.22,1,0.36,1); }
  .sep { width: 1px; height: 18px; background: var(--border); margin: 0 2px; }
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
    <input class="omni" id="url" placeholder="Search Google or enter URL..." spellcheck="false" />
    <div class="omni-line"></div>
    <span class="zoom-pill" id="zoomPill" title="Reset Zoom (Ctrl+0)" onclick="send('zoom_reset')">100%</span>
  </div>

  <button class="btn" id="starBtn" title="Bookmark" onclick="send('toggle_bookmark')">
    <svg viewBox="0 0 24 24"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
  </button>
  <button class="btn shield-btn" id="shieldBtn" title="Native Ad Blocker" onclick="send('toggle_shield')">
    <svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
    <span id="blockedCount">0</span>
  </button>
  <button class="btn" title="Settings" onclick="send('open_settings')">
    <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.86 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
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
    <button class="btn" title="Maximize / Restore" onclick="send('win_max')">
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
  let lastBlocked = 0;
  function send(msg) { window.ipc.postMessage(msg); }

  dragBar.addEventListener('mousedown', (e) => {
    if (e.button === 0 && !e.target.closest('button, input, .zoom-pill')) send('win_drag');
  });
  dragBar.addEventListener('dblclick', (e) => {
    if (!e.target.closest('button, input, .zoom-pill')) send('win_max');
  });

  urlInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') { send('navigate:' + urlInput.value); urlInput.blur(); }
    else if (e.key === 'Escape') { urlInput.blur(); }
  });
  urlInput.addEventListener('focus', () => urlInput.select());
  window.focusUrl = () => { urlInput.focus(); urlInput.select(); };

  function applySurface(theme, accent, fontFamily, fontSize, anim) {
    const r = document.documentElement.style;
    r.setProperty('--accent', accent);
    r.setProperty('--accent-soft', accent + '24');
    r.setProperty('--font-ui', fontFamily);
    r.setProperty('--font-size', fontSize + 'px');
    r.setProperty('--anim', anim === 'off' ? '0ms' : (anim === 'snappy' ? '100ms' : '190ms'));
    const surfaces = {
      obsidian: ['#101218', '#090b10', '#0b0d13', '#1e2330'],
      midnight: ['#0c1322', '#070b14', '#090f1d', '#1b263d'],
      charcoal: ['#1a1a1f', '#111115', '#15151a', '#2a2a32'],
      oled:     ['#0a0a0c', '#000000', '#050507', '#1c1c22'],
    };
    const s = surfaces[theme] || surfaces.obsidian;
    r.setProperty('--bg-bar-top', s[0]);
    r.setProperty('--bg-bar-bot', s[1]);
    r.setProperty('--bg-omni', s[2]);
    r.setProperty('--border', s[3]);
  }

  window.renderTopBar = (state) => {
    applySurface(state.surface, state.accent, state.font_family, state.font_size, state.animations);

    if (document.activeElement !== urlInput) {
      urlInput.value = state.active_url.startsWith('fastbrowse://') ? '' : state.active_url;
    }
    document.getElementById('starBtn').className = 'btn' + (state.bookmarked ? ' on' : '');
    const sb = document.getElementById('shieldBtn');
    sb.className = 'btn shield-btn' + (state.shield ? ' on' : '');
    if (state.blocked_count > lastBlocked) {
      sb.classList.add('pop');
      setTimeout(() => sb.classList.remove('pop'), 340);
    }
    lastBlocked = state.blocked_count;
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
  :root {
    --accent: #e0532c;
    --bg-rail: #0b0d13;
    --border: #1e2330;
    --font-ui: "Segoe UI", system-ui, sans-serif;
    --font-size: 15px;
    --anim: 180ms;
  }
  * { box-sizing: border-box; user-select: none; margin: 0; padding: 0; }
  html, body {
    width: 100%; height: 100%; overflow: hidden;
    background: var(--bg-rail); color: #e2e8f0;
    font-family: var(--font-ui); font-size: calc(var(--font-size) - 1px);
  }
  .rail {
    width: 100%; height: 100%; display: flex; flex-direction: column;
    padding: 8px 6px; gap: 8px;
    border-right: 1px solid var(--border);
  }
  .rail.right { border-right: none; border-left: 1px solid var(--border); }

  .new-btn {
    height: 34px; border: 1px dashed #2a3142; border-radius: 8px;
    background: #10131c; color: #94a3b8; cursor: pointer;
    display: flex; align-items: center; justify-content: center; gap: 6px;
    font-size: calc(var(--font-size) - 1.5px); overflow: hidden; white-space: nowrap;
    transition: transform var(--anim) cubic-bezier(0.22,1,0.36,1), border-color var(--anim) ease, color var(--anim) ease;
  }
  .new-btn:hover { border-color: var(--accent); color: #f8fafc; transform: translateY(-1px); }
  .rail.mini .new-label { display: none; }

  .tabs-list {
    flex: 1; overflow-y: auto; overflow-x: hidden;
    display: flex; flex-direction: column; gap: 4px;
  }
  .tabs-list::-webkit-scrollbar { width: 4px; }
  .tabs-list::-webkit-scrollbar-thumb { background: #232938; border-radius: 4px; }

  @keyframes tabIn {
    from { opacity: 0; transform: translateX(-10px) scale(0.96); }
    to   { opacity: 1; transform: translateX(0) scale(1); }
  }
  @keyframes pulse {
    0%, 100% { opacity: 0.35; transform: scale(0.85); }
    50%      { opacity: 1;    transform: scale(1.25); }
  }

  .tab {
    position: relative; height: 34px; padding: 0 8px;
    border-radius: 8px; background: transparent; color: #8b98ae;
    display: flex; align-items: center; gap: 9px; cursor: pointer;
    animation: tabIn 180ms cubic-bezier(0.22,1,0.36,1);
    transition: transform var(--anim) cubic-bezier(0.22,1,0.36,1), background var(--anim) ease, color var(--anim) ease;
  }
  .tab::before {
    content: ""; position: absolute; left: 2px; top: 7px; bottom: 7px; width: 3px;
    border-radius: 2px; background: var(--accent);
    opacity: 0; transform: scaleY(0.3);
    transition: opacity var(--anim) ease, transform var(--anim) cubic-bezier(0.22,1,0.36,1);
  }
  .tab:hover { background: #151924; color: #cbd5e1; transform: translateX(2px); }
  .tab.active { background: #191e2b; color: #f8fafc; }
  .tab.active::before { opacity: 1; transform: scaleY(1); }

  .badge {
    width: 20px; height: 20px; border-radius: 6px;
    background: #171c28; color: #94a3b8; font-size: 11px; font-weight: 600;
    display: flex; align-items: center; justify-content: center; flex-shrink: 0;
    transition: background var(--anim) ease, color var(--anim) ease;
  }
  .tab.active .badge { background: var(--accent); color: #ffffff; }
  .tab.loading .badge { animation: pulse 850ms ease-in-out infinite; }

  .tab-title {
    flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    opacity: 1; transition: opacity 150ms ease;
  }
  .rail.mini .tab-title, .rail.mini .tab-close, .rail.mini .bm-wrap { display: none; }
  .rail.mini .tab { justify-content: center; padding: 0; }
  .rail.mini .tab:hover { transform: scale(1.06); }

  .tab-close {
    width: 18px; height: 18px; border: none; border-radius: 5px;
    background: transparent; color: #64748b; cursor: pointer;
    opacity: 0; font-size: 14px; line-height: 18px;
    transition: opacity 120ms ease, background 120ms ease, color 120ms ease;
  }
  .tab:hover .tab-close, .tab.active .tab-close { opacity: 1; }
  .tab-close:hover { background: #2a3142; color: #f8fafc; }

  .bm-wrap { display: flex; flex-direction: column; gap: 5px; }
  .bm-title {
    font-size: 10.5px; letter-spacing: 0.08em; text-transform: uppercase;
    color: #526079; padding: 2px 4px;
  }
  .bm-list { display: flex; flex-wrap: wrap; gap: 4px; }
  .bm {
    padding: 4px 8px; border-radius: 6px; border: 1px solid var(--border);
    background: #10131c; color: #94a3b8; cursor: pointer; font-size: 12px;
    transition: transform var(--anim) ease, border-color var(--anim) ease, color var(--anim) ease;
  }
  .bm:hover { border-color: var(--accent); color: #f8fafc; transform: translateY(-1px); }
</style>
</head>
<body>
<div class="rail mini" id="rail">
  <button class="new-btn" onclick="send('new_tab')"><span>+</span><span class="new-label">New Tab</span></button>
  <div class="tabs-list" id="tabs"></div>
  <div class="bm-wrap" id="bmWrap">
    <div class="bm-title">Bookmarks</div>
    <div class="bm-list" id="bookmarks"></div>
  </div>
</div>
<script>
  function send(msg) { window.ipc.postMessage(msg); }

  document.addEventListener('mouseenter', () => send('sidebar_hover:1'));
  document.addEventListener('mouseleave', () => send('sidebar_hover:0'));

  window.renderSidebar = (state) => {
    const r = document.documentElement.style;
    r.setProperty('--accent', state.accent);
    r.setProperty('--font-ui', state.font_family);
    r.setProperty('--font-size', state.font_size + 'px');
    r.setProperty('--anim', state.animations === 'off' ? '0ms' : (state.animations === 'snappy' ? '100ms' : '190ms'));
    const surfaces = { obsidian: '#0b0d13', midnight: '#090f1d', charcoal: '#15151a', oled: '#050507' };
    r.setProperty('--bg-rail', surfaces[state.surface] || '#0b0d13');

    const rail = document.getElementById('rail');
    const isMini = state.auto_hover && !state.hovered;
    rail.className = 'rail' + (state.dock === 'right' ? ' right' : '') + (isMini ? ' mini' : '');

    const tabsEl = document.getElementById('tabs');
    const existing = new Map();
    for (const child of Array.from(tabsEl.children)) existing.set(child.dataset.id, child);
    const wantedIds = new Set(state.tabs.map(t => String(t.id)));
    for (const [id, el] of existing.entries()) if (!wantedIds.has(id)) el.remove();

    state.tabs.forEach((t) => {
      const idStr = String(t.id);
      let el = existing.get(idStr);
      if (!el) {
        el = document.createElement('div');
        el.dataset.id = idStr;
        el.onclick = () => send('switch:' + t.id);
        const badge = document.createElement('span');
        badge.className = 'badge';
        const title = document.createElement('span');
        title.className = 'tab-title';
        const cls = document.createElement('button');
        cls.className = 'tab-close';
        cls.textContent = '×';
        cls.onclick = (ev) => { ev.stopPropagation(); send('close:' + t.id); };
        el.appendChild(badge);
        el.appendChild(title);
        el.appendChild(cls);
        tabsEl.appendChild(el);
      }
      el.className = 'tab' + (t.id === state.active_id ? ' active' : '') + (t.loading ? ' loading' : '');
      const label = t.title || 'New Tab';
      el.querySelector('.badge').textContent = label.trim().charAt(0).toUpperCase() || 'T';
      el.querySelector('.tab-title').textContent = label;
    });

    const bmWrap = document.getElementById('bmWrap');
    bmWrap.style.display = state.show_bookmarks ? 'flex' : 'none';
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

pub const SETTINGS_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<title>Settings - fastBrowse</title>
<style>
  :root { --accent: #e0532c; --bg: #090b10; --card: #10131c; --border: #1e2330; }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    background: var(--bg); color: #e2e8f0;
    font-family: "Segoe UI", system-ui, sans-serif; font-size: 15px;
    padding: 36px 24px;
  }
  .container { max-width: 780px; margin: 0 auto; display: flex; flex-direction: column; gap: 20px; }
  h1 { font-size: 24px; font-weight: 600; color: #f8fafc; margin-bottom: 4px; }
  .sub { color: #8b98ae; font-size: 13.5px; margin-bottom: 8px; }
  .card {
    background: var(--card); border: 1px solid var(--border); border-radius: 12px;
    padding: 20px; display: flex; flex-direction: column; gap: 16px;
    transition: border-color 180ms ease;
  }
  .card:hover { border-color: #2d3548; }
  .card h2 { font-size: 14px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--accent); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 16px; flex-wrap: wrap; }
  .row label { color: #cbd5e1; }
  select, input[type="text"], textarea {
    background: #090b10; color: #f1f5f9; border: 1px solid var(--border);
    border-radius: 7px; padding: 7px 11px; font-size: 14px; outline: none;
  }
  select:focus, input[type="text"]:focus, textarea:focus { border-color: var(--accent); }
  .swatches { display: flex; gap: 8px; }
  .swatch {
    width: 26px; height: 26px; border-radius: 50%; cursor: pointer;
    border: 2px solid transparent; transition: transform 140ms ease, border-color 140ms ease;
  }
  .swatch:hover { transform: scale(1.14); }
  .swatch.active { border-color: #ffffff; transform: scale(1.14); }
  input[type="checkbox"] { width: 18px; height: 18px; accent-color: var(--accent); cursor: pointer; }
  input[type="range"] { accent-color: var(--accent); width: 170px; cursor: pointer; }
  textarea { width: 100%; min-height: 76px; font-family: "Consolas", monospace; font-size: 13px; }
  .stat { font-family: "Consolas", monospace; color: var(--accent); font-weight: 600; }
</style>
</head>
<body>
<div class="container">
  <div>
    <h1>fastBrowse Settings</h1>
    <p class="sub">Changes apply immediately across the browser.</p>
  </div>

  <div class="card">
    <h2>Theme &amp; Motion</h2>
    <div class="row">
      <label>Primary Accent</label>
      <div class="swatches" id="swatches"></div>
    </div>
    <div class="row">
      <label>Surface Theme</label>
      <select id="surface" onchange="save()">
        <option value="obsidian">Obsidian</option>
        <option value="midnight">Midnight</option>
        <option value="charcoal">Charcoal</option>
        <option value="oled">OLED Black</option>
      </select>
    </div>
    <div class="row">
      <label>Animations</label>
      <select id="animations" onchange="save()">
        <option value="smooth">Smooth</option>
        <option value="snappy">Snappy</option>
        <option value="off">Off</option>
      </select>
    </div>
  </div>

  <div class="card">
    <h2>Typography</h2>
    <div class="row">
      <label>Default Font Size (<span id="fsVal">15</span>px)</label>
      <input type="range" id="font_size" min="12" max="22" step="1" oninput="fsVal.textContent=this.value; save()" />
    </div>
    <div class="row">
      <label>Font Family</label>
      <select id="font_family" onchange="save()">
        <option value='"Segoe UI", system-ui, sans-serif'>Segoe UI</option>
        <option value='"Consolas", monospace'>Consolas Mono</option>
        <option value='"Georgia", serif'>Georgia Serif</option>
        <option value='"Verdana", sans-serif'>Verdana</option>
      </select>
    </div>
  </div>

  <div class="card">
    <h2>Layout</h2>
    <div class="row">
      <label>Sidebar Dock</label>
      <select id="sidebar_dock" onchange="save()">
        <option value="Left">Left</option>
        <option value="Right">Right</option>
        <option value="Collapsed">Hidden</option>
      </select>
    </div>
    <div class="row">
      <label>Auto-Collapse Sidebar (Expand on Hover)</label>
      <input type="checkbox" id="sidebar_auto_hover" onchange="save()" />
    </div>
    <div class="row">
      <label>Expanded Sidebar Width (<span id="swVal">236</span>px)</label>
      <input type="range" id="sidebar_width" min="180" max="320" step="8" oninput="swVal.textContent=this.value; save()" />
    </div>
    <div class="row">
      <label>Show Bookmarks in Sidebar</label>
      <input type="checkbox" id="show_bookmarks" onchange="save()" />
    </div>
  </div>

  <div class="card">
    <h2>Search &amp; Native Ad Blocker</h2>
    <div class="row">
      <label>Default Search Engine</label>
      <select id="search_engine" onchange="save()">
        <option value="google">Google</option>
        <option value="duckduckgo">DuckDuckGo</option>
        <option value="bing">Bing</option>
        <option value="brave">Brave Search</option>
      </select>
    </div>
    <div class="row">
      <label>Home Page URL</label>
      <input type="text" id="home_url" style="width:280px" onchange="save()" />
    </div>
    <div class="row">
      <label>Native Ad &amp; Tracker Blocker (<span class="stat" id="totalBlocked">0</span> blocked)</label>
      <input type="checkbox" id="shield_enabled" onchange="save()" />
    </div>
    <div class="row">
      <label>Cosmetic Ad Container Hiding</label>
      <input type="checkbox" id="cosmetic_filter" onchange="save()" />
    </div>
    <div>
      <label style="display:block; margin-bottom:6px; color:#94a3b8;">Custom Blocked Domains (one per line)</label>
      <textarea id="custom_domains" onchange="save()"></textarea>
    </div>
  </div>
</div>

<script>
  const COLORS = ['#e0532c', '#f59e0b', '#ef4444', '#10b981', '#22d3ee', '#a855f7'];
  let currentAccent = '#e0532c';

  function renderSwatches() {
    const el = document.getElementById('swatches');
    el.innerHTML = '';
    for (const c of COLORS) {
      const s = document.createElement('div');
      s.className = 'swatch' + (c === currentAccent ? ' active' : '');
      s.style.background = c;
      s.onclick = () => { currentAccent = c; renderSwatches(); save(); };
      el.appendChild(s);
    }
  }

  window.loadSettings = (cfg) => {
    currentAccent = cfg.accent_color;
    document.documentElement.style.setProperty('--accent', currentAccent);
    renderSwatches();
    document.getElementById('surface').value = cfg.surface_theme;
    document.getElementById('animations').value = cfg.animations;
    document.getElementById('font_size').value = cfg.font_size;
    document.getElementById('fsVal').textContent = cfg.font_size;
    document.getElementById('font_family').value = cfg.font_family;
    document.getElementById('sidebar_dock').value = cfg.sidebar_dock;
    document.getElementById('sidebar_auto_hover').checked = cfg.sidebar_auto_hover;
    document.getElementById('sidebar_width').value = cfg.sidebar_width;
    document.getElementById('swVal').textContent = cfg.sidebar_width;
    document.getElementById('show_bookmarks').checked = cfg.show_bookmarks;
    document.getElementById('search_engine').value = cfg.search_engine;
    document.getElementById('home_url').value = cfg.home_url;
    document.getElementById('shield_enabled').checked = cfg.shield_enabled;
    document.getElementById('cosmetic_filter').checked = cfg.cosmetic_filter;
    document.getElementById('totalBlocked').textContent = cfg.total_ads_blocked;
    document.getElementById('custom_domains').value = (cfg.custom_blocked_domains || []).join('\n');
  };

  function save() {
    document.documentElement.style.setProperty('--accent', currentAccent);
    const payload = {
      accent_color: currentAccent,
      surface_theme: document.getElementById('surface').value,
      animations: document.getElementById('animations').value,
      font_size: parseInt(document.getElementById('font_size').value, 10),
      font_family: document.getElementById('font_family').value,
      sidebar_dock: document.getElementById('sidebar_dock').value,
      sidebar_auto_hover: document.getElementById('sidebar_auto_hover').checked,
      sidebar_width: parseInt(document.getElementById('sidebar_width').value, 10),
      show_bookmarks: document.getElementById('show_bookmarks').checked,
      search_engine: document.getElementById('search_engine').value,
      home_url: document.getElementById('home_url').value.trim() || 'https://www.google.com',
      shield_enabled: document.getElementById('shield_enabled').checked,
      cosmetic_filter: document.getElementById('cosmetic_filter').checked,
      custom_blocked_domains: document.getElementById('custom_domains').value
        .split('\n').map(s => s.trim()).filter(Boolean),
    };
    window.ipc.postMessage('apply_settings:' + JSON.stringify(payload));
  }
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
