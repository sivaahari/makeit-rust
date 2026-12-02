pub const DEFAULT_BLOCKED_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "adnxs.com",
    "adsrvr.org",
    "advertising.com",
    "adroll.com",
    "amazon-adsystem.com",
    "scorecardresearch.com",
    "quantserve.com",
    "outbrain.com",
    "taboola.com",
    "criteo.com",
    "criteo.net",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "casalemedia.com",
    "sharethrough.com",
    "moatads.com",
    "chartbeat.com",
    "hotjar.com",
    "mixpanel.com",
    "segment.io",
    "segment.com",
    "amplitude.com",
    "clarity.ms",
    "bing.com/bat",
    "connect.facebook.net",
    "pixel.facebook.com",
    "analytics.twitter.com",
    "ads-twitter.com",
    "ads.linkedin.com",
    "snap.licdn.com",
    "ads.pinterest.com",
    "analytics.tiktok.com",
    "sentry.io",
    "bugsnag.com",
    "newrelic.com",
    "nr-data.net",
    "omtrdc.net",
    "demdex.net",
    "krxd.net",
    "bluekai.com",
    "mediavine.com",
    "adthrive.com",
    "popads.net",
    "propellerads.com",
];

pub fn is_blocked_url(url: &str, custom_domains: &[String]) -> bool {
    let lower = url.to_ascii_lowercase();
    let Some(after_scheme) = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
    else {
        return false;
    };
    let host = after_scheme.split(['/', ':', '?']).next().unwrap_or("");
    if host.is_empty() {
        return false;
    }
    DEFAULT_BLOCKED_DOMAINS
        .iter()
        .chain(custom_domains.iter().map(|s| s.as_str()).collect::<Vec<_>>().iter())
        .any(|b| {
            let b = b.trim().to_ascii_lowercase();
            !b.is_empty() && (host == b || host.ends_with(&format!(".{b}")))
        })
}

pub fn build_adblock_script(enabled: bool, cosmetic: bool, custom_domains: &[String]) -> String {
    if !enabled {
        return String::new();
    }
    let mut all: Vec<String> = DEFAULT_BLOCKED_DOMAINS.iter().map(|s| s.to_string()).collect();
    for d in custom_domains {
        let t = d.trim().to_ascii_lowercase();
        if !t.is_empty() {
            all.push(t);
        }
    }
    let json_list = serde_json::to_string(&all).unwrap_or_else(|_| "[]".to_string());
    let cosmetic_flag = if cosmetic { "true" } else { "false" };

    format!(
        r#"
(function() {{
  if (location.protocol === 'about:' || location.protocol === 'data:') return;
  const BLOCKED = {json_list};
  const COSMETIC = {cosmetic_flag};
  function isBlocked(u) {{
    try {{
      const h = new URL(u, location.href).hostname.toLowerCase();
      return BLOCKED.some(b => h === b || h.endsWith('.' + b));
    }} catch (_) {{ return false; }}
  }}
  const origFetch = window.fetch;
  if (origFetch) {{
    window.fetch = function(input, init) {{
      const url = typeof input === 'string' ? input : (input && input.url) || '';
      if (url && isBlocked(url)) {{
        try {{ window.ipc.postMessage('ad_blocked'); }} catch (_) {{}}
        return Promise.resolve(new Response('', {{ status: 204, statusText: 'Blocked' }}));
      }}
      return origFetch.apply(this, arguments);
    }};
  }}
  const origOpen = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function(method, url) {{
    if (typeof url === 'string' && isBlocked(url)) {{
      this._fastBrowseBlocked = true;
      try {{ window.ipc.postMessage('ad_blocked'); }} catch (_) {{}}
    }}
    return origOpen.apply(this, arguments);
  }};
  const origSend = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.send = function() {{
    if (this._fastBrowseBlocked) return;
    return origSend.apply(this, arguments);
  }};
  if (COSMETIC) {{
    const css = `
      ins.adsbygoogle, .adsbygoogle, [id^="google_ads_"], [id^="div-gpt-ad"],
      iframe[src*="doubleclick"], iframe[src*="googlesyndication"],
      [data-ad-slot], .ad-container, .ad-banner, .sponsored-ad {{
        display: none !important; visibility: hidden !important; height: 0 !important;
      }}`;
    const injectCss = () => {{
      if (document.getElementById('fb-cosmetic')) return;
      const st = document.createElement('style');
      st.id = 'fb-cosmetic';
      st.textContent = css;
      (document.head || document.documentElement).appendChild(st);
    }};
    if (document.head || document.documentElement) injectCss();
    else window.addEventListener('DOMContentLoaded', injectCss, {{ once: true }});
  }}
}})();
"#
    )
}
