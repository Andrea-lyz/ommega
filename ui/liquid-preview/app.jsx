import {useEffect, useLayoutEffect, useRef, useState} from 'react';
import {createRoot} from 'react-dom/client';
import {ShieldCheck, Moon, Sun, RotateCcw, Check, X, SlidersHorizontal, Columns2, PanelTop, Blend, Rows2} from 'lucide-react';
import {GlassLens} from './.glass/glass-lens';
import {palettes} from './art';

const query = new URLSearchParams(location.search);
const initial = {
  side: query.get('side') === 'b' ? 'b' : 'a',
  scenario: query.get('scenario') === 'local' ? 'local' : 'remote',
  mode: ['Classic', 'Lite'].includes(query.get('mode')) ? query.get('mode') : 'Full'
};

const modules = [['a', 'A 端'], ['b', 'B 端']];
const scenarios = [['remote', '中继'], ['local', '本机']];
const modes = ['Classic', 'Lite', 'Full'];

function Segments({items, value, set, label}) {
  return (
    <div className="segments" role="group" aria-label={label}>
      {items.map(([id, name]) => (
        <button type="button" key={String(id)} aria-pressed={value === id} onClick={() => set(id)}>{name}</button>
      ))}
    </div>
  );
}

function ModeSwitch({mode, setMode}) {
  function select(event, index) {
    const keys = {
      Home: 0,
      End: 2,
      ArrowLeft: (index + 2) % 3,
      ArrowRight: (index + 1) % 3,
      ArrowUp: (index + 2) % 3,
      ArrowDown: (index + 1) % 3
    };
    if (!Object.hasOwn(keys, event.key)) return;
    event.preventDefault();
    const next = keys[event.key];
    event.currentTarget.parentElement.querySelectorAll('[role=radio]')[next].focus();
    setMode(modes[next]);
  }
  return (
    <div className="modes" role="radiogroup" aria-label="效果版本" data-glass-host="">
      <GlassLens value={mode} orientation="horizontal" />
      {modes.map((item, i) => (
        <button
          type="button"
          key={item}
          aria-checked={item === mode}
          tabIndex={item === mode ? 0 : -1}
          role="radio"
          onKeyDown={e => select(e, i)}
          onClick={() => setMode(item)}
        >
          {item === mode && <span className="selection" aria-hidden="true" data-glass-highlight="" />}
          <span className="option-label">{item}</span>
        </button>
      ))}
    </div>
  );
}

function Sheet({close, children}) {
  const dialog = useRef(null);
  useLayoutEffect(() => {
    const el = dialog.current;
    el.showModal();
    return () => el.close();
  }, []);
  return (
    <dialog
      className="sheet"
      ref={dialog}
      aria-labelledby="preferences"
      onCancel={close}
      onClick={e => {
        if (e.target === dialog.current) close();
      }}
    >
      <div className="sheet-content">
        <header className="sheet-head">
          <h2 id="preferences">预览选项</h2>
          <button type="button" className="icon-btn" aria-label="关闭" onClick={close}><X size={19} /></button>
        </header>
        {children}
      </div>
    </dialog>
  );
}

function Options({side, scenario, setScenario, mode, setMode, night, setNight, hue, setHue, flow, setFlow, label, reset}) {
  return (
    <div className="controls">
      <ModeSwitch {...{mode, setMode}} />
      <p className="engine" aria-live="polite">{label}</p>
      {side === 'a' && (
        <div className="control-line">
          <span>模拟场景</span>
          <Segments label="模拟场景" items={scenarios} value={scenario} set={setScenario} />
        </div>
      )}
      <div className="control-line">
        <span>外观</span>
        <Segments label="外观" items={[[false, '浅色'], [true, '深色']]} value={night} set={setNight} />
      </div>
      {mode !== 'Classic' && (
        <>
          <div className="control-line">
            <span>强调色</span>
            <div className="swatches">
              {palettes.map((choice, i) => (
                <button type="button" key={choice.name} aria-label={choice.name} title={choice.name} aria-pressed={i === hue} onClick={() => setHue(i)}>
                  <span style={{backgroundColor: choice.dot}}>{i === hue && <Check size={15} strokeWidth={2.6} />}</span>
                </button>
              ))}
            </div>
          </div>
          <div className="control-line">
            <span>动态光影</span>
            <button className="switch" type="button" role="switch" aria-checked={flow} aria-label="动态光影" onClick={() => setFlow(!flow)}><span /></button>
          </div>
        </>
      )}
      <button type="button" className="reset" onClick={reset}><RotateCcw size={15} />重置预览</button>
      <p className="note">只用模拟数据，不连接设备。切换模块或场景会重置页面。</p>
    </div>
  );
}

