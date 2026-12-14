import assert from 'node:assert/strict';
import {mkdir} from 'node:fs/promises';
import {existsSync} from 'node:fs';
import {chromium} from 'playwright-core';

const executablePath = [
  process.env.CHROME_PATH,
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files (x86)/Google/Chrome/Application/chrome.exe',
  chromium.executablePath()
].find(path => path && existsSync(path));

await mkdir('.checks', {recursive: true});
const browser = await chromium.launch({
  executablePath,
  headless: true,
  args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader']
});
const offlineUrl = new URL('./dist/index.html', import.meta.url).href;
const issues = [];

async function load(width, height, noGL = false, target = offlineUrl) {
  const page = await browser.newPage({viewport: {width, height}, hasTouch: true});
  page.setDefaultTimeout(14000);
  page.on('pageerror', error => issues.push('page:' + error.name));
  page.on('console', message => {
    if (message.type() === 'error') issues.push('console-error');
  });
  const loopback = target.startsWith('http://127.0.0.1:') ? new URL(target).origin : null;
  await page.route(/^https?:/, route => {
    const url = route.request().url();
    if (loopback && url.startsWith(loopback + '/')) return route.continue();
    issues.push('remote-request');
    return route.abort();
  });
  await page.addInitScript(block => {
    window.__glRequests = 0;
    const original = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function(kind, ...args) {
      if (kind === 'webgl2') {
        window.__glRequests++;
        if (block) return null;
      }
      const result = original.call(this, kind, ...args);
      if (kind === 'webgl2' && result) window.__testGlassContext ??= result;
      return result;
    };
  }, noGL);
  await page.goto(target, {waitUntil: 'domcontentloaded'});
  await page.waitForSelector('iframe.screen');
  await page.evaluate(() => document.fonts.ready);
  return page;
}

