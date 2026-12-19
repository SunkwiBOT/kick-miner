use miner_core::api::{AccountSnapshot, CampaignProgress};
use miner_core::domain::Campaign;
use miner_core::error::{ApiError, ErrorCode};
use miner_core::{account, links};
use miner_kit::desktop::open_url::{self, OpenFailure};

use crate::commands::unlocked;
use crate::AppState;

type Answer<T> = Result<T, ApiError>;

fn failure(failure: OpenFailure) -> ApiError {
    ApiError::new(match failure {
        OpenFailure::Refused => ErrorCode::OpenUrlRefused,
        OpenFailure::Failed => ErrorCode::OpenUrlFailed,
    })
}

// ! The app's own links: the product site (`account::is_site_url`, a test
// site on this machine included), or a host on the one list `miner-core`
// exports (`links::allowed_hosts`). A campaign's own link goes through
// `open_campaign_link` instead, which resolves the URL from the account's
// own campaigns first, then the catalogue, and never takes one from the caller.
#[tauri::command(async)]
pub(super) fn open_url(window: tauri::WebviewWindow, url: String) -> Answer<()> {
    validate_scope(&url)?;
    dispatch(&window, &url)
}

fn validate_scope(url: &str) -> Answer<()> {
    if url::Url::parse(url).is_ok_and(|parsed| account::is_site_url(&parsed)) {
        return Ok(());
    }

    open_url::within(url, &links::allowed_hosts()).map_err(failure)
}

// ! `CampaignProgress.connect_url` overrides the catalogue's for a campaign shown on the
// account (it is `None` there when the two agree); a campaign the catalogue does not
// list at all is shipped whole in `other_campaigns`.
fn campaign_link(
    progress: &[CampaignProgress],
    others: &[Campaign],
    catalog: &[Campaign],
    campaign_id: &str,
) -> Answer<String> {
    let catalogued = || catalog_link_url(catalog, campaign_id);
    let from_progress = progress
        .iter()
        .find(|entry| entry.id == campaign_id)
        .map(|entry| entry.connect_url.clone().or_else(catalogued));
    let from_others = others
        .iter()
        .find(|campaign| campaign.id == campaign_id)
        .map(|campaign| campaign.connect_url.clone());
    let url = from_progress
        .or(from_others)
        .unwrap_or_else(catalogued)
        .ok_or_else(|| ApiError::new(ErrorCode::OpenUrlRefused))?;

    open_url::https_url(&url).map_err(failure)?;
    Ok(url)
}

fn catalog_link_url(catalog: &[Campaign], campaign_id: &str) -> Option<String> {
    catalog
        .iter()
        .find(|campaign| campaign.id == campaign_id)
        .and_then(|campaign| campaign.connect_url.clone())
}

fn host_of(url: &str) -> Answer<String> {
    open_url::host_of(url).map_err(failure)
}

// ! "Link your game account" opens the publisher site named in the campaign's own
// `connect_url`: the account id and the campaign id pick it out of that account's own
// campaigns first (override, then a campaign the catalogue does not list), then the
// catalogue, so the caller can never point it anywhere else. The opened URL's host is
// returned for the "opened on {site}" toast, since it can differ from the one on screen.
#[tauri::command]
pub(super) async fn open_campaign_link(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, AppState>,
    account_id: String,
    campaign_id: String,
) -> Answer<String> {
    unlocked(&state).await?;

    let account: AccountSnapshot = state
        .manager
        .account_snapshot(&account_id)
        .await
        .ok_or_else(|| ApiError::new(ErrorCode::OpenUrlRefused))?;
    let catalog = state.manager.catalog_list().await.campaigns;
    let url = campaign_link(
        &account.progress,
        &account.other_campaigns,
        &catalog,
        &campaign_id,
    )?;

    dispatch(&window, &url)?;
    host_of(&url)
}

fn dispatch(window: &tauri::WebviewWindow, url: &str) -> Answer<()> {
    open_url::open(window, url).map_err(failure)
}
