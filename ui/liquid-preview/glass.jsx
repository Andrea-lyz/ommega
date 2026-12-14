import {createRoot} from 'react-dom/client';
import {LightStrip, palettes} from './art';
import {installRenderer, night} from './renderer';

const html = document.documentElement;
const report = (kind, props = {}) => parent.postMessage({kind: 'om-preview-' + kind, ...props}, '*');
let sky;

function backdrop({dark, off, flow, hue, edition}) {
  if (off || edition) {
    delete html.dataset.previewFlow;
    if (sky) {
      sky.root.unmount();
      sky.node.remove();
      sky = null;
    }
    return;
  }
  html.dataset.previewFlow = String(flow);
  const palette = palettes[hue];
  html.style.setProperty('--pr-accent', dark ? palette.night : palette.ink);
  if (!sky) {
    const node = document.createElement('div');
    node.className = 'pr-sky';
    node.setAttribute('aria-hidden', 'true');
    document.body.append(node);
    sky = {node, root: createRoot(node)};
  }
  sky.root.render(<LightStrip key={hue + ':' + dark} tone={palette} />);
}

function start() {
  const nav = document.querySelector('.om-nav');
  if (!nav) {
    requestAnimationFrame(start);
    return;
  }
  const hasEdition = !!window.previewStart?.edition;
  const apply = installRenderer({
    choose: hasEdition ? edition=>report('choose',{edition}) : undefined,
    helpNote: document.documentElement.lang.startsWith('zh') ? '本预览使用模拟数据，不会连接或更改设备。' : 'This preview uses sample data. It never connects to or changes a device.',
    onEngine: engine=>report('engine',{engine}),
    onTheme: night=>report('theme',{night}),
    backdrop
  });
  // A background preview gets no automatic poll until it's visible.
  if (hasEdition && document.hidden) document.querySelector('#om-refresh:not(:disabled), #runtime-refresh:not(:disabled)')?.click();
  window.addEventListener('message', event => {
    const value = event.data;
    if (event.source !== parent || !value || value.kind !== 'om-preview-style') return;
    const edition = hasEdition ? value.edition : undefined;
    if (hasEdition ? !((edition === 'solid' && value.mode === 'Solid') || (edition === 'liquid' && value.mode === 'Full'))
                   : !['Classic', 'Lite', 'Full'].includes(value.mode)) return;
    if (!Number.isInteger(value.hue) || !palettes[value.hue]) return;
    if (typeof value.night === 'boolean' && value.night !== night()) {
      document.querySelector('#om-theme-toggle,#theme-toggle')?.click();
    }
    apply({edition, mode:value.mode, hue:value.hue, flow:value.flow===true});
  });
  report('ready');
}

start();