async function checkEditions() {
  const page = await load(390, 844, false, offlineUrl);
  const f = page.frameLocator('iframe');
  const tab = (frame, view) => frame.locator(`.om-nav [data-kit-page=${view}]:visible,.om-nav > button[data-om-view=${view}]:visible,.om-nav > button[data-view=${view}]:visible`).first();
  const nav = view => tab(f, view).click();
  const capture = async name => {
    await f.locator('.lg-tabs[data-glass-moving],.lg-choices[data-glass-moving]').first().waitFor({state:'hidden'});
    await page.evaluate(() => document.fonts.ready);
    await f.locator('body').evaluate(async () => {
      await document.fonts.ready;
      await Promise.all(document.getAnimations().filter(a => a.effect?.getTiming().iterations === 1 && a.playState === 'running').map(a => a.finished.catch(() => {})));
    });
    await page.screenshot({path: `.checks/ed-${name}.png`, animations: 'disabled'});
  };
  const settleGlass = locator => locator.evaluate(el => new Promise((resolve, reject) => {
    const popup = el.closest('[data-glass-popup]') || el;
    const started = performance.now();
    const tick = () => {
      const out = parseFloat(getComputedStyle(popup).getPropertyValue('--glass-out')) || 0;
      if (out >= .995 && !popup.hasAttribute('data-glass-arriving')) resolve();
      else if (performance.now() - started > 4000) reject(Error('Glass popup did not settle'));
      else requestAnimationFrame(tick);
    };
    tick();
  }));
  const fits = async () => {
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    assert.ok(await f.locator('body').evaluate(body => body.scrollWidth <= body.clientWidth + 1));
  };
  await page.waitForSelector('[data-ui=solid][data-engine=solid]');
  await f.locator('#om-b-model').filter({hasText: 'Orbit'}).waitFor();
  await f.locator('#om-b-latency strong').waitFor();
  assert.equal(await f.locator('.status-panel').evaluate(el => getComputedStyle(el).boxShadow), 'none');
  assert.equal(await f.locator('.pr-glass,.pr-sky,#om-liquid-glass-defs').count(), 0);
  assert.equal(await f.locator('.om-nav').evaluate(el => getComputedStyle(el).backdropFilter), 'none');
  await fits();
  await f.locator('#om-updated').filter({hasText: /状态读取于/}).waitFor();
  await f.locator('#om-b-battery').filter({hasText: '76%'}).waitFor();
  await capture('solid');
  assert.equal(await f.locator('html').evaluate(() => window.__glRequests), 0);
  assert.equal(await page.evaluate(() => window.__glRequests), 0);
  await nav('apps');
  await f.locator('.card[data-package="com.example.chat"]').waitFor();
  await f.locator('.om-cert-count').first().waitFor();
  await capture('apps');
  await f.locator('.card[data-package="com.example.chat"]').click();
  const selected = f.locator('#om-app-detail .policy-row input[type=radio]:checked + span').first();
  await selected.waitFor();
  assert.equal(await f.locator('#om-app-detail canvas').count(), 0);
  await capture('solid-detail');
  await f.locator('#om-detail-back').click();
  await f.locator('#om-app-search').fill('chat');
  await nav('settings');
  await f.locator('#om-appearance-open').waitFor();
  await capture('settings');
  const openRow = async (selector,frame=f) => {
    const row = frame.locator(selector);
    await row.evaluate(el=>el.scrollIntoView({block:'center',behavior:'instant'}));
    await row.click();
  };
  await openRow('[data-om-action=om-automation-open]');
  await f.locator('#om-automation-page .ed-return button').click();
  await f.locator('[data-om-action=om-automation-open]:focus').waitFor();
  await openRow('[data-om-action=help]');
  await f.locator('#help-dialog[open] .ed-help dt').first().waitFor();
  assert.equal(await f.locator('#help-dialog .container').evaluate(e=>getComputedStyle(e).backdropFilter),'none');
  assert.equal(await f.locator('[data-kit-button]').count(),0);
  await page.keyboard.press('Escape');
  await f.locator('[data-om-action=help]:focus').waitFor();
  await f.locator('body').evaluate(b=>b.scrollTop=0);
  assert.ok(await f.locator('.om-topbar').evaluate(el => Math.abs(el.getBoundingClientRect().top) < 2));
  await f.getByRole('radio', {name: '精简', exact: true}).focus();
  await page.keyboard.press('ArrowRight');
  await page.waitForSelector('[data-ui=liquid][data-engine=webgl2]');
  await f.locator('.om-nav>.pr-glass[data-glass-ready]').waitFor();
  const frostedDock = frame => frame.locator('.om-nav').evaluate(nav => getComputedStyle(nav).backdropFilter.includes('blur('));
  assert.ok(await frostedDock(f));
  await f.locator('#om-settings:not([hidden])').waitFor();
  await capture('liquid-settings');

  const settingSearch = f.locator('[data-lg=find] input');
  await settingSearch.focus();
  await f.locator('[data-lg=find] [data-glass-drop]:not([aria-hidden=true])').first().waitFor();
  await f.locator('[data-lg=find] [data-glass-drop]').last().evaluate(el => new Promise((resolve,reject) => {
    const started = performance.now();
    function frame() {
      if (parseFloat(getComputedStyle(el).getPropertyValue('--glass-drop-out')) > .99) resolve();
      else if (performance.now() - started > 5500) reject(Error('Search droplets did not settle'));
      else requestAnimationFrame(frame);
    }
    frame();
  }));
  await fits();
  await capture('droplets');
  await settingSearch.fill('语言');
  await f.locator('[data-lg=find] [data-glass-item]').filter({hasText: '语言与外观'}).first().waitFor();
  await f.locator('[data-lg=find] [data-glass-item]').first().evaluate(row => new Promise((resolve,reject) => {
    const start = performance.now();
    const host = row.closest('[data-glass-host]');
    function frame() {
      if (host.getBoundingClientRect().bottom >= row.getBoundingClientRect().bottom + 4) resolve();
      else if (performance.now() - start > 4500) reject(Error('Search result is clipped'));
      else requestAnimationFrame(frame);
    }
    frame();
  }));
  await capture('find');
  await f.locator('[data-lg=find] [data-glass-item]').filter({hasText: '语言与外观'}).first().click();
  await f.locator('#om-appearance-dialog[open] [data-lg=om-language] button').first().waitFor();
  await capture('appearance');
  await f.locator('[data-lg=om-language] button').first().click();
  await f.locator('[role=listbox]:visible [role=option]').filter({hasText: '中文'}).first().waitFor();
  await settleGlass(f.locator('[role=listbox]:visible').first());
  await capture('select');
  await page.keyboard.press('Escape');
  await f.locator('#om-appearance-dialog[open] [data-lg=done] button').click();
  await f.locator('#om-appearance-dialog[open]').waitFor({state: 'hidden'});

  const readyButton = async selector => {
    const action=f.locator(selector);
    await action.scrollIntoViewIfNeeded();
    await action.locator(':scope > canvas').first().waitFor({state:'attached'});
    await action.evaluate(el=>new Promise((resolve,reject)=>{
      const until=performance.now()+4500;
      function check(){ if (el.hasAttribute('data-glass-ready')) return resolve(); if (performance.now()>until) return reject(Error('Unpainted action: '+(el.id||el.className))); requestAnimationFrame(check); }
      check();
    }));
    assert.equal(await action.locator(':scope > canvas').count(),1);
    assert.equal(await action.locator('button').count(),0);
    return action;
  };
  await openRow('[data-om-action=help]');
  await f.locator('#help-dialog[open] .ed-help').waitFor();
  await readyButton('#close-help');
  const dismiss = await readyButton('#help-dialog .om-sheet-close');
  await capture('help');
  await dismiss.click();
  await f.locator('[data-om-action=help]:focus').waitFor();
  await openRow('[data-om-action=about]');
  await readyButton('#close-about');
  await capture('about');
  await f.locator('#close-about').click();
  await f.locator('[data-om-action=about]:focus').waitFor();
  await openRow('#ommega-capability-open');
  await f.locator('#ommega-capability-dialog[open]').waitFor();
  await readyButton('#ommega-capability-save');
  await readyButton('#ommega-capability-reload');
  const policyBack=await readyButton('#ommega-capability-back');
  assert.ok(await f.locator('#ommega-capability-dialog').evaluate(el=>{
    const box = el.getBoundingClientRect();
    return Math.abs(box.x) < 1 && Math.abs(box.bottom - innerHeight) < 1 && !!el.querySelector(':scope > .ommega-auth-actions');
  }));
  await capture('policy-sheet');
  await policyBack.click();
  await f.locator('#ommega-capability-dialog[open]').waitFor({state:'hidden'});
  for (const [action,section] of [['om-automation-open','om-automation-page'],['om-diagnostics-open','om-diagnostics'],['om-spl-status-open','om-diag-spl']]) {
    const selector=`[data-om-action=${action}]`;
    await openRow(selector);
    const back=await readyButton(`#${section} .ed-return button`);
    assert.equal(await f.locator(`#${section} .ed-return button`).count(),1);
    await fits();
    if(section==='om-diagnostics') {
      await f.locator('#om-diag-version strong').waitFor();
      assert.equal(await f.locator('#om-diag-unlock-note').isVisible(),false);
      await f.locator('#om-diag-clear[data-glass-ready]').waitFor();
      await capture('diagnostics');
    }
    if(section==='om-diag-spl') {
      await f.locator('.ed-sources').waitFor();
      assert.equal(await f.locator('.ed-sources tbody').count(),6);
      assert.equal(await f.locator('.ed-sources tbody tr:first-child td').count(),24);
      await capture('spl-sources');
      await f.locator('#om-diag-spl-summary').evaluate(summary=>{
        const row = document.createElement('li');
        row.className = 'om-diag-row';
        const title = document.createElement('strong');
        title.textContent = '· Android 属性（仅观察）：system=202505 · boot=20250501 [demo] (raw=2025-05-01) · vendor=20250401 · os_version=unknown';
        row.append(title);
        summary.replaceChildren(summary.querySelector('.om-diag-row'),row);
      });
      const values = f.locator('.ed-populated tbody tr:first-child td');
      await values.first().waitFor();
      assert.deepEqual(await values.allTextContents(),['202505','20250501','20250401','—']);
      assert.ok(await values.nth(1).evaluate(cell=>{
        const range = document.createRange(); range.selectNodeContents(cell); return range.getClientRects().length === 1;
      }));
      assert.ok((await f.locator('.ed-populated td[colspan]').textContent()).includes('[demo] (raw=2025-05-01)'));
      await (await readyButton('#om-diag-spl-run')).click();
      await f.locator('.ed-sources tbody').nth(5).waitFor();
      assert.equal(await f.locator('.ed-sources').count(),1);
      await fits();
    }
    await back.focus();
    await page.keyboard.press('Enter');
    await f.locator(selector+':focus').waitFor();
  }
  await openRow('[data-om-action=om-diagnostics-open]');
  await f.locator('#om-diagnostics .ed-return button').waitFor();
  await nav('settings');
  await f.locator('[data-om-action=om-diagnostics-open]:focus').waitFor();

  await nav('apps');
  await f.locator('[data-lg=filter] #om-app-search').waitFor();
  assert.equal(await f.locator('#om-app-search').inputValue(), 'chat');
  const editor = f.locator('[data-lg=filter] #om-app-search');
  const fieldBox = await editor.boundingBox();
  const clearBox = await f.locator('[data-lg=filter] #om-app-search-clear').boundingBox();
  assert.ok(Math.abs(fieldBox.y + fieldBox.height/2 - clearBox.y - clearBox.height/2)<2);
  await fits();
  await capture('filter');
  await f.locator('[data-lg=filter] #om-app-search-clear').click();
  await f.locator('.card[data-package="com.example.wallet"]').waitFor();
  assert.ok(await editor.evaluate(input => input === document.activeElement));
  await editor.evaluate(input => input.dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true})));
  await page.keyboard.insertText('zznothere');
  assert.equal(await f.locator('#om-app-search-status').isVisible(),false);
  await editor.evaluate(input => input.dispatchEvent(new CompositionEvent('compositionend',{bubbles:true,data:input.value})));
  await f.locator('#om-app-search-status').waitFor();
  await f.locator('[data-lg=filter] #om-app-search-clear').click();
  const scope = f.locator('[data-kit-switch="ommega-global-scope-enabled"] [role=switch]');
  const source = f.locator('#ommega-global-scope-enabled');
  const initial = await source.isChecked();
  const hint = f.locator('.card[data-package="com.example.chat"] .app-scope-hint');
  for (const next of [!initial, initial]) {
    await scope.click();
    await f.locator('#ommega-global-scope-enabled:enabled').waitFor({state:'attached'});
    assert.equal(await source.isChecked(), next);
    assert.equal((await hint.textContent()).trim(), next ? '全局' : '未启用');
    assert.equal(await scope.getAttribute('aria-checked'), String(next));
  }
  const origin = await f.locator('.om-topbar').evaluate(e=>e.getBoundingClientRect().x);
  await f.locator('button.lg-more').evaluate(e=>e.scrollIntoView({block:'nearest',inline:'center',behavior:'instant'}));
  await f.locator('[data-lg=menu] button').first().click();
  await f.locator('[data-kit-command="om-app-sort-cert"]').waitFor();
  await settleGlass(f.locator('[data-glass-popup].lg-menu'));
  assert.equal(await f.locator('body').evaluate(e=>e.scrollLeft),0);
  assert.equal(await f.locator('.om-topbar').evaluate(e=>e.getBoundingClientRect().x),origin);
  await fits();
  await capture('menu');
  await f.locator('[data-kit-command="om-app-sort-cert"]').click();
  await f.locator('#om-app-sort-cert[data-om-selected]').waitFor({state: 'attached'});
  await f.locator('[data-lg=filter] #om-app-search').fill('chat');
  await f.locator('.card[data-package="com.example.chat"]').click();
  await f.locator('#om-detail-back').waitFor();
  await f.locator('[data-kit-switch="om-detail-scope"] [role=switch]').waitFor();
  const mode = f.locator('#om-app-detail .policy-card:has(input[type=radio])').first();
  const radios = mode.locator('input[type=radio]');
  const checkedMode = mode.locator('input[type=radio]:checked:enabled');
  await checkedMode.waitFor();
  await mode.locator('input:checked + [data-lg=radio] > canvas[width][height]').waitFor();
  assert.equal(await mode.locator('button,[role=checkbox]').count(), 0);
  assert.equal(await mode.locator('[data-lg=radio] > canvas').count(), await radios.count());
  assert.equal(await selected.evaluate(el => getComputedStyle(el,'::after').content), 'none');
  await readyButton('#om-detail-back');
  await capture('detail');
  const current = await checkedMode.inputValue();
  const other = radios.nth(1);
  assert.notEqual(await other.inputValue(), current);
  await other.click({position:{x:33,y:24}});
  await checkedMode.waitFor();
  assert.ok(await other.isChecked());
  await other.click();
  assert.equal(await mode.locator('input:checked').count(),1);
  assert.ok(await other.isChecked());
  await other.focus();
  await page.keyboard.press('ArrowUp');
  await checkedMode.waitFor();
  assert.equal(await checkedMode.inputValue(),current);
  const goApps = await readyButton('#om-detail-back');
  const point = await goApps.boundingBox();
  await page.mouse.move(point.x+38,point.y+22);
  await page.mouse.down();
  await page.mouse.move(point.x+52,point.y+24,{steps:5});
  await goApps.evaluate(el=>new Promise((resolve,reject)=>{
    const end = performance.now()+3000;
    function check(){
      if(parseFloat(el.style.scale)>1.04) return resolve();
      if(performance.now()>end) return reject(Error('No glass press response'));
      requestAnimationFrame(check);
    }
    check();
  }));
  await page.mouse.up();
  await f.locator('#om-detail-back').waitFor({state:'hidden'});
  assert.equal(await f.locator('#om-app-search').inputValue(), 'chat');
  await f.locator('[data-lg=filter] #om-app-search-clear').click();
  await f.locator('.om-cert-count').first().waitFor();
  await capture('liquid-apps');
  const from = await tab(f,'apps').boundingBox(), to = await tab(f,'overview').boundingBox();
  await page.mouse.move(from.x+from.width/2,from.y+from.height/2);
  await page.mouse.down();
  await page.mouse.move(to.x+to.width/2,to.y+to.height/2,{steps:9});
  await page.mouse.up();
  await f.locator('.om-nav>button[data-om-view=overview][aria-current=page]').waitFor({state:'attached'});
  await f.locator('.status-panel [data-lg=card]>.pr-glass[data-glass-ready]').waitFor();
  assert.ok(await f.locator('#om-b-summary .lg-pane[data-glass-ready]').evaluate(el => parseFloat(getComputedStyle(el).borderTopLeftRadius)>=18));
  await capture('liquid');
  assert.ok(await f.locator('.om-topbar').evaluate(el => Math.abs(el.getBoundingClientRect().top) < 2));
  await f.locator('[data-kit-action=theme]').click();
  await f.locator('html[data-om-night=yes]').waitFor();
  assert.ok(await frostedDock(f));
  await capture('dark');
  await nav('settings');
  await f.locator('#om-appearance-open').click();
  await f.locator('[data-lg=om-theme] [role=radio][aria-checked=true]').filter({hasText:'深色'}).waitFor();
  await capture('dark-appearance');
  await f.locator('[data-lg=done] button').click();
  await openRow('[data-om-action=help]');
  await readyButton('#close-help');
  await capture('dark-help');
  await f.locator('#close-help').click();
  await f.locator('[data-om-action=help]:focus').waitFor();
  await openRow('[data-om-action=om-spl-status-open]');
  await f.locator('.ed-sources').waitFor();
  await capture('dark-spl');
  await f.locator('#om-diag-spl .ed-return button').click();
  await f.locator('[data-om-action=om-spl-status-open]:focus').waitFor();
  await nav('overview');
  await page.setViewportSize({width: 320, height: 710});
  await fits();
  await page.reload();
  await page.waitForSelector('[data-ui=liquid][data-engine=webgl2]');
  await page.getByRole('button', {name: '本机', exact: true}).click();
  await f.locator('#om-local-summary:not([hidden])').waitFor();
  await fits();
  await capture('local');
  await page.getByRole('button', {name: 'B 端', exact: true}).click();
  await f.locator('#server-panel').waitFor();
  await f.locator('#server-panel .lg-pane[data-glass-ready],#server-panel [data-lg=card]>.lg-pane[data-glass-ready]').first().waitFor();
  await fits();
  await capture('b-liquid');
  await nav('connection');
  await f.locator('[data-kit-switch="file-log-enabled"] [role=switch]').waitFor();
  assert.equal(await (await readyButton('#relay-save')).getAttribute('type'),'submit');
  await nav('settings');
  await f.locator('#appearance-open').click();
  await f.locator('#appearance-dialog [role=combobox]:focus').waitFor();
  await f.locator('#appearance-dialog [data-lg=done] [data-glass-ready]').waitFor();
  assert.ok(await f.locator('#appearance-dialog').evaluate(el=>el.scrollHeight <= el.clientHeight+1));
  await capture('b-appearance');
  await f.locator('#appearance-dialog [data-lg=done] button').click();
  await f.locator('#appearance-open:focus').waitFor();
  await openRow('#spl-open');
  await f.locator('#spl-dialog[open] .ed-sheet-body').waitFor();
  await readyButton('#save');
  await readyButton('#same');
  await readyButton('#spl-close');
  await fits();
  await f.locator('#spl-close').click();
  await f.locator('#spl-open:focus').waitFor();
  await f.locator('body').evaluate(b=>b.scrollTop=0);
  await f.locator('.edition-choices[data-glass-host] canvas').waitFor({state:'attached'});
  const track = f.locator('.edition-choices');
  await track.scrollIntoViewIfNeeded();
  const activeStyle = await track.locator('[value=liquid]').boundingBox();
  const nextStyle = await track.locator('[value=solid]').boundingBox();
  await page.mouse.move(activeStyle.x+activeStyle.width/2, activeStyle.y+activeStyle.height/2);
  await page.mouse.down();
  await page.mouse.move(nextStyle.x+nextStyle.width/2, nextStyle.y+nextStyle.height/2, {steps:12});
  await page.mouse.up();
  await page.waitForSelector('[data-ui=solid][data-engine=solid]');
  assert.equal(await f.locator('.pr-glass,[data-lg]').count(), 0);
  assert.equal(await f.locator('.edition-choices canvas').count(), 0);
  await f.locator('#appearance-open').waitFor();
  await nav('overview');
  await fits();
  await capture('b');
  assert.ok(await f.locator('.om-topbar').evaluate(el => Math.abs(el.getBoundingClientRect().top) < 2));
  const session = await page.context().newCDPSession(page);
  const reduce = {name:'prefers-reduced-motion',value:'reduce'};
  await session.send('Emulation.setEmulatedMedia',{features:[reduce,{name:'prefers-reduced-transparency',value:'reduce'}]});
  await page.setViewportSize({width:1366,height:900});
  await page.goto(offlineUrl+'?ui=liquid&bare=1');
  await page.waitForSelector('[data-ui=liquid][data-engine=solid]');
  assert.equal(await f.locator('html').evaluate(()=>window.__glRequests),0);
  assert.equal(await f.locator('[data-lg],.pr-glass,#om-liquid-glass-defs').count(),0);
  await session.send('Emulation.setEmulatedMedia',{features:[reduce]});
  await page.waitForSelector('[data-ui=liquid][data-engine=webgl2]');
  await f.locator('.lg-tabs [data-kit-page=overview]').waitFor();
  await f.locator('#om-b-summary .lg-pane[data-glass-ready]').waitFor();
  assert.equal(await f.locator('.status-panel').evaluate(el=>getComputedStyle(el).animationName),'none');
  await fits();
  await capture('desktop');
  await nav('settings');
  await f.locator('[data-lg=find] input').waitFor();
  await openRow('[data-om-action=about]');
  await readyButton('#close-about');
  await capture('desktop-about');
  await page.keyboard.press('Escape');
  await f.locator('[data-om-action=about]:focus').waitFor();
  await session.send('Emulation.setEmulatedMedia',{features:[]});
  const lost = await f.locator('html').evaluate(()=>{
    const extension = window.__testGlassContext?.getExtension('WEBGL_lose_context');
    extension?.loseContext();
    return !!extension;
  });
  if (lost) {
    await page.waitForSelector('[data-ui=liquid][data-engine=fallback]');
    await f.locator('#om-appearance-open').waitFor();
    assert.equal(await f.locator('[data-lg],.pr-glass').count(),0);
  }
  await page.close();
  const q = await load(390, 844, true, offlineUrl + '?ui=liquid&bare=1');
  await q.waitForSelector('[data-ui=liquid][data-engine=fallback]');
  const qf = q.frameLocator('iframe');
  assert.ok(await frostedDock(qf));
  await tab(qf, 'settings').click();
  await openRow('[data-om-action=om-spl-status-open]',qf);
  await qf.locator('.ed-sources').waitFor();
  assert.equal(await qf.locator('[data-kit-button]').count(),0);
  await qf.locator('#om-diag-spl .ed-return button').click();
  await qf.locator('[data-om-action=om-spl-status-open]:focus').waitFor();
  await qf.getByRole('radio', {name: '精简', exact: true}).click();
  await q.waitForSelector('[data-ui=solid][data-engine=solid]');
  await q.close();
  const pair = await load(1366, 960, false, 'http://127.0.0.1:4182/?compare=1');
  await pair.waitForSelector('[data-ui=solid][data-engine=solid]');
  await pair.waitForSelector('[data-ui=liquid][data-engine=webgl2]');
  for (const pane of await pair.locator('iframe.screen').all()) {
    const frame = pane.contentFrame();
    await frame.locator('#om-b-model').filter({hasText: 'Orbit'}).waitFor();
    await frame.locator('#om-updated').filter({hasText: /状态读取于/}).waitFor();
    await frame.locator('#om-b-battery').filter({hasText: '76%'}).waitFor();
  }
  assert.equal(await pair.locator('iframe.screen').count(), 2);
  await pair.screenshot({path: '.checks/ed-pair.png', animations: 'disabled'});
  const first = pair.frameLocator('iframe').first();
  await tab(first, 'settings').click();
  await first.getByRole('radio', {name: '液态玻璃', exact: true}).click();
  await pair.waitForSelector('.specimen:first-child[data-ui=liquid][data-engine=webgl2]');
  await pair.waitForSelector('.specimen:last-child[data-ui=solid][data-engine=solid]');
  await pair.close();
  assert.deepEqual(issues, []);
}
async function checkLegacy() {
  const p = await load(1366, 900, false, offlineUrl + '?mode=Full');
  const f = p.frameLocator('iframe');
  const host = name => p.getByRole(['Classic', 'Lite', 'Full'].includes(name) ? 'radio' : 'button', {name, exact: true}).first().click();
  const snap = async name => {
    await p.waitForTimeout(550);
    await p.screenshot({path: '.checks/' + name + '.png'});
  };
  const waitOverview = async () => {
    await f.locator('#om-updated').filter({hasText: /状态读取于/}).waitFor();
    await f.locator('#om-b-summary').waitFor();
  };

  await waitOverview();
  assert.equal(await f.getByText(/界面预览 · 所有状态均为示例数据|UI preview · all status values are sample data/).count(), 0);
  await f.locator('.status-panel > .pr-glass[data-glass-ready]').waitFor();
  await f.locator('.om-nav > .pr-glass[data-glass-ready]').waitFor();
  await snap('real-desktop');

  await p.emulateMedia({reducedMotion: 'reduce'});
  await host('预览选项');
  const dialog = p.getByRole('dialog');
  await dialog.waitFor();
  const flow = dialog.getByRole('switch', {name: '动态光影'});
  await flow.focus();
  await p.keyboard.press('Space');
  await p.waitForSelector('.sheet [role=switch][aria-checked=true]');
  await f.locator('html[data-preview-flow="false"]').waitFor();
  assert.equal(await f.locator('.pr-sky svg').evaluate(el => getComputedStyle(el).animationName), 'none');
  assert.equal(await f.locator('.pr-sky svg').evaluate(el => getComputedStyle(el).opacity), '0');
  await flow.click();
  await p.waitForSelector('.sheet [role=switch][aria-checked=false]');
  await p.keyboard.press('Escape');
  await dialog.waitFor({state: 'hidden'});
  await p.emulateMedia({reducedMotion: 'no-preference'});
  await f.locator('body').evaluate(() => document.fonts.ready);
  await f.locator('body').evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await f.locator('#om-overview').evaluate(el => new Promise(resolve => {
    if (getComputedStyle(el).transform === 'none') return resolve();
    el.addEventListener('animationend', () => resolve(), {once: true});
  }));

  const geometry = () => f.locator('#om-overview .dashboard-grid > .panel:visible').evaluateAll(cards =>
    cards.map(el => {
      const rect = el.getBoundingClientRect();
      return [el.id, Math.round(rect.left + window.scrollX), Math.round(rect.top + window.scrollY), el.offsetWidth, el.offsetHeight, ...Array.from(el.querySelectorAll('[id]'), node => node.id)];
    })
  );
  const g = await geometry();
  assert.ok(g.length >= 7);
  for (const id of ['#om-health-time', '#om-request-kind', '#om-b-model', '#om-b-brand', '#om-b-device', '#om-b-product', '#om-b-soc', '#om-b-relay-id', '#om-b-battery', '#om-keymint', '#om-soter', '#om-scope-count', '#om-version', '#om-route']) {
    await f.locator(id).waitFor({state: 'attached'});
  }
  await host('Classic');
  await p.waitForSelector('[data-engine=classic]');
  assert.deepEqual(await geometry(), g);
  await host('Lite');
  await p.waitForSelector('[data-engine=css]');
  assert.deepEqual(await geometry(), g);
  await host('Full');
  await f.locator('.status-panel > .pr-glass[data-glass-ready]').waitFor();
  const fullRadio = p.getByRole('radio', {name: 'Full', exact: true}).first();
  await fullRadio.focus();
  await p.keyboard.press('ArrowLeft');
  await p.waitForSelector('[data-engine=css]');
  const liteRadio = p.getByRole('radio', {name: 'Lite', exact: true}).first();
  await liteRadio.focus();
  await p.keyboard.press('ArrowRight');
  await p.waitForSelector('[data-engine=webgl2]');
  await f.locator('.status-panel > .pr-glass[data-glass-ready]').waitFor();
  assert.equal(await f.locator('#om-overview').evaluate(el => !el.hidden && !!el.getClientRects().length), true);

  await host('本机');
  await f.locator('#om-updated').filter({hasText: /状态读取于/}).waitFor();
  await f.locator('#om-local-summary').waitFor();
  assert.equal(await f.locator('#om-local-summary').evaluate(el => el.hidden), false);
  assert.equal(await f.locator('#om-b-summary').evaluate(el => el.hidden), true);
  await snap('real-local');
  await host('中继');
  await waitOverview();

  await p.setViewportSize({width: 390, height: 844});
  await snap('real-mobile');
  await host('预览选项');
  const mobileDialog = p.getByRole('dialog');
  await mobileDialog.waitFor();
  await snap('minimal-options');
  await p.keyboard.press('Escape');
  await mobileDialog.waitFor({state: 'hidden'});
  for (const width of [390, 320]) {
    await p.setViewportSize({width, height: 844});
    await p.waitForTimeout(120);
    assert.equal(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    assert.equal(await f.locator('html').evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
  }
  await p.setViewportSize({width: 390, height: 844});
  await p.waitForTimeout(120);
  await f.locator('#om-refresh').click();
  await f.locator('#om-refresh[aria-busy=false]').waitFor();
  await f.locator('#om-updated').filter({hasText: /状态读取于/}).waitFor();
  await f.locator('#om-theme-toggle').click();
  await p.waitForSelector('html[data-theme=dark]');
  await snap('real-dark');
  await f.locator('#om-theme-toggle').click();
  await p.waitForSelector('html[data-theme=light]');

  const d0 = await f.locator('.om-nav [data-om-view=overview]').boundingBox();
  const d1 = await f.locator('.om-nav [data-om-view=apps]').boundingBox();
  assert.ok(d0 && d1);
  await p.mouse.move(d0.x + d0.width / 2, d0.y + Math.min(30, d0.height / 2));
  await p.mouse.down();
  await p.mouse.move(d1.x + d1.width / 2, d1.y + Math.min(30, d1.height / 2), {steps: 8});
  await p.mouse.up();
  await f.locator('#om-app-search-region:not([hidden])').waitFor();
  await f.locator('.card[data-package="com.example.chat"]').waitFor();
  await snap('real-apps');

  await f.locator('#om-app-search').fill('chat');
  await f.locator('.card[data-package="com.example.chat"]').click();
  await f.locator('#om-detail-back').waitFor();
  await f.locator('#om-detail-back').click();
  assert.equal(await f.locator('#om-app-search').inputValue(), 'chat');

  await f.locator('.om-nav [data-om-view=settings]').click();
  await f.locator('#om-appearance-open').waitFor();
  await snap('real-settings');
  await f.locator('[data-om-action=help]').click();
  await f.locator('#help-dialog').waitFor();
  await f.locator('#close-help').click();

  await host('B 端');
  await f.locator('#runtime-time').filter({hasText: /状态读取于/}).waitFor();
  assert.equal(await f.getByText(/界面预览 · 所有状态均为示例数据|UI preview · all status values are sample data/).count(), 0);
  await snap('real-b');
  await f.locator('[data-view=connection]').click();
  for (const id of ['#relay-server', '#relay-device', '#relay-token', '#file-log-enabled', '#logcat-enabled']) {
    await f.locator(id).waitFor({state: 'attached'});
  }
  await f.locator('[data-view=settings]').click();
  await f.locator('#spl-open').click();
  for (const id of ['#system', '#boot', '#vendor', '#osversion', '#spl-floor', '#spl-applied']) {
    await f.locator(id).waitFor({state: 'attached'});
  }

  const q = await load(320, 680, true, offlineUrl + '?mode=Full');
  await q.waitForSelector('[data-engine=fallback]');
  await q.frameLocator('iframe').locator('.om-nav [data-om-view=settings]').click();
  await q.frameLocator('iframe').locator('#om-appearance-open').waitFor();
  await q.screenshot({path: '.checks/fallback-320.png', animations: 'disabled'});
  assert.deepEqual(issues, []);

  const live = await load(1366, 900, false, 'http://127.0.0.1:4182/?mode=Full');
  const liveFrame = live.frameLocator('iframe');
  await liveFrame.locator('#om-updated').filter({hasText: /状态读取于/}).waitFor();
  await liveFrame.locator('.om-nav').waitFor();
  await liveFrame.locator('.status-panel > .pr-glass[data-glass-ready]').waitFor();
  assert.equal(await live.locator('.studio').getAttribute('data-engine'), 'webgl2');
  for (const width of [287, 768, 1024, 1440]) {
    await live.setViewportSize({width, height: 844});
    await live.waitForTimeout(120);
    assert.equal(await live.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    const frame = await live.locator('.frame').boundingBox();
    const stage = await live.locator('.stage').boundingBox();
    assert.ok(frame && stage && frame.x >= -0.5 && frame.x + frame.width <= width + 0.5);
    if (width > 850) {
      const title = await live.locator('.desk h1').boundingBox();
      const radio = await live.locator('.desk .modes').boundingBox();
      const desk = await live.locator('.desk').boundingBox();
      assert.ok(title && radio && desk && title.width <= desk.width + 1 && radio.width <= desk.width + 1);
    }
  }
  assert.deepEqual(issues, []);
  await p.close();
  await q.close();
  await live.close();
}

try {
  if (!process.argv.includes('--editions-only')) await checkLegacy();
  await checkEditions();
  console.log('Offline A/B WebUI, solid/liquid switch, comparison, fallback, loopback: OK');
} finally {
  await browser.close();
}