function Screen({side, scenario, mode, night, setNight, setEngine, edition, choose, hue = 0, flow = false, serial = 0}) {
  const frame = useRef(null);
  const ready = useRef(false);
  const latest = useRef(null);
  latest.current = {settings: {mode, hue, night, flow, edition}, choose};
  const send = () => frame.current?.contentWindow?.postMessage({kind: 'om-preview-style', ...latest.current.settings}, '*');

  useLayoutEffect(() => {
    if (ready.current) send();
  }, [mode, hue, night, flow, edition]);

  useEffect(() => {
    const element = frame.current;
    ready.current = false;
    setEngine('pending');
    const receiver = event => {
      if (event.source !== element.contentWindow || !event.data) return;
      const message = event.data;
      if (message.kind === 'om-preview-ready') {
        ready.current = true;
        send();
      }
      if (message.kind === 'om-preview-theme' && typeof message.night === 'boolean') setNight(message.night);
      if (message.kind === 'om-preview-engine' && ['webgl2', 'css', 'solid', 'fallback', 'classic'].includes(message.engine)) setEngine(message.engine);
      if (message.kind === 'om-preview-choose' && ['solid', 'liquid'].includes(message.edition)) latest.current.choose?.(message.edition);
    };
    window.addEventListener('message', receiver);
    const {night, edition} = latest.current.settings;
    const start = {scenario, night, edition, language: 'zh-CN'};
    const startJSON = JSON.stringify(start).replaceAll('<', String.raw`\u003c`);
    const original = window.__PREVIEW_PAGES[side];
    const documentSource = original.replace('/*OM_START*/', () => `window.previewStart=${startJSON};`);
    if (documentSource === original) throw Error('Preview start placeholder missing');
    element.name = JSON.stringify(start);
    element.srcdoc = documentSource;
    return () => {
      ready.current = false;
      window.removeEventListener('message', receiver);
    };
  }, [side, scenario, serial]);

  return <iframe ref={frame} className="screen" title={edition ? `Ommega ${edition === 'solid' ? '精简' : '液态玻璃'}` : 'Ommega WebUI'} sandbox="allow-scripts allow-same-origin allow-modals" />;
}

function Preview() {
  const [side, setSide] = useState(initial.side);
  const [scenario, setScenario] = useState(initial.scenario);
  const [mode, setMode] = useState(initial.mode);
  const [hue, setHue] = useState(0);
  const [night, setNight] = useState(false);
  const [flow, setFlow] = useState(false);
  const [sheet, setSheet] = useState(false);
  const [serial, setSerial] = useState(0);
  const [engine, setEngine] = useState('pending');
  const [wide, setWide] = useState(() => matchMedia('(min-width: 851px)').matches);
  const bare = query.get('bare') === '1';

  useEffect(() => {
    const mq = matchMedia('(min-width: 851px)');
    const resize = () => setWide(mq.matches);
    mq.addEventListener('change', resize);
    return () => mq.removeEventListener('change', resize);
  }, []);

  useLayoutEffect(() => {
    document.documentElement.dataset.theme = night ? 'dark' : 'light';
  }, [night]);

  const reset = () => {
    setSide('a');
    setScenario('remote');
    setMode('Full');
    setHue(0);
    setNight(false);
    setFlow(false);
    setSheet(false);
    setSerial(value => value + 1);
  };

  const label = ({
    webgl2: 'WebGL2 实时折射',
    css: 'CSS / SVG 轻量玻璃',
    classic: '原版 WebUI',
    solid: '已减少透明度',
    fallback: 'WebGL2 不可用，已切至 Lite'
  })[engine] || '载入中…';

  return (
    <main className={'studio' + (bare ? ' bare' : '')} data-mode={mode} data-engine={engine}>
      {!bare && (
        <header className="bar">
          {wide && <div className="brand"><ShieldCheck aria-hidden="true" size={25} strokeWidth={2.3} />Ommega<span>WebUI</span></div>}
          <div className="choices">
            <Segments label="预览模块" items={modules} value={side} set={setSide} />
            {wide && side === 'a' && <Segments label="模拟场景" items={scenarios} value={scenario} set={setScenario} />}
          </div>
          {!wide && <span className="mock-note">模拟预览</span>}
          <div className="tools">
            {wide && (
              <button type="button" className="icon-btn" aria-label={night ? '切换浅色' : '切换深色'} onClick={() => setNight(!night)}>
                {night ? <Sun size={18} /> : <Moon size={18} />}
              </button>
            )}
            <button type="button" className="icon-btn" aria-label="预览选项" title="预览选项" aria-haspopup="dialog" onClick={() => setSheet(true)}>
              {!wide && (engine === 'fallback' ? 'Lite' : mode)}<SlidersHorizontal size={17} />
            </button>
          </div>
        </header>
      )}
      <div className="stage">
        {!bare && wide && (
          <section className="desk">
            <h1>Liquid Glass.</h1>
            <p className="subtitle" aria-live="polite">{label}<span aria-hidden="true">·</span>模拟预览</p>
            <ModeSwitch {...{mode, setMode}} />
          </section>
        )}
        <div className="frame" key="phone">
          <Screen {...{side, scenario, mode, hue, night, flow, setNight, setEngine, serial}} />
        </div>
      </div>
      {sheet && (
        <Sheet close={() => setSheet(false)}>
          <Options {...{side, scenario, setScenario, mode, setMode, night, setNight, hue, setHue, flow, setFlow, label, reset}} />
        </Sheet>
      )}
    </main>
  );
}

