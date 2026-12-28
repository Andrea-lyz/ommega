// Page changes that follow the dock, and a dock that stays put while the
// on-screen keyboard animates. Both only animate compositor properties.

// glass-lens SPRINGS.slide: the incoming page settles on the lens's own curve.
const SLIDE = {omega: 14, zeta: 0.75};
const SHIFT = 24;
// With the liquid lens, the outgoing page leaves while the lens travels and the
// views swap near its landing, where one slower frame is least visible.
const LEAD = 150;
const FADE_IN = 200;
// Bridge commands and glass control mounting wait this long after the swap.
const SETTLE = 300;
const PAGES = '.om-content, body > :is(#om-app-search-region,#om-global-scope-slot,#om-app-operations,#apps-list)';

/** A spring's step response (from rest, critically damped or less) as CSS linear() easing. */
export function springEasing({omega, zeta}, tolerance = 0.002, steps = 40) {
  const decay = zeta * omega;
  const wd = omega * Math.sqrt(1 - zeta * zeta);
  const at = t => 1 - Math.exp(-decay * t) * (Math.cos(wd * t) + decay / wd * Math.sin(wd * t));
  const seconds = Math.log(Math.hypot(1, decay / wd) / tolerance) / decay;
  const points = Array.from({length: steps + 1}, (_, i) => i === steps ? 1 : +at(seconds * i / steps).toFixed(4));
  return {easing: `linear(${points.join(',')})`, duration: Math.round(seconds * 1000)};
}

function hold(ms) {
  const until = performance.now() + ms;
  if (!(Number(globalThis.ommegaMotionUntil) > until)) globalThis.ommegaMotionUntil = until;
}

export function installPageTransition(nav) {
  const reduce = matchMedia('(prefers-reduced-motion: reduce)');
  const spring = CSS.supports('animation-timing-function', 'linear(0, 1)') ? springEasing(SLIDE) : {easing: 'cubic-bezier(.2,.8,.2,1)', duration: 420};
  const content = document.querySelector('.om-content');
  let leaving = null;
  let entering = [];
  let after = null;
  let afterTimer = 0;

  // A tapped dock button would take focus. With an app list on the page that
  // focus change restyles every row content-visibility had skipped: 60-70 ms
  // on the A test device, in the tap's own task. Keyboard focus is unchanged,
  // and a field being edited still loses focus to the dock as before.
  nav.addEventListener('mousedown', event => {
    if (!document.activeElement?.matches?.(TYPING)) event.preventDefault();
  });

  // A view the transition brought in skips the shell's own enter keyframes;
  // they apply again to later, non-dock entries once it is hidden.
  new MutationObserver(records => {
    for (const {target} of records) if (target.hidden && target.hasAttribute('data-om-entered')) target.removeAttribute('data-om-entered');
  }).observe(content, {subtree: true, attributes: true, attributeFilter: ['hidden']});

  function settle(run) {
    clearTimeout(afterTimer);
    after = run || null;
    if (!after) return;
    const wait = Math.max(0, (Number(globalThis.ommegaMotionUntil) || 0) - performance.now());
    afterTimer = setTimeout(() => { const next = after; after = null; next?.(); }, wait + 16);
  }
  function stop() {
    for (const animation of entering) animation.cancel();
    entering = [];
  }
  function land() {
    if (!leaving) return;
    const current = leaving;
    leaving = null;
    clearTimeout(current.timer);
    current.run();
  }

  /**
   * `commit` swaps the views (the shell's own route), `then` runs after the
   * motion, for work such as the URL. A newer change supersedes `then`.
   * `lead: false` swaps at once, for a change no tap on the dock started; the
   * dock then drops a tab it was still travelling to (kit.jsx).
   */
  function go(to, commit, then, {lead: leads = true} = {}) {
    land();
    stop();
    if (!leads) nav.dispatchEvent(new Event('om-page-return'));
    const from = Number(nav.dataset.active);
    const dir = Math.sign(to - from);
    if (!dir || !Number.isFinite(from) || reduce.matches || document.hidden) {
      commit();
      settle(then);
      return;
    }
    const lead = leads && nav.hasAttribute('data-lg-dock') ? LEAD : 0;
    hold(lead + SETTLE);
    const swap = exits => {
      commit();
      for (const view of content.querySelectorAll('.om-view:not([hidden])')) view.setAttribute('data-om-entered', '');
      for (const page of document.querySelectorAll(PAGES)) {
        entering.push(page.animate([{transform: `translateX(${dir * SHIFT}px)`}, {transform: 'none'}], {duration: spring.duration, easing: spring.easing}));
        entering.push(page.animate([{opacity: 0}, {opacity: 1}], {duration: FADE_IN, easing: 'cubic-bezier(.2,.8,.2,1)'}));
      }
      // Same task as the first incoming keyframe: the old view never shows again.
      for (const animation of exits) animation.cancel();
      for (const animation of entering) animation.finished.then(() => { entering = entering.filter(a => a !== animation); }, () => {});
      hold(SETTLE);
      settle(then);
    };
    if (!lead) {
      swap([]);
      return;
    }
    const exits = [...document.querySelectorAll(PAGES)].map(page => page.animate(
      [{opacity: 1, transform: 'none'}, {opacity: 0, transform: `translateX(${-dir * SHIFT / 2}px)`}],
      {duration: lead, easing: 'cubic-bezier(.4,0,1,1)', fill: 'forwards'}));
    leaving = {run: () => swap(exits), timer: setTimeout(land, lead)};
  }

  addEventListener('pagehide', () => { land(); stop(); clearTimeout(afterTimer); }, {once: true});
  return {go, hold};
}

