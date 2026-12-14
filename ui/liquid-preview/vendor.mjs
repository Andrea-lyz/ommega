import {createHash} from 'node:crypto';
import {readFile, writeFile, mkdir} from 'node:fs/promises';

const revision = 'ce60ac1563d41a28db965233eeb793e6608b7774';
const files = `LICENSE 5ebf61bea63c5331eace3da26f68300aedfcf5bf
dom-snapshot.ts 68d03d676a661b17ec4363e915e2d398c2c16471
engine.ts c2ce33a4d0cd8c2f3ffbc2048888c16dba810118
glass-layer.tsx 649c118763c2e0986718508c9b0995f684431dca
glass-lens.tsx ea9d2562a94ba309a80366dcbdfa9003d447a6a8
glass-card.tsx bba543f616c83c5b87cd221e4b141b61980e7dd8
glass-button.tsx fbb769ff2b45a0cc9979b184bfcb273ece5b84c6
glass-button-group.tsx 30de0e1799c832fcda630e1c70fee263412b2f54
glass-tabs.tsx ce0964e240d2553673faf419871c6e0a1517bf69
glass-input.tsx 759d4b6587034c9574bac077860edc6af110d85b
glass-search.tsx 990ed1f63d1888bde38cdbe60389344997cd56f7
glass-menu.tsx ca1afd0900a13f01fa9b0c9e121a78f4b91576eb
glass-popup.tsx 2e627ac32579aabae20d28cf2fd8b2b205e3b33a
glass-select.tsx 119ce508407532acea40a0b37a3bc778cd2aa6c7
controls/Checkbox.tsx 8ced9631ff329f2556160a60f25608edd67fa144
controls/Switch.tsx fdc662a98803345195a2d733445a6313583a973d
controls/shared.ts c0199dcf71ff62e89ffc350e8a7403a09c1f72e8
controls/glass/draw.ts cc70babb4ac2deae0cc8343387a3699848f3ac8b
controls/glass/physics.ts 69dcbf1bdebeb46d06dadb9019de5f63391e17f4
controls/glass/refractionMap.ts 535ff29115772a717f32318715741802bdf67caf
controls/glass/runtime.ts c5c609bafc14dfe983604635773f568a178fc4ec
controls/glass/tokens.ts 13ef5c159ebe11648fb888d9a5a015fc09b18872
controls/glass/useGlassCanvas.ts da4a31f6790708f92750a69bdc0d994f6ee0b574`.split('\n');

const blob = data => createHash('sha1').update(`blob ${data.length}\0`).update(data).digest('hex');

async function cache(line) {
  const [name, expected] = line.split(' ');
  const dest = new URL('./.glass/' + name, import.meta.url);
  const saved = await readFile(dest).catch(error => {
    if (error.code !== 'ENOENT') throw error;
  });
  if (saved) {
    if (blob(saved) !== expected) throw Error(`Unexpected cached file: ${name}`);
    return;
  }
  const path = name === 'LICENSE' ? name : 'src/components/liquid-glass/' + name;
  const url = `https://raw.githubusercontent.com/bilalgursen/liquid-glass/${revision}/${path}`;
  const response = await fetch(url, {signal: AbortSignal.timeout(30000)});
  if (!response.ok) throw Error(`${name}: HTTP ${response.status}`);
  const bytes = Buffer.from(await response.arrayBuffer());
  if (blob(bytes) !== expected) throw Error(`Wrong source: ${name}`);
  await mkdir(new URL('.', dest), {recursive: true});
  await writeFile(dest, bytes, {flag: 'wx'});
}

for (let i = 0; i < files.length; i += 4) await Promise.all(files.slice(i, i + 4).map(cache));
