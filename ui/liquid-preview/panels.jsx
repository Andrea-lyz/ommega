import {createRoot} from 'react-dom/client';
import {Activity, AppWindow, BookOpenCheck, ChevronLeft, ClipboardList, Layers, SlidersHorizontal} from 'lucide-react';
import materialSheet from './material-sheet.css';

const text = (zh,en) => document.documentElement.lang.startsWith('zh') ? zh : en;
const destinations = {
  automation:['om-automation-page','om-automation-open'],
  diagnostics:['om-diagnostics','om-diagnostics-open'],
  'diag-spl':['om-diag-spl','om-spl-status-open']
};

function Help({note}) {
  const entries = [
    [Activity, text('查看请求与连接','Requests and connections'), text('最近请求只说明上一次的结果。使用中继时，当前连接状态请看「B 端概览」。','The latest request is a past result. In relay mode, check the B-side overview for the current connection.')],
    [AppWindow, text('查找应用','Find an app'), text('在「应用」里输入名称或包名。打开「应用操作」旁的菜单，可以排序或添加系统应用。','Search Apps by name or package. Open the App actions menu to sort the list or add a system app.')],
    [BookOpenCheck, text('调整作用域与策略','Change scope and policies'), text('全局作用域关闭时，以每个应用的开关为准。点应用进入详情，接管模式只能选一项。返回列表后会保留搜索词。','When global scope is off, each app uses its own switch. Open an app and choose one mode. Your search stays in place when you go back.')],
    [SlidersHorizontal, text('切换风格与语言','Switch style and language'), text('在「设置」中选择「精简」或「液态玻璃」。要更改语言或深浅主题，请打开「语言与外观」。','Choose Solid or Liquid Glass in Settings. Open Language and appearance to change the language or theme.')],
    [ClipboardList, text('保存与诊断','Saving and diagnostics'), text('有「保存」按钮时，修改后点保存；即时生效的设置请等状态更新。打开「诊断与支持」可查看日志状态和分项检查。','If a sheet has a Save button, use it to apply edits. For automatic saves, wait for the status to update. Diagnostics and support shows logging status and individual checks.')],
    [Layers, text('核对 SPL 来源','Compare SPL sources'), text('「SPL 来源与差异」只对比已发布的数据。缓存不是实时读数，缺失值显示为未知，不代表一致或不一致。','SPL sources and differences compares published data only. Cached values are snapshots, not live readings. Unknown is neither a match nor a mismatch.')]
  ];
  return <>{note && <p className="ed-help-note">{note}</p>}
    <dl className="ed-help">{entries.map(([Icon,title,body]) => <div key={title}><dt><Icon aria-hidden="true" size={18}/>{title}</dt><dd>{body}</dd></div>)}</dl></>;
}

function prepareSheets(settings, helpNote) {
  for (const opener of settings.querySelectorAll('button[data-om-action]')) {
    const sheet = document.getElementById(opener.dataset.omAction + '-dialog');
    if (!sheet?.matches('md-dialog')) continue;
    opener.id ||= 'ed-open-' + opener.dataset.omAction;
    sheet.dataset.omReturnFocus = opener.id;
  }
  const help = document.querySelector('#help-dialog .help-content');
  if (help) {
    const headline = document.querySelector('#help-dialog [slot=headline]');
    headline.removeAttribute('data-i18n');
    headline.textContent = text('使用帮助','Help');
    settings.querySelector('[data-om-action=help] small').textContent = text('应用、界面风格与诊断','Apps, appearance and diagnostics');
    createRoot(help).render(<Help note={helpNote}/>);
  }
  // The Material header, scrim, close button and scroller live inside its shadow root.
  const styleSheet = el => {
    const root = el.shadowRoot;
    if (!root || root.querySelector('[data-ed-sheet]')) return;
    const style = document.createElement('style');
    style.dataset.edSheet = '';
    style.textContent = materialSheet;
    root.append(style);
  };
  document.querySelectorAll('md-dialog').forEach(styleSheet);
  document.addEventListener('opened', e => { if (e.target.matches?.('md-dialog')) styleSheet(e.target); },true);
  const policy = document.getElementById('ommega-capability-dialog');
  const footer = policy?.querySelector('.ommega-auth-policy-content > .ommega-auth-actions');
  if (footer) policy.append(footer);
  for (const term of document.querySelectorAll('md-dialog#about-dialog .sheet-facts dt')) {
    if (term.textContent.trim() === 'Module') term.textContent = text('模块','Module');
    if (term.textContent.trim() === 'Version') term.textContent = text('版本','Version');
  }
  // Keep the B form fields in their original order, with just one scrolling area.
  const end = document.querySelector('#spl-dialog #spl-close')?.parentElement;
  if (end) {
    const scroll = document.createElement('div');
    scroll.className = 'ed-sheet-body';
    const heading = document.getElementById('spl-title');
    while (heading.nextElementSibling && heading.nextElementSibling !== end) scroll.append(heading.nextElementSibling);
    end.before(scroll);
  }
}

