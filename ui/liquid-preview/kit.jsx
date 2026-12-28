import {useLayoutEffect, useRef, useState} from 'react';
import {createRoot} from 'react-dom/client';
import {createPortal} from 'react-dom';
import {ArrowDownWideNarrow, Check, CircleCheck, Ellipsis, Grid2X2, Layers, Link2, Moon, Plus, RefreshCw, Search, Settings, SlidersHorizontal, Sun, Wrench} from 'lucide-react';
import {GlassButton} from './.glass/glass-button';
import {GlassButtonGroup, GlassButtonGroupItem, GlassButtonGroupSeparator} from './.glass/glass-button-group';
import {GlassTabs} from './.glass/glass-tabs';
import {GlassMenu, GlassMenuTrigger, GlassMenuContent, GlassMenuItem, GlassMenuSeparator} from './.glass/glass-menu';
import {GlassInput} from './.glass/glass-input';
import {GlassSearch} from './.glass/glass-search';
import {GlassSelect} from './.glass/glass-select';
import {GlassLayer} from './.glass/glass-layer';
import {Checkbox} from './.glass/controls/Checkbox';
import {Switch} from './.glass/controls/Switch';
import {getGlassRuntime} from './.glass/controls/glass/runtime';

const one = (q, root = document) => root.querySelector(q);
const many = (q, root = document) => [...root.querySelectorAll(q)];
const text = (zh, en) => document.documentElement.lang.startsWith('zh') ? zh : en;
const nameOf = el => el.getAttribute('aria-label') || el.title || el.textContent.trim();
const copyOf = el => el.querySelector('strong')?.textContent.trim() || nameOf(el);
const isDark = () => document.documentElement.dataset.omNight === 'yes';

// The demo's large shadow also grows the canvas well outside a phone viewport.
const fieldOptics = {
  shadow:.48, shadowSoftness:.95, shadowOffset:.46, rim:.48, inner:.13,
  saturation:1.18, outlineAlpha:.09, dark:{tintColor:'#292b32',tint:.83}
};

function Toolbar({source}) {
  const [theme, refresh] = many('button', source);
  const themeName = isDark() ? text('切换浅色主题','Switch to light theme') : text('切换深色主题','Switch to dark theme');
  return <GlassButtonGroup material="clear" tint={.76} className="lg-tools" aria-label={text('页面操作','Page actions')}>
    <GlassButtonGroupItem data-kit-action="theme" aria-label={themeName} title={themeName} onClick={() => theme.click()}>
      {isDark() ? <Sun size={19}/> : <Moon size={19}/>}
    </GlassButtonGroupItem>
    <GlassButtonGroupSeparator/>
    <GlassButtonGroupItem data-kit-action="refresh" aria-label={nameOf(refresh)} title={nameOf(refresh)} disabled={refresh.disabled} aria-busy={refresh.getAttribute('aria-busy')} onClick={() => refresh.click()}>
      <RefreshCw size={18}/>
    </GlassButtonGroupItem>
  </GlassButtonGroup>;
}

function Tabs({nav}) {
  const actions = many(':scope > button', nav);
  const items = actions.map(action => {
    const value = action.dataset.omView || action.dataset.view;
    const Icon = {overview:Grid2X2,apps:Layers,connection:Link2,settings:Settings}[value];
    return {value, icon:<Icon strokeWidth={1.8} size={21}/>, label:<span data-kit-page={value}>{action.textContent.trim()}</span>, 'aria-label':action.textContent.trim()};
  });
  const current = items[Math.max(0, actions.findIndex(a => a.getAttribute('aria-current') === 'page'))].value;
  // The lens sets off with the tap; the shell swaps views later (transition.js).
  const [chosen, choose] = useState(null);
  useLayoutEffect(() => {
    if (chosen === null) return;
    if (chosen === current) { choose(null); return; }
    // A route the shell refused must not leave the lens on the wrong tab.
    const timer = setTimeout(() => choose(null), 1500);
    return () => clearTimeout(timer);
  }, [chosen, current]);
  // Back can undo a tap before its page ever became current.
  useLayoutEffect(() => {
    const reset = () => choose(null);
    nav.addEventListener('om-page-return', reset);
    return () => nav.removeEventListener('om-page-return', reset);
  }, [nav]);
  const orientation = matchMedia('(max-width:760px)').matches ? 'horizontal' : 'vertical';
  return <GlassTabs className="lg-tabs" orientation={orientation} size="lg" highlightClassName="lg-current" aria-label={nav.getAttribute('aria-label') || text('主导航','Main navigation')}
    value={chosen ?? current} options={items} onValueChange={next => {
      const action = actions[items.findIndex(item => item.value === next)];
      if (!action) return;
      choose(next);
      action.click();
    }}/>;
}