const preference = 'ommega.preview.edition.v1';
const editions = [['solid', '精简'], ['liquid', '液态玻璃']];

function preferred() {
  let value = query.get('ui');
  if (!['solid', 'liquid'].includes(value)) {
    try { value = localStorage.getItem(preference); } catch { /* file: storage can be unavailable */ }
  }
  return value === 'liquid' ? 1 : 0;
}

function Pane({side, scenario, edition, night, setNight, choose, pair, bare}) {
  const [engine, setEngine] = useState('pending');
  const solid = edition === 'solid';
  const status = solid ? '不透明' : ({webgl2: 'WebGL2', fallback: '轻量玻璃', solid: '已减少透明度'})[engine] || '载入中';
  return (
    <section className="specimen" data-ui={edition} data-engine={engine}>
      {!bare && (
        <header className="spec-label">
          {pair ? (
            <strong>{solid ? <Rows2 size={17} /> : <Blend size={17} />}{solid ? '精简' : '液态玻璃'}</strong>
          ) : (
            <Segments label="界面风格" items={editions} value={edition} set={choose} />
          )}
          <span aria-live="polite">{status}</span>
        </header>
      )}
      <div className="viewport">
        <Screen {...{side, scenario, night, setNight, edition, setEngine, choose}} mode={solid ? 'Solid' : 'Full'} />
      </div>
    </section>
  );
}

function Studio() {
  const bare = query.get('bare') === '1';
  const [side, setSide] = useState(initial.side);
  const [scenario, setScenario] = useState(initial.scenario);
  const [night, setNight] = useState(false);
  const [main, setMain] = useState(preferred);
  const [looks, setLooks] = useState(['solid', 'liquid']);
  const [compare, setCompare] = useState(query.get('compare') === '1');
  const [wide, setWide] = useState(() => matchMedia('(min-width: 880px)').matches);

  useEffect(() => {
    const size = matchMedia('(min-width: 880px)');
    const resize = () => setWide(size.matches);
    size.addEventListener('change', resize);
    return () => size.removeEventListener('change', resize);
  }, []);

  useLayoutEffect(() => {
    document.documentElement.dataset.theme = night ? 'dark' : 'light';
  }, [night]);

  const pair = !bare && wide && compare;

  function choose(index, next) {
    setMain(index);
    setLooks(prev => prev.map((_, i) => i === index ? next : (next === 'solid' ? 'liquid' : 'solid')));
    try { localStorage.setItem(preference, next); } catch { /* keep the in-memory selection */ }
    const url = new URL(location.href);
    if (url.searchParams.has('ui')) {
      url.searchParams.set('ui', next);
      try { history.replaceState(null, '', url); } catch { /* opaque file URL */ }
    }
  }

  function split() {
    setCompare(!pair);
  }

  return (
    <main className={'lab' + (bare ? ' lab-bare' : '')}>
      {!bare && (
        <header className="lab-bar">
          <div className="lab-title"><PanelTop size={20} /><b>Ommega</b><span>模拟预览</span></div>
          <div className="lab-choices">
            <Segments label="预览模块" items={modules} value={side} set={setSide} />
            {side === 'a' && <Segments label="模拟场景" items={scenarios} value={scenario} set={setScenario} />}
          </div>
          <div className="lab-tools">
            {wide && <button type="button" aria-pressed={pair} onClick={split}><Columns2 size={16} />{pair ? '单屏预览' : '并排对比'}</button>}
            <button type="button" aria-label={night ? '切换浅色' : '切换深色'} onClick={() => setNight(!night)}>{night ? <Sun size={18} /> : <Moon size={18} />}</button>
          </div>
        </header>
      )}
      <div className="specimens">
        {(pair ? [0, 1] : [main]).map(i => (
          <Pane key={i} {...{side, scenario, night, setNight, pair, bare}} edition={looks[i]} choose={next => choose(i, next)} />
        ))}
      </div>
    </main>
  );
}

if (window.ksu || window.mmrl) {
  document.getElementById('root').textContent = '请在独立浏览器打开预览。';
} else {
  createRoot(document.getElementById('root')).render(['Classic', 'Lite', 'Full'].includes(query.get('mode')) ? <Preview /> : <Studio />);
}
