// The keyboard: the focus is always visible and nothing holds it.

/** Runs in the page: what has the focus, and whether a reader can see that. */
export function focused() {
  const element = document.activeElement;
  if (!element || element === document.body) return null;
  if (!element.dataset.stop) element.dataset.stop = String((window.stops = (window.stops ?? 0) + 1));
  const name = (element.getAttribute('aria-label') || element.textContent || element.tagName).trim();
  const box = element.getBoundingClientRect();
  const style = getComputedStyle(element);
  const outline =
    style.outlineStyle !== 'none' &&
    parseFloat(style.outlineWidth) > 0 &&
    !/, 0\)$/.test(style.outlineColor);
  // The middle of the part in the window: a long table is taller than that.
  const middle = (from, to, end) => (Math.max(from, 0) + Math.min(to, end)) / 2;
  const at = document.elementFromPoint(
    middle(box.left, box.right, window.innerWidth),
    middle(box.top, box.bottom, window.innerHeight),
  );
  return {
    stop: element.dataset.stop,
    name: `${element.tagName.toLowerCase()} "${name.slice(0, 40)}"`,
    href: element.getAttribute('href') ?? '',
    seen: box.width > 1 && box.height > 1 && !!at && (element.contains(at) || at.contains(element)),
    marked: outline || style.boxShadow !== 'none',
  };
}

/** Presses Tab and gives back what has the focus then. */
export async function tab(page, where, problems) {
  await page.keyboard.press('Tab');
  const now = await page.evaluate(focused);
  if (now && !now.seen) problems.push(`${where}: the focus is on ${now.name}, which is not in view`);
  if (now && !now.marked) problems.push(`${where}: the focus cannot be seen on ${now.name}`);
  return now;
}

/** Tabs through the page until the focus is back where it began. */
export async function walk(page, where, problems) {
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
