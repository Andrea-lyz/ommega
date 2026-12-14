import {createRoot} from 'react-dom/client';
import * as RadioGroup from '@radix-ui/react-radio-group';
import {Blend, Check, CircleQuestionMark, ClockAlert, Cpu, History, Rows2, Search, ShieldCheck, ShieldEllipsis, ShieldQuestionMark, ShieldX} from 'lucide-react';
import {GlassLayer, GlassSwap} from './.glass/glass-layer';
import {GlassLens} from './.glass/glass-lens';
import {mountPanels} from './panels';
import {installKeyboardDock, installPageTransition} from './transition';

const sealOptics = {
  rim:.52, inner:.12, bevel:.52, light:.34, cursorLight:false,
  shadow:.18, shadowSoftness:.75, shadowOffset:.28, saturation:1.12
};

function mountEmblem(source) {
  // The WebUI replaces the SVG on each poll. Keep the glass outside that subtree.
  const slot = document.createElement('span');
  slot.className = 'ed-emblem';
  slot.setAttribute('aria-hidden','true');
  source.before(slot);
  const root = createRoot(slot);
  const icons = source.id === 'runtime-emblem' ? {ok:Cpu, unknown:CircleQuestionMark} : {
    ok:ShieldCheck, error:ShieldX, warn:ClockAlert, unknown:ShieldQuestionMark,
    muted:History
  };
  let lastIcon, optical;
  function render(enabled = optical) {
    const tone = Object.hasOwn(icons, source.dataset.tone) ? source.dataset.tone : 'unknown';
    const Icon = tone === 'muted' && document.body.dataset.omRelayMode === 'local' ? ShieldEllipsis : icons[tone];
    if (lastIcon === Icon && enabled === optical) return;
    lastIcon = Icon;
    optical = enabled;
    const glyph = <Icon key={tone} size={27} strokeWidth={1.85}/>;
    root.render(<span className="ed-seal" data-state={tone} data-glass-host={optical ? '' : undefined}>
      {optical && <GlassLayer material="tinted" tint={.82} swell={false} optics={sealOptics}/>}
      {optical ? <GlassSwap>{glyph}</GlassSwap> : glyph}
    </span>);
  }
  new MutationObserver(() => render()).observe(source,{attributes:true,attributeFilter:['data-tone']});
  return render;
}