const dockSignature = nav => matchMedia('(max-width:760px)').matches + '|' + nav.getAttribute('aria-label') + '|' +
  many(':scope > button', nav).map(a => `${a.getAttribute('aria-current')}:${a.textContent.trim()}`).join('|');

function Actions({source}) {
  const popup = one('#menu-options',source);
  const commands = many('.om-app-menu-item > [id], md-menu-item[id]',popup)
    .filter(el => !el.hidden && !el.closest('.om-app-menu-item[hidden]'));
  const firstSort = commands.find(el => el.dataset.omSort);
  return <GlassMenu>
    <GlassMenuTrigger className="lg-more" aria-label={nameOf(one('#menu-button',source))}><Ellipsis size={20}/></GlassMenuTrigger>
    <GlassMenuContent className="lg-menu" align="end" sideOffset={7} collisionPadding={12}>
      {commands.flatMap(action => {
        const label = one('[slot=headline]',action)?.textContent || action.getAttribute('aria-label') || action.textContent.trim();
        const selected = action.hasAttribute('data-om-selected') || action.getAttribute('aria-checked') === 'true';
        const Icon = action.id === 'refresh' ? RefreshCw : action.id === 'add-system-app' ? Plus : action.dataset.omSort ? ArrowDownWideNarrow : Check;
        const item = <GlassMenuItem key={action.id} value={action.id} label={label} data-kit-command={action.id}
          disabled={action.disabled} title={action.title} aria-label={selected ? `${label} · ${text('已选择','Selected')}` : label}
          onSelect={() => { action.click(); }}>
          <Icon size={17}/><span>{label}</span>{selected && <Check aria-hidden="true" size={16}/>}
        </GlassMenuItem>;
        return action === firstSort ? [<GlassMenuSeparator key="sort-divider"/>, item] : [item];
      })}
    </GlassMenuContent>
  </GlassMenu>;
}

function AppFilter({source, clear}) {
  const wrap = useRef(null);
  useLayoutEffect(() => { one('button[data-glass-drop]',wrap.current).id = 'om-app-search-clear'; }, []);
  // The production editor retains its IME guard, list index, empty state and search term.
  const forward = value => {
    source.value = value;
    source.dispatchEvent(new Event('input', {bubbles:true}));
  };
  return <div ref={wrap}>
    <GlassInput id="om-app-search" inputMode="text" type="text" autoComplete="off" enterKeyHint="search"
      aria-label={source.placeholder} aria-controls="apps-list" placeholder={source.placeholder} start={<Search size={19} strokeWidth={1.9}/>}
      defaultValue={source.value} clearLabel={nameOf(clear)} size="lg" className="lg-field w-full" tint={.78} optics={fieldOptics} blur={10}
      onValueChange={forward} onCompositionStart={() => source.dispatchEvent(new Event('compositionstart'))}
      onCompositionEnd={e => { source.value = e.currentTarget.value; source.dispatchEvent(new Event('compositionend')); }}
      onBlur={() => source.dispatchEvent(new Event('blur'))}/>
  </div>;
}

// Only visible, real settings rows populate the layers; never index any input values.
function FindSettings({settings}) {
  const [serial, reset] = useState(0);
  const root = useRef(null);
  const layers = many('.content-columns .settings-group', settings).flatMap((group, i) => {
    const heading = one('.group-heading,h2,h3',group);
    const rows = many('button.action-row',group).filter(b => !b.closest('dialog,[hidden],[data-lg]') && b.getClientRects().length);
    if (!rows.length) return [];
    const Icon = [SlidersHorizontal, CircleCheck, Link2, Wrench, Layers][i % 5];
    return [{value:`g${i}`, label:heading?.textContent.trim() || copyOf(rows[0]), icon:<Icon size={18}/>,
      items:rows.map((row,j) => ({value:`${i}.${j}`, label:copyOf(row), description:one('small',row)?.textContent,
        keywords:[one('small',row)?.textContent || ''], disabled:row.disabled, row}))}];
  });
  const title = text('搜索设置','Search settings');
  return <div ref={root} onBlur={e => {
    if (e.currentTarget.contains(e.relatedTarget)) return;
    requestAnimationFrame(() => { if (root.current && !root.current.contains(document.activeElement)) reset(i=>i+1); });
  }}>
    <GlassSearch key={serial} layers={layers} layersAfter={900} label={title} placeholder={title} className="lg-find" limit={7} optics={fieldOptics} tint={.83} blur={13}
      empty={text('未找到匹配的设置','No matching settings')}
      onAction={item => {
        item.row.focus({preventScroll:true});
        item.row.click();
        reset(i=>i+1);
      }}/>
  </div>;
}

