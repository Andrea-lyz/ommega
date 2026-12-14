import {createRoot} from 'react-dom/client';
import {GlassLayer} from './.glass/glass-layer';
import {GlassCard} from './.glass/glass-card';
import {getGlassEngine, MIRROR} from './.glass/engine';
import {mountEdition} from './editions.jsx';
import {installKit} from './kit.jsx';

const html = document.documentElement;
const low = matchMedia('(prefers-reduced-transparency: reduce)');
const motion = matchMedia('(prefers-reduced-motion: reduce)');
const scheme = matchMedia('(prefers-color-scheme: dark)');
const phone = matchMedia('(max-width:760px)');
export const night = () => html.dataset.theme === 'dark' || (html.dataset.theme !== 'light' && scheme.matches);

// Adapted from bilalgursen/liquid-glass GlassCard (MIT). Static data should read as paper;
// the narrower radial bend leaves the broad specular rim to moving controls.
const paperOptics = {
  bendMode: 'radial', frostMix: 1, frostEdge: 1, saturation: 1.15, refraction: 1, bendDepth: .7, bendCurve: 12,
  dispersion: 0, magnify: 0, light: 0, cursorLight: false, shadow: 0, borderAlpha: 0, outlineAlpha: 0,
  dark: {tintColor: '#1a1a1d', tint: .83, borderAlpha: 0, outlineAlpha: 0}
};
const dockOptics = {
  ...paperOptics,
  saturation: 1.08,
  bendDepth: .62,
  bendCurve: 8,
  light: .14,
  inner: .05,
  rim: .45,
  bevel: .48,
  dark: {tintColor: '#202023', tint: .87}
};
const reportOptics = {
  ...paperOptics, light: .21, bevel: .5, inner: .1, rim: .46,
  dark: {...paperOptics.dark, tintColor:'#24262e', tint:.81}
};
const pillOptics = {
  ...dockOptics,
  bendMode: 'edge',
  light: .78,
  bendCurve: 2.6,
  bevel: .78,
  inner: .55,
  rim: .9,
  refraction: 1.15,
  dark: {tintColor: '#535358', tint: .47}
};

export function installRenderer({choose, helpNote, onTheme, onEngine, backdrop}) {
  // Crossfading reflected rim colours requires a synchronous canvas readback.
  // Keep the reflection itself, but not the comparison pass on touch WebViews.
  if (choose && matchMedia('(pointer: coarse)').matches) MIRROR.fade = 0;
  let options;
  let kit;
  let dead = false;
  const planes = new Map();
  const updatePicker = choose && mountEdition(choose, helpNote);

  function clean() {
    for (const [box, root] of planes) {
      root.unmount();
      box.remove();
    }
    planes.clear();
  }

  function paint() {
    if (!options) return;
    const dark = night();
    const mode = options.mode;
    let full = false;
    if (mode === 'Full' && !low.matches && !dead) {
      try { full = !!getGlassEngine(); } catch { dead = true; }
    }
    const edition = options.edition;
    const off = !edition && (low.matches || mode === 'Classic');
    const engine = low.matches || mode === 'Solid' ? 'solid' : mode === 'Classic' ? 'classic' : full ? 'webgl2' : mode === 'Full' ? 'fallback' : 'css';
    if (edition) {
      const theme = document.getElementById('om-theme');
      if (theme && ['light','dark','auto'].includes(html.dataset.theme)) theme.value = html.dataset.theme;
      html.dataset.edition = engine === 'solid' ? 'solid' : 'liquid';
      updatePicker(edition, engine);
    }

    const flow = !!options.flow && !motion.matches;
    if (off) {
      delete html.dataset.omFinish;
      delete html.dataset.omNight;
      clean();
    } else {
      html.dataset.omFinish = engine;
      html.dataset.omNight = dark ? 'yes' : 'no';
      if (edition && full) {
        if (!kit) kit = installKit();
        kit.refresh();
      } else if (kit) {
        kit.destroy();
        kit = null;
      }
      if (edition) html.style.setProperty('--pr-accent','var(--ed-accent)');
      clean();
    }
    backdrop?.({dark, off, flow, hue:options.hue, edition});

    if (!off && full) {
      const selector = '.dashboard-grid > .status-panel,.dashboard-grid > .b-summary:not([hidden]),.dashboard-grid > #server-panel' + (phone.matches ? (edition ? ',.om-nav' : ',.om-nav,.om-nav-pill') : '');
      for (const host of document.querySelectorAll(selector)) {
        const nav = host.matches('.om-nav');
        const pill = host.matches('.om-nav-pill');
        if (edition && !nav && !pill) {
          const slot = document.createElement('div');
          slot.dataset.lg = 'card';
          slot.setAttribute('aria-hidden','true');
          host.prepend(slot);
          const root = createRoot(slot);
          planes.set(slot,root);
          const report = host.classList.contains('status-panel');
          root.render(<GlassCard className="pr-glass lg-pane" tint={report ? .54 : .81}
            blur={report ? 8 : 12} optics={report ? reportOptics : paperOptics}/>);
          continue;
        }
        const box = document.createElement('span');
        box.setAttribute('data-glass-host', '');
        box.setAttribute('aria-hidden', 'true');
        box.className = 'pr-glass';
        host.append(box);
        const root = createRoot(box);
        planes.set(box, root);
        const except = 'dialog,md-dialog,form,input,textarea,select,[role=dialog],#om-app-search-region,#apps-list,.om-nav,' + (nav || pill ? '.form-card' : '.dashboard-grid');
        root.render(
          <GlassLayer
            swell={false}
            live={flow && !nav && !pill}
            blur={nav ? 16 : pill ? 2 : 3}
            tint={nav ? (edition ? .83 : .9) : pill ? .34 : .85}
            except={except}
            optics={nav ? dockOptics : pill ? pillOptics : paperOptics}
          />
        );
      }
    }
    onEngine?.(engine);
  }

  let queued = 0;
  function schedule() {
    cancelAnimationFrame(queued);
    queued = requestAnimationFrame(paint);
  }

  const controller = new AbortController();
  const {signal} = controller;
  const themeChanged = () => { onTheme?.(night()); schedule(); };
  const theme = new MutationObserver(themeChanged);
  theme.observe(html,{attributes:true,attributeFilter:['data-theme']});
  scheme.addEventListener('change',themeChanged,{signal});
  for (const media of [motion,phone,low]) media.addEventListener('change',schedule,{signal});
  window.addEventListener('om-glass-lost', () => { dead=true; schedule(); }, {signal});
  const visibility = new MutationObserver(records => {
    if (records.some(r => (r.oldValue !== null) !== r.target.hidden)) schedule();
  });
  for (const el of document.querySelectorAll('#om-b-summary,#om-local-summary')) {
    visibility.observe(el,{attributes:true,attributeOldValue:true,attributeFilter:['hidden']});
  }
  window.addEventListener('pagehide',event=>{
    if (event.persisted) return;
    controller.abort(); theme.disconnect(); visibility.disconnect(); cancelAnimationFrame(queued);
    kit?.destroy(); clean();
  },{signal});
  return next => { options=next; schedule(); };
}
