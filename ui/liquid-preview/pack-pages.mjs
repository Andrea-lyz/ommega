import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {BadgeCheck, Wallet, Fingerprint, MessageCircle, ScanLine} from 'lucide-react';
import {bundle, skin} from './compile.mjs';

const here = new URL('.', import.meta.url);
const read = (url, encoding = 'utf8') => readFile(url, encoding);
const jsTag = (source, module = false) => `<script${module ? ' type="module"' : ''}>${source.replace(/<\/script/gi, String.raw`<\/script`)}</script>`;
const asJSON = value => JSON.stringify(value).replaceAll('<', '\\u003c');

const constraints = `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline' data:; font-src data:; img-src data: blob:; connect-src 'none'; object-src 'none'; form-action 'none'; frame-src 'none'; base-uri 'none'">`;

async function pack(side, bridge, fixture, overlay, skin, boot) {
  const base = new URL(`../../${side}-side/source/template/webroot/`, here);
  const source = (pathName, encoding) => read(new URL(pathName, base), encoding);
  let html = (await source('index.html')).replace(/<!--ommega-editions-->[\s\S]*?<!--\/ommega-editions-->/g,'');
  const resources = {};

  if (side === 'a') {
    for (const file of ['applist.json', 'more-exclude.json', 'locales/languages.json', 'locales/strings/en.xml', 'locales/strings/zh-CN.xml']) {
      resources[file] = await source(file);
    }
  }

  const authCss = side === 'a' ? await source('auth-signing.css') : '';

  for (const [tag, cssPath] of [...html.matchAll(/<link\b[^>]*href="\.\/([\w./-]+\.css)(?:\?[^"]*)?"[^>]*>/g)]) {
    if (!/^(?:(?:a-|b-)?modern|material-you|assets\/index-[\w-]+)\.css$/.test(cssPath)) throw Error('Unexpected CSS');
    let css = await source(cssPath);
    css = css.replace(/@import"https:\/\/mui\.kernelsu\.org\/internal\/(?:insets|colors)\.css";/g, '');
    for (const [, font] of [...css.matchAll(/\.\/(material-symbols-outlined-[\w-]+\.woff2)/g)]) {
      css = css.replaceAll('./' + font, `data:font/woff2;base64,${await source('assets/' + font, 'base64')}`);
    }
    html = html.replace(tag, () => `<style>${css}</style>`);
  }

  for (const [tag, scriptPath] of [...html.matchAll(/<script\b[^>]*src="\.\/([\w./-]+\.js)(?:\?[^"]*)?"[^>]*>\s*<\/script>/g)]) {
    if (!/^(?:modern|app|assets\/index-[\w-]+)\.js$/.test(scriptPath)) throw Error('Unexpected UI entry');
    const inlineAuth = scriptPath === 'modern.js' ? input => {
      const style = `const style = document.createElement('style'); style.textContent = ${asJSON(authCss)}; document.head.appendChild(style);`;
      const packed = input.replace(/const style = document\.createElement\('link'\);\s*style\.rel = 'stylesheet'; style\.href = '\.\/auth-signing\.css\?v=[\w.-]+'; document\.head\.appendChild\(style\);/, () => style);
      if (packed === input) throw Error('Auth stylesheet injection changed');
      return packed;
    } : null;
    const js = scriptPath.startsWith('assets/') ? await source(scriptPath) : await bundle(new URL(scriptPath, base), inlineAuth);
    html = html.replace(tag, () => jsTag(js, true));
  }

  if (/<script\b[^>]*\bsrc=|<link\b[^>]*rel="stylesheet"/i.test(html)) throw Error('Unpacked web UI dependency');
  const init = `window.__OM_FIXTURE__=${asJSON(fixture)};window.__WEBUI_ASSETS__=${asJSON(resources)};`;
  const child = html
    .replace('<head>', () => '<head><base href="about:srcdoc">' + constraints + jsTag(init + '\n' + boot) + jsTag(bridge + '\nObject.freeze(window.ksu);'))
    .replace('</head>', () => `<style>${skin}</style></head>`)
    .replace('</body>', () => jsTag(overlay, true) + '</body>');
  if (!child.includes('/*OM_START*/')) throw Error('Preview start placeholder missing');
  return child;
}

// Replace only this preview's known fixture monograms, never a real icon.
function previewArtwork(source) {
  const icons = {};
  for (const [pkg, glyph, from, to] of [
    ['com.example.checker', BadgeCheck, '#58a9ff', '#1b56d9'],
    ['com.example.wallet', Wallet, '#565861', '#17191f'],
    ['com.ommega.authrepro', Fingerprint, '#ff9768', '#e44b36'],
    ['com.example.chat', MessageCircle, '#60d790', '#0eab61'],
    ['com.lingqing.trustattestor', ScanLine, '#659aa5', '#216079']
  ]) {
    const symbol = renderToStaticMarkup(createElement(glyph, {x:10,y:10,size:28,color:'white',strokeWidth:1.85}));
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48"><defs><linearGradient id="g" x2="0" y2="1"><stop stop-color="${from}"/><stop offset="1" stop-color="${to}"/></linearGradient></defs><rect width="48" height="48" rx="12" fill="url(#g)"/>${symbol}</svg>`;
    icons[pkg] = 'data:image/svg+xml;base64,' + Buffer.from(svg).toString('base64');
  }
  const prefix = "value = 'data:image/svg+xml;base64,' + btoa(";
  if (!source.includes(prefix)) throw Error('Unexpected icon fixture');
  return source.replace(prefix, () => `value = (window.previewStart?.edition && ${JSON.stringify(icons)}[String(value).split('/').pop()]) || 'data:image/svg+xml;base64,' + btoa(`);
}

export async function packPages(fonts) {
  const config = 'OMMEGA_RELAY_SERVER=https://relay.example.invalid\nOMMEGA_RELAY_DEVICE_ID=dedicated-b\n';
  const fixture = {
    raw: Buffer.from(config).toString('base64'),
    digest: createHash('sha256').update(config).digest('hex')
  };
  const boot = await read(new URL('./mock.js', here));
  const overlay = await bundle(new URL('./glass.jsx', here));
  const stylesheet = await skin(fonts) + '\n' + await read(new URL('./comparison.css', here));
  const fixtureCode = await read(new URL('../preview-bridge.js', here));
  // The studio labels its own mock data. The stock fixture's banner would move every WebUI card.
  const banner = /^document\.addEventListener\('DOMContentLoaded',\(\) => \{\s*const note = document\.createElement\('div'\);[^\n]+\n\s*note\.style\.cssText = [^\n]+\n\s*document\.body\.prepend\(note\);\s*\}\);\s*$/m;
  const bridge = previewArtwork(fixtureCode.replace(banner, ''));
  if (bridge.includes('document.body.prepend(note);')) throw Error('Unexpected fixture banner');
  return {
    a: await pack('a', bridge, fixture, overlay, stylesheet, boot),
    b: await pack('b', bridge, fixture, overlay, stylesheet, boot)
  };
}