function PickerField({source, hadFocus}) {
  useLayoutEffect(() => {
    const dialog = source.closest('dialog[open]');
    if (!hadFocus || !dialog || (document.activeElement !== source && document.activeElement !== document.body)) return;
    dialog.querySelector(`[data-lg="${source.id}"] :is([role=combobox],[role=radio][aria-checked=true])`)?.focus({preventScroll:true});
  }, [source, hadFocus]);
  const options = Array.from(source.options, o => ({value:o.value,label:o.label,disabled:o.disabled}));
  const label = source.parentElement.firstChild.textContent.trim();
  const choose = value => {
    if (value == null || value === source.value) return;
    source.value = value;
    source.dispatchEvent(new Event('change',{bubbles:true}));
  };
  return source.id === 'om-language' ?
    <GlassSelect className="lg-language" label={label} options={options} value={source.value} onValueChange={choose}/> :
    <div className="lg-theme"><span>{label}</span><GlassTabs className="lg-choices" aria-label={label} options={options} highlightClassName="lg-current" value={source.value} onValueChange={choose}/></div>;
}

function Toggle({input, line}) {
  const wrap = useRef(null);
  const [version, retry] = useState(0);
  const label = input.getAttribute('aria-label') || one('strong',line)?.textContent.trim() || input.labels?.[0]?.textContent.trim() || input.title;
  useLayoutEffect(() => { one('[role=switch]',wrap.current)?.setAttribute('aria-label',label); }, [label, version]);
  return <span ref={wrap} data-kit-switch={input.id || 'inline'}>
    <Switch key={version} label="" theme={isDark()?'dark':'light'} color="#32BD62" checked={input.checked} disabled={input.disabled} onChange={next => {
      if (!input.disabled && next !== input.checked) input.click();
      // If a native guard rejected the change, discard the optimistic knob state.
      if (next !== input.checked) retry(v => v + 1);
    }}/>
  </span>;
}

function island(parent, kind, render, {before, replace, cleanup, reuse = false, signature} = {}) {
  let rendered;
  const slot = reuse ? parent : document.createElement('div');
  slot.dataset.lg = kind;
  if (!reuse) parent.insertBefore(slot, before || null);
  const root = createRoot(slot);
  replace?.setAttribute('data-lg-native','');
  if (kind === 'dock') {
    parent.setAttribute('data-lg-dock','');
    slot.addEventListener('pointerdown', e => e.stopPropagation());
  }
  return {
    slot,
    update() {
      // React 19 rewrites each controlled radio's name on every update; skip
      // renders that cannot change what an island shows.
      const next = signature?.();
      if (next !== undefined && next === rendered) return;
      rendered = next;
      root.render(render());
    },
    destroy() {
      const focused = slot.contains(document.activeElement);
      root.unmount();
      replace?.removeAttribute('data-lg-native');
      if (kind === 'dock') parent.removeAttribute('data-lg-dock');
      if (reuse) delete slot.dataset.lg; else slot.remove();
      cleanup?.(focused);
    }
  };
}

function filterIsland(region) {
  const source = one('#om-app-search',region);
  const clear = one('#om-app-search-clear',region);
  source.id = 'lg-native-search';
  clear.id = 'lg-native-clear';
  region.dataset.lgFilter = '';
  return island(region,'filter', () => <AppFilter {...{source,clear}}/>, {cleanup(focused) {
    delete region.dataset.lgFilter;
    source.id = 'om-app-search';
    clear.id = 'om-app-search-clear';
    if (focused) source.focus({preventScroll:true});
  }});
}

function radioIsland(input) {
  const face = input.nextElementSibling;
  const row = input.closest('label') || input;
  const nativePress = () => !input.disabled && row.matches(':active');
  return island(face, 'radio', () => {
    const theme = isDark() ? 'dark' : 'light';
    if (face.dataset.theme !== theme) face.dataset.theme = theme;
    return <Checkbox shape="circle" label="" checked={input.checked} disabled={input.disabled} nativePress={nativePress}/>;
  }, {reuse:true, cleanup() { delete face.dataset.theme; }});
}

