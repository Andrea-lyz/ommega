/*OM_START*/
(() => {
  const parseName = () => {
    try { return JSON.parse(window.name || '{}'); } catch { return {}; }
  };
  const named = parseName();
  const injected = window.previewStart && typeof window.previewStart === 'object' ? window.previewStart : {};
  const start = {scenario: 'remote', night: false, language: 'zh-CN', ...injected};
  if (['zh-CN', 'en', 'auto'].includes(named.language)) start.language = named.language;
  const initialTheme = ['auto', 'light', 'dark'].includes(named.theme) ? named.theme : (start.night ? 'dark' : 'light');
  // Apply the static edition in <head>, including on a language-triggered iframe reload.
  if (start.edition === 'solid' || start.edition === 'liquid') {
    const html = document.documentElement;
    const opaque = start.edition === 'solid' || matchMedia('(prefers-reduced-transparency: reduce)').matches;
    const night = initialTheme === 'dark' || (initialTheme === 'auto' && matchMedia('(prefers-color-scheme: dark)').matches);
    html.dataset.edition = opaque ? 'solid' : 'liquid';
    html.dataset.omFinish = opaque ? 'solid' : 'fallback';
    html.dataset.omNight = night ? 'yes' : 'no';
    html.style.setProperty('--pr-accent','var(--ed-accent)');
  }
  window.previewOptions = start;

  const state = {
    'ommega.ui.language': start.language,
    'ommega.ui.theme': initialTheme
  };
  const persist = () => {
    try {
      window.name = JSON.stringify({
        language: state['ommega.ui.language'],
        theme: state['ommega.ui.theme']
      });
    } catch {}
  };
  const storage = {
    getItem: key => Object.hasOwn(state, key) ? state[key] : null,
    setItem(key, value) {
      const text = String(value);
      if (key === 'ommega.ui.language' && !['zh-CN', 'en', 'auto'].includes(text)) return;
      if (key === 'ommega.ui.theme' && !['auto', 'light', 'dark'].includes(text)) return;
      state[key] = text;
      if (key === 'ommega.ui.language' || key === 'ommega.ui.theme') persist();
    },
    removeItem: key => delete state[key],
    clear: () => Object.keys(state).forEach(key => delete state[key])
  };
  try {
    Object.defineProperty(window, 'localStorage', {value: storage, configurable: true});
  } catch {}

  window.__OM_B_STATUS__ = {
    status: 'ok',
    get server_time_ms() { return Date.now(); },
    online_b_devices: [{
      device_id: 'dedicated-b',
      battery_percent: 76,
      battery_charging: true,
      get battery_updated_at_ms() { return Date.now(); }
    }]
  };

  const assets = window.__WEBUI_ASSETS__ || {};
  window.fetch = async input => {
    const raw = typeof input === 'string' ? input : input?.url || input?.href || '';
    const url = new URL(raw, 'https://preview.invalid/');
    const path = decodeURIComponent(url.pathname.slice(1));
    if (Object.hasOwn(assets, path)) {
      return new Response(assets[path], {
        headers: {'Content-Type': path.endsWith('.xml') ? 'application/xml' : 'application/json'}
      });
    }
    return new Response('', {status: 404});
  };
  window.open = () => null;
  document.addEventListener('click', event => {
    const link = event.target.closest?.('a[href]');
    if (link && !link.getAttribute('href').startsWith('#')) event.preventDefault();
  }, true);
  document.addEventListener('submit', event => event.preventDefault(), true);

  window.previewSummary = raw => {
    const local = start.scenario === 'local';
    const profile = {
      profile: {
        properties: {
          'ro.product.brand': 'Ommega',
          'ro.product.manufacturer': 'Studio',
          'ro.product.model': 'Orbit 12',
          'ro.product.name': 'orbit_demo',
          'ro.product.device': 'orbit',
          'ro.soc.model': 'Demo 8'
        }
      },
      last_b_latency_ms: 24
    };
    const mode = local
      ? 'remote: false\nurl: none\n'
      : 'remote: true\nurl: https://relay.example.invalid\ndevice_id: dedicated-b\n';
    const prefix = `[MODE]\n${mode}[ACTIVITY]\n${new Date().toISOString().slice(0, 19)}\n`;
    const completed = raw.replace(/\[PROFILE\]\n[^\n]*/, () => `[PROFILE]\n${JSON.stringify(profile)}`)
      .replace(/\n\[TARGET\]\n/, () => '\n[KEYBOX_TEE]\n\n[KEYBOX_STRONGBOX]\n\n[REMOTE]\n\n[TARGET]\n');
    return prefix + completed;
  };
})();
