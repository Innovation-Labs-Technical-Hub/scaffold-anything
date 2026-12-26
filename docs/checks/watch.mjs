// A browser context that writes down every request that fails or leaves the
// base path.
import { base } from './serve.mjs';

export async function open(browser, site, problems, { width = 1280, theme = 'light' } = {}) {
  const context = await browser.newContext({
    viewport: { width, height: 800 },
    colorScheme: theme,
  });
  const counts = { requests: 0 };
  context.on('request', (request) => {
    const url = request.url();
    if (url.startsWith('data:') || url.startsWith('blob:')) return;
    counts.requests += 1;
    if (!url.startsWith(site.origin + base)) problems.push(`a request leaves the base path: ${url}`);
  });
  context.on('response', (response) => {
    if (response.status() >= 400) problems.push(`${response.status()} for ${response.url()}`);
  });
  context.on('requestfailed', (request) => {
    // A page that is left drops what it was still loading.
    if (!request.failure()?.errorText.includes('ERR_ABORTED')) {
      problems.push(`a request failed: ${request.url()}`);
    }
  });
  return { context, counts };
}