function toggleIsland(input) {
  const original = input.closest('.switch') || input;
  const label = input.closest('label');
  const line = label || original.closest('.toggle-row,.policy-row,.om-app-policy-row,.toggle') || original.parentElement;
  let parent = original.parentElement;
  if (label) {
    parent = document.createElement('div');
    parent.className = 'lg-toggle-line';
    label.before(parent);
    parent.append(label);
  }
  return island(parent,'toggle',() => <Toggle {...{input,line}}/>,{replace:original,cleanup(){
    if (label && label.parentElement === parent) parent.replaceWith(label);
  }});
}

// Keep the real button and its children, including submit semantics and focus. Native
// busy/confirmation labels can replace textContent, which also detaches our canvas.
function NativeFace({host, children}) {
  useLayoutEffect(() => {
    const canvas = one(':scope > canvas',host);
    const restore = () => { if (canvas && !canvas.parentNode) host.append(canvas); };
    const observer = new MutationObserver(restore);
    observer.observe(host,{childList:true});
    return () => { observer.disconnect(); restore(); };
  },[host]);
  return createPortal(children,host);
}

function actionIsland(button) {
  const row = button.matches('.action-row,.om-action');
  const host = row && one(':scope > .row-icon',button) || button;
  const root = createRoot(document.createDocumentFragment());
  host.dataset.glassHost = '';
  host.dataset.kitButton = row ? (host === button ? 'row' : 'icon') : 'action';
  return {
    slot:host,
    update() {
      const quiet = matchMedia('(prefers-reduced-motion:reduce)').matches;
      const filled = button.matches('.primary-button,.om-button:not(.secondary),[data-armed=true],.selected,.active,#om-diag-clear');
      const material = filled || row ? 'tinted' : 'clear';
      const tint = isDark() ? .9 : .78;
      if (row || quiet) {
        root.render(<NativeFace host={host}><GlassLayer trigger="button" material={material} tint={tint} swell={!quiet && !button.disabled} pull={false}/></NativeFace>);
      } else {
        root.render(<GlassButton asChild size="lg" material={material} tint={tint} pull><NativeFace host={host}/></GlassButton>);
      }
    },
    destroy() {
      root.unmount();
      delete host.dataset.glassHost;
      delete host.dataset.kitButton;
    }
  };
}

