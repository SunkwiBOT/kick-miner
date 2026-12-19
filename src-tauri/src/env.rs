use std::path::{Path, PathBuf};

use anyhow::Context;
use miner_core::account;
use url::Url;

const APP_DIR: &str = "kick-miner";

pub struct DesktopEnv {
    pub data_dir: PathBuf,
    pub api_url: Url,
    pub site_url: Url,
}

impl DesktopEnv {
    pub fn from_env() -> anyhow::Result<Self> {
        let set = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());

        let data_dir = match set("DATA_DIR") {
            Some(dir) => PathBuf::from(dir),
            None => data_dir_in(
                &dirs::data_dir().context("the platform has no data directory; set DATA_DIR")?,
                miner_core::release_build(),
            ),
        };
        let api_url = match set(account::API_URL_VARIABLE) {
            Some(url) => account::parse_api_url(&url)?,
            None => account::default_api_url(),
        };
        let site_url =
            account::parse_site_url(&api_url, set(account::SITE_URL_VARIABLE).as_deref())?;

        Ok(Self {
            data_dir,
            api_url,
            site_url,
        })
    }
}

fn data_dir_in(base: &Path, release: bool) -> PathBuf {
    base.join(miner_core::data_folder_name(APP_DIR, release))
}
