// Opens the built site in a real browser. `cargo xtask docs browser` runs it.
//
// node checks/browser.mjs <built site> [pages,keyboard,search,journeys]
import { chromium } from 'playwright';

import { checkPages } from './pages.mjs';
import { checkJourneys, checkKeyboard, checkSearch, searches } from './reader.mjs';
import { pagesOf, serve } from './serve.mjs';

const [dist, only = 'pages,keyboard,search,journeys'] = process.argv.slice(2);
const checks = only.split(',');
// For the tests of the checks: other searches, as `query=path` with `;` between.
const wanted = process.env.SITE_SEARCHES?.split(';').map((one) => one.split('=')) ?? searches;

const paths = pagesOf(dist);
const problems = [];
if (paths.length === 0) problems.push(`no page in ${dist}`);
const site = await serve(dist);
const browser = await chromium.launch();
try {
  if (checks.includes('pages')) {
    const { checked, requests, menus } = await checkPages(browser, site, paths, problems);
    console.log(`pages: ${paths.length}, views checked: ${checked}, menus opened: ${menus}, requests: ${requests}`);
  }
  if (checks.includes('keyboard')) {
    const stops = await checkKeyboard(browser, site, paths, problems);
    console.log(`keyboard: ${paths.length} pages at two widths, ${stops} stops`);
  }
  if (checks.includes('search')) {
    for (const line of await checkSearch(browser, site, problems, wanted)) console.log(line);
  }
  if (checks.includes('journeys')) {
    const done = await checkJourneys(browser, site, problems);
    console.log(`keyboard to page: ${done.length} ways: ${done.join(', ')}`);
  }
} finally {
  await browser.close();
  site.close();
}

for (const problem of [...new Set(problems)]) console.error(problem);
if (problems.length) process.exit(1);
console.log('no problem found');