export function installKit() {
  const instances = new Map();
  const abort = new AbortController();
  const nav = one('.om-nav');
  const tools = one('.om-top-actions');
  const settings = one('#om-settings,#settings-view');
  const menu = one('#om-app-operations > .menu');
  const filter = one('.om-app-search-control');
  let queued = 0, later = 0;
  let toggleLoad, togglesReady = false;
  function schedule() {
    if (abort.signal.aborted) return;
    if (!queued) queued = requestAnimationFrame(update);
  }
  function update() {
    queued = 0;
    const live = new Set();
    function use(key, create) {
      live.add(key);
      if (instances.has(key) && !instances.get(key).slot.isConnected) {
        instances.get(key).destroy();
        instances.delete(key);
      }
      if (!instances.has(key)) instances.set(key,create());
      instances.get(key).update();
    }
    use(nav, () => island(nav,'dock',() => <Tabs nav={nav}/>,{signature:() => dockSignature(nav)}));
    // Mounting the incoming page's controls (React roots and canvases) waits
    // for the page transition; the dock itself keeps up with the route.
    const moving = (Number(globalThis.ommegaMotionUntil) || 0) - performance.now();
    if (moving > 0) {
      clearTimeout(later);
      later = setTimeout(schedule, moving);
      return;
    }
    use(tools, () => island(tools.parentElement,'tools',() => <Toolbar source={tools}/>,{replace:tools}));
    if (menu) use(menu,() => island(menu.parentElement,'menu',() => <Actions source={menu}/>,{replace:menu}));
    // Production swaps the parsed input for a fresh WebView editor on first entry.
    if (filter && (instances.has(filter) || document.body.dataset.omView === 'apps')) use(filter,()=>filterIsland(filter));
    // The settings search is mounted once, while Settings is still away, and
    // kept: entering the page shows it in place instead of mounting it after
    // the transition and pushing the page down. It re-reads the rows only
    // while they can be seen.
    if (!settings.hidden || !instances.has(settings)) use(settings, () => island(settings,'find',() => <FindSettings settings={settings}/>,{before:one('.edition-picker',settings)}));
    else live.add(settings);
    for (const source of many('dialog[open] :is(#om-theme,#om-language)')) {
      const label = source.parentElement;
      const hadFocus = source === document.activeElement;
      use(source,() => island(label.parentElement,source.id,() => <PickerField source={source} hadFocus={hadFocus}/>,{before:label,replace:label}));
    }
    const done = one('dialog[open] #om-appearance-done,dialog[open] #appearance-close');
    if (done) use(done,() => island(done.parentElement,'done',() => <GlassButton className="lg-done" size="lg" material="tinted" onClick={()=>done.click()}>{nameOf(done)}</GlassButton>,{replace:done}));
    const buttons = many('.om-view:not([hidden]) button, #om-app-detail button, dialog[open] button, md-dialog[open] button');
    for (const modal of many('md-dialog[open]')) {
      const close = modal.shadowRoot?.querySelector('.om-sheet-close');
      if (close) buttons.push(close);
    }
    const visibleButtons = buttons.filter(button => {
      if (button.closest('[hidden], [data-lg], [data-lg-native], [data-glass-popup], .edition-picker, .om-nav, .om-top-actions, #om-app-search-region, #apps-list, dialog:not([open]), md-dialog:not([open])')) return false;
      return !button.matches('[role=switch],[role=radio],[role=tab]') && button.getClientRects().length;
    });
    for (const button of visibleButtons) use(button, () => actionIsland(button));
    const controls = many('#ommega-global-scope-enabled, #om-app-detail :is(.policy-row,.om-app-policy-row) input[type=checkbox], #om-app-detail .policy-row .switch > input[type=radio], #om-keybox-source-dialog[open] .switch > input[type=radio], .toggle-row>.switch>input[type=checkbox], #om-diag-master, dialog[open] .ommega-capability-switch');
    for (const input of controls) {
      if (input.type === 'radio' && !input.nextElementSibling?.matches('span')) continue;
      if (input.closest('[data-lg],#apps-list,dialog:not([open]),[hidden]')) continue;
      if (!instances.has(input) && !(input.closest('.switch') || input).getClientRects().length) continue;
      // Both controls use the shared renderer. Don't hide the real input if that context is unavailable.
      if (!togglesReady) {
        toggleLoad ??= getGlassRuntime().then(() => { togglesReady = true; schedule(); }, () => {});
        continue;
      }
      use(input, () => input.type === 'radio' ? radioIsland(input) : toggleIsland(input));
    }
    for (const [key,instance] of instances) {
      if (live.has(key)) continue;
      // Settings rows are static. Their IntersectionObservers already suspend
      // hidden canvases; keep the roots instead of remounting every visit.
      const slot = instance.slot;
      if (settings.hidden && slot.isConnected && slot.dataset.kitButton === 'icon' &&
          settings.contains(key) && key.contains(slot) && !key.closest('dialog,md-dialog,[role=dialog]')) continue;
      instance.destroy();
      instances.delete(key);
    }
  }
  const observer = new MutationObserver(records => {
    const hasButton = n => n instanceof Element && (n.matches('button') || !!n.querySelector('button'));
    if (records.some(r => {
      if (!(r.target instanceof Element) || r.target.closest('[data-lg],[data-glass-popup],#apps-list')) return false;
      if (r.type === 'attributes' || r.target.closest('#om-app-detail,#om-global-scope-slot,#menu-options,.om-top-actions')) return true;
      return [...r.addedNodes,...r.removedNodes].some(n => n instanceof Element &&
        (n.matches('.policy-row,.om-app-policy-row,.toggle-row,#ommega-global-scope,button') || hasButton(n)));
    })) schedule();
  });
  observer.observe(document.body, {subtree:true, childList:true, attributes:true,
    attributeFilter:['data-active','aria-current','data-om-view','data-om-app-detail','open','hidden','disabled','aria-busy','aria-label','aria-checked','checked','data-om-selected','data-armed']});
  for (const name of ['change','opened','ommega-apps-rendered']) document.addEventListener(name,schedule,{capture:true,signal:abort.signal});
  schedule();
  return {refresh:schedule, destroy(){
    observer.disconnect(); abort.abort(); cancelAnimationFrame(queued); clearTimeout(later);
    for (const instance of instances.values()) instance.destroy();
    instances.clear();
  }};
}
