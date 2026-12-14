import {installRenderer} from './renderer';

const preference = 'ommega.ui.edition';
// Both shells load this module after their native controller; missing assets leave the native UI in place.
if (document.getElementById('om-editions-css')?.sheet && document.querySelector('.om-nav') && document.querySelector('#om-settings,#settings-view')) {
  const apply = installRenderer({choose(edition) {
    try { localStorage.setItem(preference, edition); } catch { /* This WebView only keeps the in-memory choice. */ }
    show(edition);
  }});
  function show(edition) {
    apply({edition, mode:edition === 'liquid' ? 'Full' : 'Solid'});
  }
  let initial;
  try { initial=localStorage.getItem(preference); } catch { /* Storage may be disabled. */ }
  show(initial === 'liquid' ? 'liquid' : 'solid');
}
