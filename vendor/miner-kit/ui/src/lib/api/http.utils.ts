// ! The app's own root directory (ending in `/`): the prefix of every API call, the push
// channel, the public files and the routes. The miner server writes it into the page's
// `<base>` from the path it was asked for (`miner-server/src/routes/assets.rs`), and the
// browser resolves it against its own address: whatever a reverse proxy's sub-path or Home
// Assistant's ingress put in front is kept, however deep the route the page was opened or
// reloaded on. A page with no `<base>` (the desktop app, the Vite dev server, the public demo)
// sits at its build's own absolute base, or at the origin root.
export const basePathOf = (
  pageUrl: string,
  serverBase: string | null,
  buildBase: string,
): string => {
  if (serverBase !== null) {
    return new URL(serverBase, pageUrl).pathname;
  }

  return buildBase.startsWith("/") ? buildBase : "/";
};
