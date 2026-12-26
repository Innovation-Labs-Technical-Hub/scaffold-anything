// The keyboard: the focus is always visible and nothing holds it.

/** What Tab should reach, if it can be seen and is not switched off. */
const reachable =
  'a[href], button, input, select, textarea, summary, iframe, [tabindex], [contenteditable]';

/** Runs in the page: what has the focus, and whether a reader can see that. */
export function focused() {
  const element = document.activeElement;
  // What an element draws to mark the focus: nothing, an outline, a shadow.
  const look = (of) => {
    const { outlineStyle, outlineWidth, outlineColor, outlineOffset, boxShadow } =
      getComputedStyle(of);
    const outline =
      outlineStyle !== 'none' && parseFloat(outlineWidth) > 0 && !/, 0\)$/.test(outlineColor);
    return [
      outline ? `${outlineStyle} ${outlineWidth} ${outlineColor} ${outlineOffset}` : '',
      boxShadow === 'none' ? '' : boxShadow,
    ].join('|');
  };
  const nameOf = (of) => {
    const name = of.getAttribute('aria-label') || of.textContent || of.tagName;
    return `${of.tagName.toLowerCase()} "${name.trim().slice(0, 40)}"`;
  };
  // The one the focus just left shows how it looks without it.
  const left = window.marked;
  let unmarked = '';
  if (left && left.element !== element && left.element.isConnected) {
    if (look(left.element) === left.look) unmarked = nameOf(left.element);
    window.marked = undefined;
  }
  if (!element || element === document.body) return { unmarked };
  if (!element.dataset.stop) element.dataset.stop = String((window.stops = (window.stops ?? 0) + 1));
  const box = element.getBoundingClientRect();
  const now = look(element);
  window.marked = { element, look: now };
  // The middle of the part in the window: a long table is taller than that.
  const middle = (from, to, end) => (Math.max(from, 0) + Math.min(to, end)) / 2;
  const at = document.elementFromPoint(
    middle(box.left, box.right, window.innerWidth),
    middle(box.top, box.bottom, window.innerHeight),
  );
  return {
    stop: element.dataset.stop,
    name: nameOf(element),
    unmarked,
    href: element.getAttribute('href') ?? '',
    seen: box.width > 1 && box.height > 1 && !!at && (element.contains(at) || at.contains(element)),
    marked: now !== '|',
  };
}

/** Presses Tab and gives back what has the focus then. */
export async function tab(page, where, problems) {
  await page.keyboard.press('Tab');
  const found = await page.evaluate(focused);
  if (found.unmarked) {
    problems.push(`${where}: the focus cannot be seen on ${found.unmarked}`);
  }
  const now = found.stop ? found : null;
  if (now && !now.seen) problems.push(`${where}: the focus is on ${now.name}, which is not in view`);
  if (now && !now.marked) problems.push(`${where}: the focus cannot be seen on ${now.name}`);
  return now;
}

/** Runs in the page: what Tab should reach and the walk never did. */
function missed(selector) {
  return [...document.querySelectorAll(selector)]
    .filter(
      (element) =>
        !element.dataset.stop &&
        element.tabIndex >= 0 &&
        !element.matches(':disabled, input[type="hidden"], input[type="radio"]:not(:checked)') &&
        !element.closest('[inert]') &&
        element.checkVisibility({ visibilityProperty: true }),
    )
    .map((element) => element.outerHTML.slice(0, 80));
}

/** Tabs through the page until the focus is back where it began. */
export async function walk(page, where, problems) {
  const stops = await round(page, where, problems);
  const never = await page.evaluate(missed, reachable);
  if (never.length) {
    problems.push(`${where}: the keyboard does not reach ${never.length}, first ${never[0]}`);
  }
  return stops;
}

async function round(page, where, problems) {
  const seen = new Set();
  for (let step = 0; step < 500; step += 1) {
    const now = await tab(page, where, problems);
    if (!now) {
      if (seen.size) return seen.size;
      continue;
    }
    if (seen.has(now.stop)) {
      if (now.stop === '1') return seen.size;
      problems.push(`${where}: the focus is trapped at ${now.name}`);
      return seen.size;
    }
    seen.add(now.stop);
  }
  problems.push(`${where}: the focus does not come to an end`);
  return seen.size;
}

/** Tabs until what has the focus satisfies `wanted`, and fails when it never does. */
export async function tabTo(page, where, problems, wanted, what) {
  for (let step = 0; step < 300; step += 1) {
    const now = await tab(page, where, problems);
    if (now && wanted(now)) return true;
  }
  problems.push(`${where}: the keyboard does not reach ${what}`);
  return false;
}
