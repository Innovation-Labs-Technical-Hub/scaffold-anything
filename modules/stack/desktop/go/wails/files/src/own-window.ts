/**
 * Does not start the screens in a frame. A website in the window could show the
 * app in one, and have the user click where they do not want to. The policy of
 * the page says so, too, but WebKitGTK does not read that for a page of an app.
 */
export function stayOutOfFrames({ self, top }: { self: unknown; top: unknown }) {
  if (self !== top) throw new Error('The app does not start in a frame of another page');
}
