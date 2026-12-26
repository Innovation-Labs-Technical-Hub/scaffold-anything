// What a reader does: search, and go to a page with the keyboard only.
import { layoutProblems } from './layout.mjs';
import { tabTo, walk } from './focus.mjs';
import { base } from './serve.mjs';
import { open } from './watch.mjs';

/** Each search and the page that has to be among its first five results. */
export const searches = [
  ['answers', 'guides/answers-file/'],
  ['tenancy', 'guides/tenants/'],
  ['exit code', 'reference/commands/'],
];
/** Where the keyboard has to get to from the home page. */
const target = 'reference/questions/';

export async function checkSearch(browser, site, problems, wanted = searches) {
  const found = [];
  for (const width of [1280, 360]) {
    const { context } = await open(browser, site, problems, { width });
    const page = await context.newPage();
    for (const [query, path] of wanted) {
      await page.goto(site.origin + base, { waitUntil: 'networkidle' });
      await page.locator('button[data-open-modal]').click();
      await page.locator('dialog input').fill(query);
      await page.locator('.pagefind-ui__result-link').first().waitFor();
      await page.waitForLoadState('networkidle');
      const results = await page
        .locator('.pagefind-ui__result-title a')
        .evaluateAll((links) => links.map((link) => new URL(link.href).pathname));
      const first = results.slice(0, 5);
      if (!first.includes(base + path)) {
        problems.push(`search "${query}" at ${width}px: ${path} is not among ${first.join(' ')}`);
      }
      if (width === 360) {
        for (const problem of await page.evaluate(layoutProblems)) {
          problems.push(`search "${query}" at ${width}px: ${problem}`);
        }
      }
      found.push(`search "${query}" at ${width}px: ${path} is result ${first.indexOf(base + path) + 1}`);
    }
    await context.close();
  }
  return found;
}

export async function checkKeyboard(browser, site, paths, problems) {
  let stops = 0;
  for (const width of [1280, 360]) {
    const { context } = await open(browser, site, problems, { width });
    const page = await context.newPage();
    for (const path of paths) {
      await page.goto(site.origin + path, { waitUntil: 'networkidle' });
      stops += await walk(page, `${path} at ${width}px`, problems);
    }
    await context.close();
  }
  return stops;
}

/** From the home page to the questions, through the menu and through the search. */
export async function checkJourneys(browser, site, problems) {
  const done = [];
  for (const width of [1280, 360]) {
    for (const theme of ['light', 'dark']) {
      const { context } = await open(browser, site, problems, { width, theme });
      const page = await context.newPage();
      const where = (how) => `${how} at ${width}px ${theme}`;
      const arrive = async (how) => {
        await page.keyboard.press('Enter');
        await page.waitForURL(`**${base}${target}`, { timeout: 5000 }).then(
          () => done.push(where(how)),
          () => problems.push(`${where(how)}: Enter does not lead to ${target}`),
        );
      };
      const toTarget = (now) => now.href.split('#')[0] === base + target;

      await page.goto(site.origin + base, { waitUntil: 'networkidle' });
      let opened = true;
      if (width === 360) {
        const isMenu = (now) => now.name.includes('Menu');
        opened = await tabTo(page, where('menu'), problems, isMenu, 'the menu');
        if (opened) await page.keyboard.press('Enter');
      }
      if (opened && (await tabTo(page, where('menu'), problems, toTarget, target))) {
        await arrive('menu');
      }

      await page.goto(site.origin + base, { waitUntil: 'networkidle' });
      const isSearch = (now) => now.name.includes('Search');
      if (await tabTo(page, where('search'), problems, isSearch, 'the search')) {
        await page.keyboard.press('Enter');
        await page.keyboard.press('Escape');
        const back = await page.evaluate(() => document.activeElement?.matches('button[data-open-modal]'));
        if (!back) problems.push(`${where('search')}: closing the search loses the focus`);
        await page.keyboard.press('Enter');
        await page.keyboard.type('Questions and options');
        await page.locator('.pagefind-ui__result-link').first().waitFor();
        if (await tabTo(page, where('search'), problems, toTarget, `${target} in the results`)) {
          await arrive('search');
        }
      }
      await context.close();
    }
  }
  return done;
}
