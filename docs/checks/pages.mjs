// Every page, narrow and wide, light and dark.
import { layoutProblems } from './layout.mjs';
import { open } from './watch.mjs';

const views = [360, 1280].flatMap((width) => ['light', 'dark'].map((theme) => ({ width, theme })));

export async function checkPages(browser, site, paths, problems) {
  let checked = 0;
  let requests = 0;
  let menus = 0;
  for (const view of views) {
    const { context, counts } = await open(browser, site, problems, view);
    const page = await context.newPage();
    for (const path of paths) {
      const where = `${path} at ${view.width}px ${view.theme}`;
      await page.goto(site.origin + path, { waitUntil: 'networkidle' });
      const mains = await page.locator('main').count();
      if (mains !== 1) problems.push(`${where}: ${mains} main landmarks`);
      for (const problem of await page.evaluate(layoutProblems)) {
        problems.push(`${where}: ${problem}`);
      }
      if (await checkMenu(page, view, where, problems)) menus += 1;
      checked += 1;
    }
    requests += counts.requests;
    await context.close();
  }
  return { checked, requests, menus };
}

/**
 * On a narrow screen the menu of a page with a sidebar opens, and its text can
 * be read too. Says whether this page has a menu to open.
 */
async function checkMenu(page, view, where, problems) {
  const sidebar = page.locator('#starlight__sidebar');
  if (view.width !== 360 || (await sidebar.count()) === 0) return false;
  const button = page.getByRole('button', { name: 'Menu' });
  if ((await button.count()) !== 1) {
    problems.push(`${where}: there is no menu button`);
    return false;
  }
  await button.click();
  if (!(await sidebar.isVisible())) {
    problems.push(`${where}: the menu does not open`);
    return false;
  }
  for (const problem of await page.evaluate(layoutProblems)) {
    problems.push(`${where}, menu open: ${problem}`);
  }
  return true;
}