const fields = ['system','boot','vendor','os_version'];
// These identifiers are the display keys in both languages. If a future row
// changes shape, leave the entire original presentation untouched.
function sourceLine(row) {
  const line = row.querySelector('strong')?.textContent.trim();
  if (!line?.startsWith('· ')) return;
  const [label,...values] = line.slice(2).split(/(?:[：:]\s*| · )(?=(?:system|boot|vendor|os_version)=)/);
  if (values.length !== fields.length || values.some((v,i) => !v.startsWith(fields[i]+'='))) return;
  const parts = label.trim().match(/^(.+?)\s*[（(](.+)[）)]$/);
  return {title:parts ? parts[1] : label, note:parts?.[2], values:values.map((v,i) => v.slice(fields[i].length+1))};
}

function layoutSources(summary) {
  const [verdict,...rows] = summary.querySelectorAll('.om-diag-row');
  if (!verdict || !rows.length) return;
  const sources = rows.map(sourceLine);
  if (sources.some(row => !row)) return;
  const title = verdict.querySelector('strong');
  const result = title?.textContent.match(/^([?\u2713\u26a0])\s+([^：:]+)[：:]\s*([^\s（]+)(.*)$/s);
  if (result) {
    const state = document.createElement('b');
    state.className = 'ed-verdict';
    state.dataset.mark = result[1];
    state.textContent = result[3];
    title.replaceChildren(result[2],state);
    const detail = result[4].trim().replace(/^·\s*/, '');
    if (detail) {
      const explanation = document.createElement('span');
      explanation.textContent = detail;
      title.after(explanation);
    }
  }
  const item = document.createElement('li');
  const table = document.createElement('table');
  table.className = 'ed-sources';
  const names = ['System','Boot','Vendor',text('OS 版本','OS version')];
  const legend = document.createElement('span');
  legend.textContent = text('— 表示未知','— means unknown');
  table.createCaption().append(text('来源对照','Compare sources'),legend);
  const head = table.createTHead().insertRow();
  for (const name of [text('来源','Source'),...names]) {
    const th = document.createElement('th');
    th.scope = 'col'; th.textContent = name; head.append(th);
  }
  for (const source of sources) {
    const body = table.createTBody();
    const row = body.insertRow();
    const title = document.createElement('th');
    title.scope = 'row'; title.textContent = source.title; row.append(title);
    const notes = source.note ? [source.note] : [];
    source.values.forEach((entry,i) => {
      const cell = row.insertCell();
      cell.dataset.field = names[i];
      const [value,...meta] = entry.split(' ');
      if (value === 'unknown') {
        cell.textContent = '—';
        cell.className = 'ed-unknown';
        cell.setAttribute('aria-label',text('未知','Unknown'));
      } else { cell.textContent = value; table.classList.add('ed-populated'); }
      if (meta.length) notes.push(names[i] + ' ' + meta.join(' '));
    });
    if (notes.length) {
      const cell = body.insertRow().insertCell();
      cell.colSpan = 5;
      cell.textContent = notes.join('\n');
    }
  }
  item.append(table);
  summary.replaceChildren(verdict,item);
}

