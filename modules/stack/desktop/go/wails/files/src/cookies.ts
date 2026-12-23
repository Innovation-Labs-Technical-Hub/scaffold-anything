const PLACE = 'desktop.cookies';

/**
 * A window keeps no cookies for pages that come out of an app. What the screens
 * remember in one, such as the chosen colors, is kept in the storage of the
 * window instead, until it is replaced. The session is not among them: the shell
 * keeps it, and no page sees it.
 */
export function keepCookiesIn(storage: Pick<Storage, 'getItem' | 'setItem'>, page: Pick<Document, 'cookie'>) {
  const kept = () => storage.getItem(PLACE) ?? '';
  Object.defineProperty(page, 'cookie', {
    configurable: true,
    get: kept,
    set(text: string) {
      const [pair = '', ...rules] = text.split(';').map((part) => part.trim());
      const name = pair.slice(0, pair.indexOf('=') + 1);
      if (!name) return;
      const others = kept()
        .split('; ')
        .filter((other) => other && !other.startsWith(name));
      const isRemoved = rules.some((rule) => /^max-age=(0|-\d+)$/i.test(rule));
      storage.setItem(PLACE, (isRemoved ? others : [...others, pair]).join('; '));
    },
  });
}
