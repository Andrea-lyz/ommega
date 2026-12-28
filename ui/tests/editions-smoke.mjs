import assert from 'node:assert/strict';
import {existsSync} from 'node:fs';
import {mkdir} from 'node:fs/promises';
import {createRequire} from 'node:module';
import {fileURLToPath} from 'node:url';

const {chromium} = createRequire(new URL('../liquid-preview/package.json',import.meta.url))(process.env.PLAYWRIGHT_MODULE || 'playwright-core');
const origin = 'http://127.0.0.1:' + Number(process.env.PORT || 4179);
const out = new URL('../test-results/',import.meta.url);
await mkdir(out,{recursive:true});
const executablePath = [process.env.CHROME_PATH,'C:/Program Files/Google/Chrome/Application/chrome.exe','C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe','C:/Program Files/Microsoft/Edge/Application/msedge.exe','C:/Program Files (x86)/Google/Chrome/Application/chrome.exe',chromium.executablePath()].find(p=>p&&existsSync(p));
const browser=await chromium.launch({executablePath,headless:true,args:['--enable-unsafe-swiftshader','--use-angle=swiftshader']});
const errors=[];
async function open(side,blocked=false,device={}) {
  const page=await browser.newPage({...device,viewport:{width:390,height:844},locale:side==='a'?'zh-CN':'en-US',colorScheme:side==='a'?'light':'dark'});
  page.setDefaultTimeout(12000);
  page.on('pageerror',e=>errors.push(e.name));
  await page.route('**/*', route=>new URL(route.request().url()).origin===origin ? route.continue() : route.abort());
  await page.addInitScript(blocked=>{
    const native=HTMLCanvasElement.prototype.getContext;
    window.edGlCalls=0;
    if (blocked) localStorage.setItem('ommega.ui.edition','liquid');
    HTMLCanvasElement.prototype.getContext=function(kind,...args) {
      if (kind==='webgl2'||kind==='webgl') {
        window.edGlCalls++;
        if (blocked) return null;
        window.edGlCanvas ??= this;
      }
      return native.call(this,kind,...args);
    };
  },blocked);
  await page.goto(`${origin}/${side}/?ui=liquid`,{waitUntil:'domcontentloaded'});
  await page.locator('.ed-seal').waitFor();
  assert.equal(await page.locator('script[src^="./editions.js?"]').count(),1);
  assert.equal(await page.locator('.edition-picker').count(),1);
  assert.equal(await page.evaluate(()=>typeof window.previewStart),'undefined');
  return page;
}
const finish=(p,name)=>p.locator(`html[data-om-finish=${name}]`).waitFor({state:'attached'});
const nativeOnly=async p=>{
  await p.locator('.om-nav > button:visible').first().waitFor();
  assert.equal(await p.locator('.pr-glass,[data-lg],#om-liquid-glass-defs,.ed-seal canvas').count(),0);
};
const tab=(p,view)=>p.locator(`.om-nav [data-kit-page=${view}]:visible,.om-nav > button[data-om-view=${view}]:visible,.om-nav > button[data-view=${view}]:visible`).first().click();
async function waitForOverview(p,side) {
  if (side==='a') {
    await p.locator('body[data-om-relay-mode=remote] #om-relay-state[data-tone=ok]').waitFor();
    await p.locator('.ed-seal[data-state=ok] .lucide-shield-check').waitFor();
    await p.locator('#om-refresh[aria-busy=false]').waitFor({state:'attached'});
  } else {
    await p.locator('#server-state').filter({hasText:/Server connected|服务器已连接/}).waitFor();
    await p.locator('#runtime-refresh[aria-busy=false]').waitFor({state:'attached'});
  }
}
const shot=async(p,name)=>{
  await p.evaluate(async()=>{
    await document.fonts.ready;
    await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
  });
  if (await p.locator('html[data-om-finish=webgl2]').count()) {
    await p.locator('.lg-tabs [data-kit-page]').first().waitFor();
    await p.locator('.lg-tabs[data-glass-moving],.lg-choices[data-glass-moving]').first().waitFor({state:'hidden'});
    await p.locator('[data-lg=tools] [data-glass-ready]').first().waitFor({state:'attached'});
  }
  assert.ok(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
  await p.screenshot({path:fileURLToPath(new URL('editions-'+name+'.png',out))});
};
try {
  for (const side of ['a','b']) {
    const p=await open(side);
    await finish(p,'solid');
    await waitForOverview(p,side);
    await nativeOnly(p);
    assert.equal(await p.evaluate(()=>window.edGlCalls),0);
    assert.equal(await p.locator('.om-nav').evaluate(n=>getComputedStyle(n).backdropFilter),'none');
    const start=await p.evaluate(()=>performance.timeOrigin);
    if (side==='a') {
      await shot(p,'a-solid');
      for (const mode of ['local','remote']) {
        await p.evaluate(mode=>{
          document.body.dataset.omRelayMode=mode;
          document.getElementById('om-request-icon').dataset.tone='muted';
        },mode);
        const local=mode==='local';
        await p.locator(local?'.status-body #om-verdict-title':'.status-body #om-relay-state').waitFor();
        await p.locator(local?'.ed-seal .lucide-shield-ellipsis':'.ed-seal .lucide-history').waitFor();
      }
      await tab(p,'apps');
      await p.locator('#om-app-search').fill('chat');
    }
    await tab(p,'settings');
    await p.locator('.edition-option[value=liquid]').click();
    await finish(p,'webgl2');
    await p.locator('.lg-tabs [data-kit-page=settings]').waitFor();
    assert.equal(await p.evaluate(()=>performance.timeOrigin),start);
    assert.equal(await p.evaluate(()=>localStorage.getItem('ommega.ui.edition')),'liquid');
    if (side==='a') {
      await p.locator('[data-lg=find] input').waitFor();
      await shot(p,'a-settings');
      const rowLens = await p.locator('[data-om-action=help] .row-icon canvas').elementHandle();
      await p.locator('[data-om-action=help]').focus();
      await p.keyboard.press('Enter');
      await p.locator('#help-dialog[open] .ed-help').waitFor();
      assert.equal(await p.locator('#help-dialog .ed-help-note').count(),0);
      await p.keyboard.press('Escape');
      await p.locator('[data-om-action=help]:focus').waitFor();
      await p.locator('[data-om-action=om-diagnostics-open]').focus();
      await p.keyboard.press('Enter');
      await p.locator('#om-diagnostics .ed-return button').click();
      await p.locator('[data-om-action=om-diagnostics-open]:focus').waitFor();
      assert.ok(await rowLens.evaluate(c=>c.isConnected && c === document.querySelector('[data-om-action=help] .row-icon canvas')));
      await rowLens.dispose();
      await tab(p,'apps');
      const editor=p.locator('[data-lg=filter] #om-app-search');
      await editor.waitFor();
      assert.equal(await editor.inputValue(),'chat');
      await shot(p,'a-apps');
    } else {
      await tab(p,'connection');
      await p.locator('#relay-save').waitFor();
      assert.equal(await p.locator('#relay-save').getAttribute('type'),'submit');
      assert.equal(await p.locator('button button').count(),0);
    }
    await tab(p,'overview');
    await p.locator('.status-panel .lg-pane[data-glass-ready]').waitFor();
    await p.locator('.ed-seal[data-glass-ready]').waitFor();
    // A writes the URL once the page transition has settled. B steps back to
    // the entry it was opened on, which carries no fragment.
    await p.waitForFunction(hash=>location.hash===hash,side==='a'?'#om-overview':'');
    await p.reload({waitUntil:'domcontentloaded'});
    await finish(p,'webgl2');
    await p.locator('.ed-seal[data-glass-ready]').waitFor();
    await waitForOverview(p,side);
    await shot(p,side+'-liquid');
    if (side==='a') {
      await p.evaluate(()=>window.edGlCanvas.dispatchEvent(new Event('webglcontextlost',{cancelable:true})));
      await finish(p,'fallback');
      await nativeOnly(p);
    } else {
      await tab(p,'settings');
      await p.locator('.edition-option[value=solid]').click();
      await finish(p,'solid');
      await nativeOnly(p);
      assert.equal(await p.evaluate(()=>localStorage.getItem('ommega.ui.edition')),'solid');
    }
    await p.close();
  }
  // Android lays the page out wider than the screen as soon as anything overflows
  // sideways, which drops the dock below it. Watch both editions slide forward.
  for (const edition of ['solid','liquid']) {
    const m=await open('b',false,{isMobile:true,hasTouch:true,deviceScaleFactor:2});
    await waitForOverview(m,'b');
    if (edition==='liquid') {
      await tab(m,'settings');
      await m.locator('.edition-option[value=liquid]').click();
      await finish(m,'webgl2');
      await tab(m,'overview');
      await m.waitForTimeout(700);
    }
    const dock=await m.evaluate(async()=>{
      const nav=document.querySelector('.om-nav'), rest=nav.getBoundingClientRect(), seen={width:0,height:0,scroll:0,shift:0};
      let live=true;
      const sample=()=>{
        const box=nav.getBoundingClientRect();
        seen.width=Math.max(seen.width,innerWidth); seen.height=Math.max(seen.height,innerHeight);
        seen.scroll=Math.max(seen.scroll,document.documentElement.scrollWidth);
        seen.shift=Math.max(seen.shift,Math.abs(box.top-rest.top),Math.abs(box.left-rest.left),Math.abs(box.width-rest.width));
        if (live) requestAnimationFrame(sample);
      };
      sample();
      for (const view of ['connection','settings']) {
        nav.querySelector(`:scope > button[data-view=${view}]`).click();
        await new Promise(resolve=>setTimeout(resolve,700));
      }
      live=false;
      return seen;
    });
    assert.deepEqual(dock,{width:390,height:844,scroll:390,shift:0},edition+' dock must stay on screen');
    await m.close();
  }
  const p=await open('a',true);
  await finish(p,'fallback');
  await nativeOnly(p);
  const session=await p.context().newCDPSession(p);
  await session.send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-transparency',value:'reduce'}]});
  await finish(p,'solid');
  await nativeOnly(p);
  assert.equal(await p.evaluate(()=>localStorage.getItem('ommega.ui.edition')),'liquid');
  assert.deepEqual(errors,[]);
  console.log('Packaged A/B editions, native controllers, persistence and fallback: OK');
} finally { await browser.close(); }
