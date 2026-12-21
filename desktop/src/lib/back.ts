// The phone's back key and gesture (Android, an iPad's edge swipe).
//
// Left alone, back from a page with no earlier page closes the app. So while Tiffin runs, a few history entries (guards) sit above the
// page's first one, and each back press steps down one and lands on the page. A press closes the newest open layer (a dialog, a menu, a
// detail view, the menu sheet); with none open it goes to the start tab; on the start tab it asks for a second press before leaving. Layers
// are plain callbacks, not history entries: closing one with its X, a tap outside or Esc touches no history, so nothing falls out of step.
//
// Guards are only ever pushed from inside a tap. Chromium (Android's WebView too) lets the back key step through entries pushed in a tap or
// key handler, but a push with no gesture (at startup, from a timer, from the popstate handler) makes the entry before it skippable, and the
// next back press then leaves the app. So a tap tops the guards up, a back press spends one and pushes nothing, and several are kept so a
// run of presses with no tap between them (close a sheet, close the one under it, go to the start tab) never reaches the end.

const layers: (() => void)[] = [];

/** Register what back should close first. Call the returned function when that thing goes away (a component's effect cleanup). */
export function pushLayer(close: () => void): () => void {
  const layer = () => close();
  layers.push(layer);
  return () => {
    const i = layers.indexOf(layer);
    if (i >= 0) layers.splice(i, 1);
  };
}

const GUARDS = 6;
/** which guard the page is on: 1 to GUARDS, or 0 for the page's first entry (and for a page never guarded) */
const depth = (): number => history.state?.tiffinGuard ?? 0;

/**
 * Start handling back on a phone. `toStart` goes to the tab Tiffin starts on and says whether it had to move; `hint` tells the person that
 * a second press leaves. Returns the function that stops it.
 */
export function armBack(toStart: () => boolean, hint: () => void): () => void {
  const phone = matchMedia('(pointer: coarse), (max-width: 720px)');
  let at = depth();
  let spending = 0; // history.go() steps this code made itself: their popstate is not a back press
  // shortcut: nothing is guarded before the first tap, so a press right after launch leaves; guarding earlier takes a push with no gesture, which breaks every later press
  const topUp = () => {
    if (!phone.matches) return;
    for (let n = depth(); n < GUARDS; n++) history.pushState({ tiffinGuard: n + 1 }, '');
    at = GUARDS;
  };
  const popped = () => {
    const n = depth();
    const step = spending > 0;
    if (step) spending--;
    const forward = n >= at; // a browser's Forward button, or the page's own hash: nothing to close
    at = n;
    if (step || forward || !phone.matches) return;
    const top = layers[layers.length - 1];
    if (top) top();
    else if (!toStart()) {
      // the start tab, nothing open: spend the spare guards now, so the next press (with no tap before it) is the one that leaves
      if (n) { spending++; at = 0; history.go(-n); }
      hint();
    }
  };
  addEventListener('click', topUp, true);
  addEventListener('popstate', popped);
  return () => {
    removeEventListener('click', topUp, true);
    removeEventListener('popstate', popped);
  };
}