function prepareSources(page) {
  const heading = page.querySelector('h1');
  heading.textContent = text('SPL 来源与差异','SPL sources and differences');
  const tag = document.createElement('span');
  tag.className = 'ed-readonly'; tag.textContent = text('只读','Read-only');
  heading.append(tag);
  const summary = page.querySelector('#om-diag-spl-summary');
  new MutationObserver(() => layoutSources(summary)).observe(summary,{childList:true});
  layoutSources(summary);
}

function prepareDiagnostics(page) {
  const sync = () => {
    const hint = page.querySelector('#om-diag-unlock-note');
    const guide = text('完成复现后点击上面的按钮解锁。','After reproducing, tap the button above to unlock.');
    hint?.toggleAttribute('data-ed-guide',hint.textContent.trim() === guide);
    const line = page.querySelector('#om-diag-version');
    if (!line || line.firstElementChild) return;
    const parts = line.textContent.match(/^(.+?)[:：]\s*name=(.*?)\s+versionCode=(\d+)$/s);
    if (!parts) return;
    const name = document.createElement('strong');
    name.textContent = parts[2];
    const number = document.createElement('span');
    number.textContent = text('版本号 ','Build ') + parts[3];
    line.replaceChildren(parts[1],name,number);
  };
  new MutationObserver(sync).observe(page,{childList:true,subtree:true});
  sync();
}

export function mountPanels(settings, helpNote) {
  prepareSheets(settings, helpNote);
  if (settings.id !== 'om-settings') return;
  let origin;
  const goBack = () => document.querySelector('.om-nav > button[data-om-view=settings]').click();
  document.addEventListener('click', e => {
    const opener = e.target.closest?.('#om-settings button[data-om-action]');
    if (opener) origin = {opener,top:document.body.scrollTop};
    // An already-selected GlassTabs radio doesn't emit onValueChange again.
    if (destinations[document.body.dataset.omView] && e.target.closest?.('.lg-tabs [role=radio]')?.querySelector('[data-kit-page=settings]')) goBack();
  },true);
  let previous;
  const route = () => {
    const name = document.body.dataset.omView;
    if (previous === name) return;
    const from = destinations[previous];
    previous = name;
    if (name === 'settings' && from) {
      const trigger = settings.querySelector(`[data-om-action="${from[1]}"]`);
      if (trigger) requestAnimationFrame(() => {
        if (settings.hidden) return;
        if (origin?.opener === trigger) document.body.scrollTop = origin.top;
        trigger.focus({preventScroll:true});
        const rect = trigger.getBoundingClientRect();
        if (rect.top < 8 || rect.bottom > innerHeight-100) trigger.scrollIntoView({block:'center',behavior:'instant'});
      });
    }
    const destination = destinations[name];
    if (!destination) return;
    const page = document.getElementById(destination[0]);
    if (!page || page.hidden) return;
    if (!page.querySelector('.ed-return')) {
      const slot = document.createElement('div');
      slot.className = 'ed-return';
      page.prepend(slot);
      createRoot(slot).render(<button type="button" className="back-button" onClick={goBack}><ChevronLeft aria-hidden="true" size={18}/>{text('返回设置','Back to settings')}</button>);
      if (name === 'diag-spl') prepareSources(page);
      if (name === 'diagnostics') prepareDiagnostics(page);
    }
    document.body.scrollTop = document.scrollingElement.scrollTop = 0;
    requestAnimationFrame(() => { if (!page.hidden) page.querySelector('.ed-return button')?.focus({preventScroll:true}); });
  };
  new MutationObserver(route).observe(document.body,{attributes:true,attributeFilter:['data-om-view']});
  route();
}
