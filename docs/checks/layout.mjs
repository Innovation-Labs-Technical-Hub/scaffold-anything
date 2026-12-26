// What a reader of a narrow screen would miss: text that is cut off, or a page
// that scrolls sideways. A table or a code block may scroll inside itself.

/** Runs in the page. */
export function layoutProblems() {
  const problems = [];
  const root = document.documentElement;
  if (root.scrollWidth > root.clientWidth) {
    problems.push(`the page scrolls sideways: ${root.scrollWidth}px wide`);
  }
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const element = node.parentElement;
    if (!node.textContent.trim() || element.closest('script, style, noscript, option')) continue;
    // Starlight draws a cross on this button and pushes its word out of view.
    if (element.matches('.pagefind-ui__search-clear')) continue;
    if (!element.checkVisibility({ visibilityProperty: true, opacityProperty: true })) continue;
    const range = document.createRange();
    range.selectNodeContents(node);
    const rects = [...range.getClientRects()].filter((rect) => rect.width > 1);
    const cut = rects.some((rect) => isCut(rect, element));
    if (cut) problems.push(`text is cut off: "${node.textContent.trim().slice(0, 60)}"`);
  }
  return [...new Set(problems)];

  function isCut(rect, element) {
    for (let box = element; box && box !== document.body; box = box.parentElement) {
      // Text for screen readers only takes no space.
      if (box.clientWidth <= 1 && getComputedStyle(box).overflow !== 'visible') return false;
      const style = getComputedStyle(box);
      const bounds = box.getBoundingClientRect();
      if (['auto', 'scroll'].includes(style.overflowX)) return false;
      const hidesX = ['hidden', 'clip'].includes(style.overflowX);
      if (hidesX && (rect.right > bounds.right + 1 || rect.left < bounds.left - 1)) return true;
      const hidesY = ['hidden', 'clip'].includes(style.overflowY);
      if (hidesY && rect.bottom > bounds.bottom + 2) return true;
    }
    return rect.right > root.clientWidth + 1 || rect.left < -1;
  }
}
