// ! How the built dashboard is served: the page itself with a `<base>` of
// the app's own root, hashed assets cached for good, everything else
// revalidated, and the page as the fallback of every route the UI owns.

pub const PAGE: &str = "index.html";
const HEAD: &str = "<head>";
const API_PREFIX: &str = "api/";
const ASSETS_PREFIX: &str = "assets/";
const ASSETS_SEGMENT: &str = "/assets/";
const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const REVALIDATE: &str = "no-cache";

// ! The app's own root, relative to the page the browser asked for: one `../` per directory the
// route added under it (`/account/ada/drops` sits two below). A reverse proxy's sub-path or
// Home Assistant's ingress path never reaches the server (both strip it), but the browser
// resolves this against its own address, prefix included, so every relative URL of the page
// (assets, `sw.js`, the manifest) and every API call of the UI lands on the right root,
// whatever route the page was opened or reloaded on.
pub fn app_base(request_path: &str) -> String {
    match request_path.matches('/').count().saturating_sub(1) {
        0 => "./".to_owned(),
        depth => "../".repeat(depth),
    }
}

// ! The page split right after its `<head>`, where `render` writes the `<base>` of each answer.
pub struct PageHalves {
    head: String,
    rest: String,
}

impl PageHalves {
    pub fn split(html: &str) -> Option<Self> {
        let split = html.find(HEAD)? + HEAD.len();

        Some(Self {
            head: html[..split].to_owned(),
            rest: html[split..].to_owned(),
        })
    }

    pub fn render(&self, request_path: &str) -> String {
        let base = app_base(request_path);

        format!("{}<base href=\"{base}\" />{}", self.head, self.rest)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Served<'a> {
    NotFound,
    // ! The page, rendered for this request path: a route of the UI itself.
    Page,
    File {
        path: &'a str,
        cache_control: &'static str,
    },
}

pub const PAGE_CACHE_CONTROL: &str = REVALIDATE;

// ! `exists` tells whether the build holds a file at that path.
pub fn serve<'a>(request_path: &'a str, exists: impl Fn(&str) -> bool) -> Served<'a> {
    let path = request_path.trim_start_matches('/');

    if path.starts_with(API_PREFIX) {
        return Served::NotFound;
    }

    if path != PAGE && exists(path) {
        let cache_control = if path.starts_with(ASSETS_PREFIX) {
            IMMUTABLE
        } else {
            REVALIDATE
        };

        return Served::File {
            path,
            cache_control,
        };
    }

    // ! A hashed file an older page still asks for after an update, from
    // the root or from the route it was opened on: a 404 the page can
    // recover from, never the page itself as a script.
    if path.starts_with(ASSETS_PREFIX) || path.contains(ASSETS_SEGMENT) {
        Served::NotFound
    } else {
        Served::Page
    }
}
