use std::sync::LazyLock;

#[derive(rust_embed::Embed)]
#[folder = "$CARGO_MANIFEST_DIR/../ui/dist/"]
pub struct Assets;

static UI_BUILD: LazyLock<Option<String>> = LazyLock::new(|| {
    Assets::get(miner_kit::server::page::PAGE)
        .map(|file| hex::encode(&file.metadata.sha256_hash()[..8]))
});

pub fn ui_build() -> Option<String> {
    UI_BUILD.clone()
}