const TYPING = 'input:not([type=checkbox],[type=radio],[type=button],[type=submit],[type=reset],[type=range],[type=color],[type=file],[type=image],[type=hidden]),textarea,[contenteditable]:not([contenteditable=false])';

/**
 * Android resizes the WebView on every frame of the keyboard animation, at
 * a lower rate than the keyboard itself. A bottom-anchored dock follows each
 * step behind the keyboard. While text is edited, keep it at its resting
 * position instead: the keyboard slides over it and back.
 */
export function installKeyboardDock(nav) {
  const phone = matchMedia('(max-width:760px)');
  let width = innerWidth;
  let rest = innerHeight;
  let pinned = false;
  let check = 0;

  function unpin() {
    if (!pinned) return;
    pinned = false;
    nav.removeAttribute('data-om-pinned');
    nav.style.removeProperty('--om-dock-rest-top');
  }
  function pin() {
    if (pinned || !phone.matches || getComputedStyle(nav).position !== 'fixed') return;
    const box = nav.getBoundingClientRect();
    // Only a dock along the bottom edge; the wide layout uses a side rail.
    if (!box.height || innerHeight - box.bottom > box.height) return;
    pinned = true;
    nav.style.setProperty('--om-dock-rest-top', `${Math.round(box.top + Math.max(0, rest - innerHeight))}px`);
    nav.setAttribute('data-om-pinned', '');
  }
  const typing = () => document.activeElement?.matches?.(TYPING) && !document.activeElement.disabled && !document.activeElement.readOnly;

  document.addEventListener('focusin', event => {
    if (event.target.matches?.(TYPING)) pin();
  }, true);
  document.addEventListener('focusout', () => {
    cancelAnimationFrame(check);
    // Focus can move between fields; a keyboard that is already gone needs no resize to unpin.
    check = requestAnimationFrame(() => { if (!typing() && innerHeight >= rest - 1) unpin(); });
  }, true);
  addEventListener('resize', () => {
    if (innerWidth !== width) {
      width = innerWidth;
      rest = innerHeight;
      unpin();
      if (typing()) pin();
      return;
    }
    if (!pinned) {
      rest = Math.max(rest, innerHeight);
      return;
    }
    if (innerHeight >= rest - 1 && !typing()) unpin();
  }, {passive: true});
}
