// ! The address beyond its route, read reactively: the query (each row of tabs or filters, one
// named parameter each, `routes.constants.ts`) and the section of a settings page (the hash).
// Every change to them goes through here, so what the page shows and the address never drift
// apart. None adds a history entry: only a change of page does (`router.ts`).
const browserAddress = typeof location !== "undefined";

export const address = $state({
  query: browserAddress ? location.search : "",
  section: browserAddress ? location.hash.slice(1) : "",
});

export const queryParams = (): URLSearchParams => new URLSearchParams(address.query);

let written: (() => void) | null = null;

// ! Told of every change of a page's own query or section, once the address holds it.
export const followAddressWrites = (listener: () => void): void => {
  written = listener;
};

const write = (query: URLSearchParams, section: string): void => {
  const text = query.toString();
  const search = text ? `?${text}` : "";
  const hash = section ? `#${section}` : "";

  if (search !== location.search || hash !== location.hash) {
    history.replaceState(history.state, "", `${location.pathname}${search}${hash}`);
  }

  address.query = search;
  address.section = section;
  written?.();
};

export const replaceQuery = (change: (query: URLSearchParams) => void): void => {
  const query = new URLSearchParams(location.search);

  change(query);
  write(query, location.hash.slice(1));
};

export const replaceSection = (section: string): void =>
  write(new URLSearchParams(location.search), section);

// ! A section to bring into view, once its settings page lays it out (`section-spy.svelte.ts`):
// the one the address names on arrival, or the one a summary link or another page asks for.
// `spotlight`: a jump from another page, which shows its precise place with the spotlight, never a
// page's own summary link.
export const sectionRequest = $state({ section: "", smooth: false, spotlight: false });

export const requestSection = (section: string, smooth: boolean, spotlight = false): void => {
  sectionRequest.section = section;
  sectionRequest.smooth = smooth;
  sectionRequest.spotlight = spotlight;
};

// ! After the browser moved (back, forward, a typed address) or the router wrote a new page.
export const followBrowserAddress = (): void => {
  address.query = location.search;
  address.section = location.hash.slice(1);
};