function Picker({value, engine, choose}) {
  const optical = engine === 'webgl2' && value === 'liquid';
  const zh = document.documentElement.lang.startsWith('zh');
  const title = zh ? '界面风格' : 'Interface style';
  const hint = engine === 'fallback' ? (zh ? '此环境使用轻量玻璃' : 'Using lightweight glass') :
    value === 'liquid' && engine === 'solid' ? (zh ? '系统已减少透明度' : 'Reduced transparency') : '';
  // Radix defers arrow focus; keyup can run first inside the sandbox.
  const keys = event => {
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey ||
        !['ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(event.key)) return;
    event.preventDefault();
    event.stopPropagation();
    const next = (event.target.value || value) === 'solid' ? 'liquid' : 'solid';
    event.currentTarget.querySelector(`[value=${next}]`)?.focus({preventScroll:true});
    choose(next);
  };
  return <>
    <h2 id="edition-heading">{title}</h2>
    <RadioGroup.Root className="edition-choices" data-glass-host={optical ? '' : undefined} aria-labelledby="edition-heading" value={value} onValueChange={choose} onKeyDownCapture={keys}>
      {optical && <GlassLens value={value} orientation="horizontal"/>}
      {[['solid', zh ? '精简' : 'Solid', Rows2], ['liquid', zh ? '液态玻璃' : 'Liquid Glass', Blend]].map(([id, label, Icon]) => (
        <RadioGroup.Item key={id} value={id} className="edition-option">
          {id === value && <span aria-hidden="true" className="edition-highlight" data-glass-highlight=""/>}
          <Icon aria-hidden="true" size={18} />{label}<RadioGroup.Indicator><Check size={14} aria-hidden="true" /></RadioGroup.Indicator>
        </RadioGroup.Item>
      ))}
    </RadioGroup.Root>
    {hint && <p role="status">{hint}</p>}
  </>;
}

function Handset() {
  return <svg viewBox="0 0 48 68" width="44" height="62" fill="none" aria-hidden="true">
    <defs>
      <linearGradient id="case" x2=".86" y2="1"><stop stopColor="#9ca2ac"/><stop offset=".37" stopColor="#24272f"/><stop offset=".71" stopColor="#919aa5"/><stop offset="1" stopColor="#373a41"/></linearGradient>
      <linearGradient id="sky" x1=".82" y1=".06" x2=".18" y2=".95"><stop stopColor="#d4efff"/><stop offset=".47" stopColor="#71a1ec"/><stop offset="1" stopColor="#202674"/></linearGradient>
      <linearGradient id="silk" x1=".24" y1=".88" x2=".55" y2=".2"><stop stopColor="#f2f9ff"/><stop offset=".62" stopColor="#88cbeb"/><stop offset="1" stopColor="#3062ba"/></linearGradient>
      <clipPath id="display"><rect x="9.7" y="4.1" width="28.6" height="59.8" rx="5.3"/></clipPath>
    </defs>
    <rect x="6.5" y="2" width="35" height="64" rx="7.4" fill="url(#case)"/>
    <rect x="7.8" y="2.6" width="32.5" height="62.8" rx="6.5" fill="#181a24"/>
    <path d="M6.3 13v5m0 2v5M41.7 20v9" stroke="#7b818b" strokeLinecap="round"/>
    <g clipPath="url(#display)">
      <path fill="url(#sky)" d="M8 3h33v62H8z"/>
      <path fill="url(#silk)" d="M3 14c16 13 14 28 42 26V7C36 31 21 32 3 14"/>
      <path fill="url(#silk)" d="M6 53C17 27 35 41 42 15c5 38-28 23-30 54H6Z"/>
      <path d="M10 55c7-21 28-14 31-36" stroke="#f4ffff" opacity=".67" strokeWidth=".7"/>
    </g>
    <circle cx="24" cy="6.7" r="1.05" fill="#131628"/>
  </svg>;
}

function arrangeReadouts(summary) {
  const phone = document.createElement('span');
  phone.className = 'ed-handset';
  summary.querySelector('.b-summary-header').prepend(phone);
  createRoot(phone).render(<Handset/>);
  const latency = summary.querySelector('#om-b-latency');
  const readings = document.createElement('div');
  readings.className = 'readouts';
  summary.querySelector('.b-summary-header').after(readings);
  readings.append(latency, summary.querySelector('.battery-summary'));
  // Keep the original textContent on refresh, but typeset its value independently.
  function typeset() {
    if (latency.childElementCount) return;
    const parts = latency.textContent.match(/^(.+?) · (.+)$/);
    if (!parts) return;
    const [, label, value] = parts;
    const separator = document.createElement('span');
    separator.hidden = true;
    separator.textContent = ' · ';
    const caption = document.createElement('span');
    const number = document.createElement('strong');
    caption.textContent = label;
    number.textContent = value;
    latency.replaceChildren(caption, separator, number);
  }
  new MutationObserver(typeset).observe(latency, {childList: true});
  typeset();
}

export function mountEdition(choose, helpNote) {
  // GlassLayer samples DOM backgrounds, not a body pseudo-element.
  const field = document.createElement('div');
  field.className = 'edition-field';
  field.setAttribute('aria-hidden', 'true');
  document.body.prepend(field);
  document.querySelectorAll('#apps-list,form,dialog,md-dialog,[role=dialog],textarea,input,select,.form-card,.dashboard-grid,.content-columns,.om-content,#om-app-detail,#om-app-search-region').forEach(el => el.setAttribute('data-glass-skip',''));
  const brand = document.querySelector('.om-topbar .om-brand');
  brand.querySelector('small').prepend(brand.querySelector('.om-caption'), ' · ');
  const nav = document.querySelector('.om-nav');
  // The fixed dock is already composited above the page. Never blur it again
  // inside a card's snapshot or feed it back into its own lens.
  nav.setAttribute('data-glass-skip','');
  // Both shells route dock changes through this when present (see modern.js, app.js).
  window.ommegaPageTransition = installPageTransition(nav);
  installKeyboardDock(nav);
  let active = nav.dataset.active;
  document.documentElement.dataset.omTab = active;
  let pageMoved = false;
  document.addEventListener('scroll', event => {
    if (event.target === document.body || event.target === document) pageMoved = true;
  }, {capture:true, passive:true});
  new MutationObserver(() => {
    if (active === nav.dataset.active) return;
    active = nav.dataset.active;
    document.documentElement.dataset.omTab = active;
    // Even setting zero on an unscrolled list synchronously lays out the new tab.
    if (!pageMoved) return;
    pageMoved = false;
    document.body.scrollTop = 0;
    document.scrollingElement.scrollTop = 0;
  }).observe(nav, {attributes:true, attributeFilter:['data-active']});
  const settings = document.querySelector('#om-settings, #settings-view');
  mountPanels(settings, helpNote);
  const slot = document.createElement('section');
  slot.className = 'edition-picker';
  settings.querySelector('.content-columns').before(slot);
  const root = createRoot(slot);
  const search = document.querySelector('.om-app-search-control');
  if (search) {
    const icon = document.createElement('span');
    icon.className = 'edition-search';
    icon.setAttribute('aria-hidden', 'true');
    search.append(icon);
    createRoot(icon).render(<Search size={18} />);
    const list = document.getElementById('apps-list');
    if (list && CSS.supports('contain-intrinsic-block-size','auto 7rem')) {
      // Android's initial IME focus pass forces layout even for skipped rows.
      // Keep a buffer below the viewport, then release the tail before paint.
      search.addEventListener('focus', event => {
        const field = event.target;
        if (field.id !== 'om-app-search' || field.value || !matchMedia('(pointer: coarse)').matches) return;
        const limit = innerHeight * 1.6;
        for (const row of list.children) {
          if (!row.classList.contains('card-box') || row.getBoundingClientRect().top < limit) continue;
          row.setAttribute('data-om-tail','');
          const stop = new AbortController();
          const release = () => {
            row.removeAttribute('data-om-tail');
            stop.abort();
          };
          const frame = requestAnimationFrame(release);
          const resume = () => { cancelAnimationFrame(frame); release(); };
          for (const type of ['blur','beforeinput','keydown']) field.addEventListener(type,resume,{signal:stop.signal});
          window.addEventListener('pagehide',resume,{signal:stop.signal});
          break;
        }
      },true);
    }
  }
  const summary = document.querySelector('#om-b-summary');
  if (summary) arrangeReadouts(summary);
  const status = document.querySelector('.dashboard-grid > .status-panel');
  const updateEmblem = mountEmblem(status.querySelector('.status-emblem'));
  const badge = status.querySelector('.status-head .badge');
  const title = status.querySelector('.status-body h2');
  const copy = title.parentElement;
  // In local mode the badge is an age, not a verdict. Reuse both live nodes.
  function arrangeVerdict() {
    const local = summary && document.body.dataset.omRelayMode === 'local';
    const primary = local ? title : badge;
    if (primary.parentElement !== copy) {
      primary.replaceWith(local ? badge : title);
      copy.prepend(primary);
    }
    updateEmblem();
  }
  if (summary) new MutationObserver(arrangeVerdict).observe(document.body,{attributes:true,attributeFilter:['data-om-relay-mode']});
  arrangeVerdict();
  const path = status.parentElement.querySelector('.wide-card');
  if (path) (summary ? document.querySelector('#om-local-summary') : document.querySelector('#server-panel')).after(path);
  return (value, engine) => {
    updateEmblem(value === 'liquid' && engine === 'webgl2');
    root.render(<Picker {...{value, engine, choose}} />);
  };
}
