import {build} from 'esbuild';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {fontCSS, notices} from './compile.mjs';
import {packPages} from './pack-pages.mjs';

const read = (name, encoding = 'utf8') => readFile(new URL(name, import.meta.url), encoding);
const result = await build({
  entryPoints: ['app.jsx'],
  bundle: true,
  write: false,
  minify: true,
  format: 'iife',
  target: 'chrome111',
  jsx: 'automatic',
  define: {'process.env.NODE_ENV': '"production"'},
  legalComments: 'inline'
});
const js = result.outputFiles[0].text.replace(/<\/script/gi, String.raw`<\/script`);
const fonts = await fontCSS();
const pages = JSON.stringify(await packPages(fonts)).replaceAll('<', '\\u003c');
const css = await read('style.css') + "\n" + await read('studio.css');
const licenseNotices = await notices();
const csp = `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; font-src data:; img-src data: blob:; connect-src 'none'; object-src 'none'; frame-src blob: about:; base-uri about:">`;
const html = `<!doctype html><html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><meta name="color-scheme" content="light dark">${csp}<title>Ommega · 界面预览</title><link rel="icon" href="data:,"><style>${fonts}${css}</style></head><body><div id="root"></div><script>window.__PREVIEW_PAGES=${pages};${js}</script><!--${licenseNotices.join('\n').replaceAll('--', '- -')}--></body></html>`;
await mkdir('dist', {recursive: true});
await writeFile('dist/index.html', html);
console.log(`Standalone preview: dist/index.html (${Buffer.byteLength(html)} bytes)`);
