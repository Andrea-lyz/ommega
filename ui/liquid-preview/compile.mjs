import {build, transform as transformCSS} from 'esbuild';
import {compile} from 'tailwindcss';
import {Scanner} from '@tailwindcss/oxide';
import {readFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import path from 'node:path';

const here = new URL('.', import.meta.url);
const read = (url, encoding = 'utf8') => readFile(url, encoding);

const stripVersionQuery = {
  name: 'strip-version-query',
  setup(api) {
    api.onResolve({filter: /^\.\.?\/.*\?/}, args => ({
      path: path.resolve(args.resolveDir, args.path.split('?')[0])
    }));
    // Keep injected shadow-sheet text deterministic on CRLF checkouts.
    api.onLoad({filter:/material-sheet\.css$/}, async ({path:file})=>({contents:(await read(file)).replaceAll('\r\n','\n'),loader:'text'}));
    // Both upstream renderers keep their WebGL canvases outside the document.
    api.onLoad({filter: /[\\/]\.glass[\\/](?:engine|controls[\\/]glass[\\/]runtime)\.ts$/}, async ({path:file}) => {
      let source = await read(file);
      // Button surfaces can merge with neighbours on the same sheet, never
      // with controls behind the browser's top layer at matching coordinates.
      if (path.basename(file) === 'engine.ts') {
        const pool = 'const pool: Melt[] = []';
        const add = 'if (at) pool.push(at)';
        const pair = 'if (b === a || a.host.contains(b.host) || b.host.contains(a.host)) continue';
        if (![pool,add,pair].every(part => source.includes(part))) throw Error('Unexpected glass cohesion hook');
        source = source.replace(pool,'const pool: Array<Melt & {plane: Element | null}> = []')
          .replace(add,`if (at) pool.push(Object.assign(at, {plane: at.host.closest('dialog,md-dialog')}))`)
          .replace(pair, 'if (b === a || a.plane !== b.plane || a.host.contains(b.host) || b.host.contains(a.host)) continue');
        const resize = "window.addEventListener('resize', invalidateAll, { passive: true })";
        const draw = 'const draw = (v: GlassView';
        const fresh = 'fresh = !repaint && sized && held && (kept || away || now - p.at < REPAINT_EVERY)';
        if (![resize,draw,fresh].every(part => source.includes(part))) throw Error('Unexpected glass viewport or texture cache hook');
        // The moving lens still draws every frame. Only reuse its label textures,
        // never the refracted result, and invalidate on selection or colour changes.
        source = source.replace(draw, `const touch = matchMedia('(pointer: coarse)')
  const dockLabels = new WeakMap<GlassView, string>()
  ${draw}`)
          .replace(fresh, `${fresh}
      const tabs = touch.matches ? hostOf(v) : null
      if (tabs?.parentElement?.dataset.lg === 'dock') {
        const key = tabs.parentElement.parentElement?.dataset.active + ':' + ('glassTraveling' in tabs.dataset)
        if (refresh || dockLabels.get(v) !== key) fresh = false
        if (!refresh && sized && held && on.sent.length && now - p.at < 50 && dockLabels.get(v) === key) fresh = true
        dockLabels.set(v, key)
      }`)
          .replace(resize, `let viewportWidth = innerWidth
  let viewportTimer = 0
  const cancelViewport = () => clearTimeout(viewportTimer)
  // Android animates IME height through many resizes. Individual host
  // ResizeObservers still handle real size changes during the animation.
  window.addEventListener('resize', () => {
    cancelViewport()
    const heightOnly = innerWidth === viewportWidth
    viewportWidth = innerWidth
    if (heightOnly && touch.matches && document.documentElement.hasAttribute('data-edition')) {
      // Each view repaints its own picture of the page: one per frame, not
      // every visible view in the frame after the keyboard lands.
      const next = (queue: GlassView[]) => {
        const v = queue.shift()
        if (v?.visible) { v.repaint = true; wake() }
        if (queue.length) viewportTimer = window.setTimeout(() => next(queue), 24)
      }
      viewportTimer = window.setTimeout(() => next([...views].filter(v => v.visible)), 100)
    } else invalidateAll()
  }, { passive: true })
  window.addEventListener('pagehide', cancelViewport)
  glCanvas.addEventListener('webglcontextlost', cancelViewport, {once: true})`);
      }
      else {
        const scroll = /('scroll',\s*\(\) => \{\s*)(pointer\.moved = true)/;
        if (!scroll.test(source)) throw Error('Unexpected switch scroll handler');
        // Touch scrolling without a cursor cannot change the switch's pointer light.
        source = source.replace(scroll, '$1if (!pointer.active && pointer.mix === 0) return\n      $2');
      }
      const start = "glCanvas.addEventListener('webglcontextlost',";
      if (!source.includes(start)) throw Error('Unexpected glass context lifecycle');
      const notify = `${start} () => window.dispatchEvent(new Event('om-glass-lost')), {once:true})`;
      return {contents:source.replace(start, `${notify}\n  ${start}`),loader:'ts'};
    });
    api.onLoad({filter: /[\\/]\.glass[\\/]glass-layer\.tsx$/}, async ({path:file}) => {
      const source = (await read(file)).replaceAll('\r\n','\n');
      const listen = "if (clear) addEventListener('scroll', onScroll,";
      const remove = "removeEventListener('scroll', onScroll,";
      if (!source.includes(listen) || !source.includes(remove)) throw Error('Unexpected GlassLayer scroll lifecycle');
      // Native backdrop-filter already follows the scrolling page. Rebuild the
      // optical snapshot once it settles, not once per frame per glass layer.
      let contents = source.replace(listen, `const settled = !live && 'onscrollend' in document &&
        document.documentElement.hasAttribute('data-edition') &&
        !host.closest('dialog,md-dialog,[role=dialog],[data-glass-popup]')
      const scrollEvent = settled ? 'scrollend' : 'scroll'
      let scrollTimer = 0
      // WebView may emit scrollend for each programmatic scrollTop step.
      const updateScroll = (event: Event) => {
        if (!settled || (event.target !== document && event.target !== document.body)) return onScroll(event)
        clearTimeout(scrollTimer)
        scrollTimer = window.setTimeout(() => onScroll(event), 80)
      }
      if (clear) addEventListener(scrollEvent, updateScroll,`)
        .replace(remove, 'clearTimeout(scrollTimer)\n      removeEventListener(scrollEvent, updateScroll,');
      const intersect = `const io = new IntersectionObserver(([entry]) => {
      view.visible = entry.isIntersecting
      dirty()
    })`;
      const observe = 'const mo = new MutationObserver(dirty)';
      if (!contents.includes(intersect) || !contents.includes(observe)) throw Error('Unexpected GlassLayer visibility hook');
      // Avoid rasterizing the source row's press animation under a modal scrim.
      contents = contents.replace(intersect, `const rowIcon = host.dataset.kitButton === 'icon' && host.closest('#om-settings,#settings-view') && !host.closest('dialog,md-dialog,[role=dialog]')
    let intersecting = false
    let shown = false
    const syncVisibility = (changes?: MutationRecord[]) => {
      const visible = intersecting && (!rowIcon || !document.body.classList.contains('om-dialog-open'))
      if (rowIcon && changes?.every(record => record.target === document.body)) {
        // A sheet only covers the existing surface. Keep its sampled colours.
        if (view.visible === visible) return
        view.visible = visible
        if (visible) view.repaint = true
        engine.wake()
        return
      }
      // Back in view after a page switch or a scroll, a settings icon shows what
      // it drew: it changes by resize, content, theme or press, all of which
      // dirty it themselves. Its small canvas is CPU-backed, so each redraw from
      // the WebGL canvas costs a synchronous GPU readback when it is painted.
      if (rowIcon && !changes && shown) {
        if (view.visible === visible) return
        view.visible = visible
        engine.wake()
        return
      }
      view.visible = visible
      if (visible) shown = true
      dirty()
    }
    const io = new IntersectionObserver(([entry]) => {
      intersecting = entry.isIntersecting
      syncVisibility()
    })`)
        .replace(observe, `const mo = new MutationObserver(syncVisibility)
    if (rowIcon) mo.observe(document.body, {attributes:true, attributeFilter:['class']})`);
      return {contents,loader:'tsx'};
    });
    api.onLoad({filter:/[\\/]\.glass[\\/]dom-snapshot\.ts$/}, async ({path:file})=>{
      const source=await read(file);
      const mark='if (skip?.(element)) return';
      if (!source.includes(mark)) throw Error('Unexpected glass snapshot hook');
      // Late forms and sheets must not enter an optical snapshot, even if mounted after startup.
      return {contents:source.replace(mark, `if (skip?.(element) || element.matches('form,input,textarea,select,[contenteditable],dialog,md-dialog,[role=dialog],.om-content,#apps-list,#om-app-detail,#om-app-search-region')) return`),loader:'ts'};
    });
    // A native radio owns focus and selection. Use Checkbox's glass cap and mark
    // without nesting a second independently toggleable control in its label.
    api.onLoad({filter: /[\\/]\.glass[\\/]controls[\\/]Checkbox\.tsx$/}, async ({path:file}) => {
      const source = await read(file);
      const signature = 'export function Checkbox({';
      const press = 'pressed: () => pressedRef.current,';
      const controls = '  return (\n    <div data-theme={theme}';
      if (![signature, press, controls].every(part => source.includes(part))) throw Error('Unexpected Checkbox view');
      const contents = source.replace('export type CheckboxProps = {', '$&\n  nativePress?: () => boolean')
        .replace(signature, signature + '\n  nativePress,')
        .replace(press, 'pressed: nativePress ?? (() => pressedRef.current),')
        .replace(controls, '  if (nativePress) return canvas\n' + controls);
      return {contents,loader:'tsx'};
    });
    // A language popup must portal inside the native modal, not into its inert backdrop.
    api.onLoad({filter: /[\\/]glass-select\.tsx$/}, async ({path:file}) => {
      const source = await read(file);
      const needle = '<SelectContent\n';
      if (!source.includes(needle)) throw Error('Unexpected GlassSelect markup');
      return {contents:source.replace('<SelectTrigger\n', '<SelectTrigger data-glass-fill=""\n').replace(needle, needle + `        container={document.querySelector('dialog[open]') ?? undefined}\n`), loader:'tsx'};
    });
  }
};

export async function bundle(entry, transform) {
  const filename = fileURLToPath(entry);
  let contents = await read(entry);
  if (transform) contents = transform(contents);
  const built = await build({
    stdin: {
      contents,
      sourcefile: filename,
      resolveDir: path.dirname(filename),
      loader: filename.endsWith('.jsx') ? 'jsx' : 'js'
    },
    bundle: true,
    loader: {'.css':'text'},
    write: false,
    format: 'esm',
    jsx: 'automatic',
    target: 'chrome111',
    minify: true,
    legalComments: 'inline',
    plugins: [stripVersionQuery],
    define: {'process.env.NODE_ENV': '"production"'}
  });
  return built.outputFiles[0].text;
}

const faces = [
  ['Cal Sans', '@fontsource/cal-sans', 'cal-sans-latin-400-normal', '400'],
  ['Geist', '@fontsource-variable/geist', 'geist-latin-wght-normal', '100 900'],
  ['Geist Mono', '@fontsource-variable/geist-mono', 'geist-mono-latin-wght-normal', '100 900']
];

export async function fontCSS() {
  return (await Promise.all(faces.map(async ([family, pkg, file, weight]) => {
    const bytes = await read(new URL(`./node_modules/${pkg}/files/${file}.woff2`, here), 'base64');
    return `@font-face{font-family:'${family}';src:url(data:font/woff2;base64,${bytes}) format('woff2');font-style:normal;font-weight:${weight};font-display:swap}`;
  }))).join('\n');
}

export async function notices() {
  return Promise.all([
    '.glass/LICENSE',
    'node_modules/react/LICENSE',
    'node_modules/react-dom/LICENSE',
    'node_modules/lucide-react/LICENSE',
    'node_modules/@radix-ui/react-radio-group/LICENSE',
    'node_modules/@ui-sdk/core/LICENSE',
    'node_modules/@ui-sdk/react/LICENSE',
    'node_modules/tailwindcss/LICENSE',
    ...faces.map(([, pkg]) => `node_modules/${pkg}/LICENSE`)
  ].map(name => read(new URL('./' + name, here))));
}

async function kitUtilities() {
  const files = ['glass-card','glass-button','glass-button-group','glass-input','glass-search','glass-menu','glass-popup','glass-select','glass-tabs','glass-layer','glass-lens','controls/Checkbox','controls/Switch'].map(f => f + '.tsx');
  files.push('controls/shared.ts');
  const inputs = await Promise.all(files.map(async file => ({
    content: await read(new URL('./.glass/' + file, here)), extension: path.extname(file).slice(1)
  })));
  const theme = await read(new URL('./node_modules/tailwindcss/theme.css', here));
  const tw = await compile(`${theme}\n@custom-variant dark (&:where([data-om-night=yes],[data-om-night=yes] *));
    :root[data-edition=liquid] :where([data-lg], #om-appearance-dialog, #appearance-dialog) { @tailwind utilities; }`);
  const result = tw.build(new Scanner({}).scanFiles(inputs));
  // Flatten nesting for WebView/Chrome 111. No global Tailwind reset.
  return (await transformCSS(result, {loader:'css', minify:true, target:'chrome111'})).code;
}

export async function skin(fonts) {
  return fonts + await read(new URL('./webui.css', here)) + "\n" + await read(new URL('./kit-base.css', here)) + "\n" + await kitUtilities() + "\n" + await read(new URL('./editions.css', here)) + "\n" + await read(new URL('./kit.css', here)) + "\n" + await read(new URL('./panels.css', here));
}
