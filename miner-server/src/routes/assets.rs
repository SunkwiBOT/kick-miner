use std::sync::LazyLock;

use miner_kit::server::page::{self, PageHalves, Served};

use super::*;
use crate::assets::Assets;

static PAGE_HALVES: LazyLock<Option<PageHalves>> = LazyLock::new(|| {
    let file = Assets::get(page::PAGE)?;

    PageHalves::split(std::str::from_utf8(&file.data).ok()?)
});

pub(super) async fn static_file(uri: Uri) -> Response {
    let not_found = || Failure::from(ErrorCode::NotFound).into_response();

    match page::serve(uri.path(), |path| Assets::get(path).is_some()) {
        Served::NotFound => not_found(),
        Served::Page => match PAGE_HALVES.as_ref() {
            Some(halves) => (
                [
                    (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                    (header::CACHE_CONTROL, page::PAGE_CACHE_CONTROL),
                ],
                halves.render(uri.path()),
            )
                .into_response(),
            None => not_found(),
        },
        Served::File {
            path,
            cache_control,
        } => match Assets::get(path) {
            Some(content) => (
                [
                    (
                        header::CONTENT_TYPE,
                        mime_guess::from_path(path)
                            .first_or_octet_stream()
                            .as_ref()
                            .to_owned(),
                    ),
                    (header::CACHE_CONTROL, cache_control.to_owned()),
                ],
                content.data.into_owned(),
            )
                .into_response(),
            None => not_found(),
        },
    }
}
