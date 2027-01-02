// ! The day's summary as this app writes it: its colours, its words and the sample the page shows
// before there is anything to tell.

use jiff::civil::Date;
use miner_kit::notifications::TEST_PICTURE_URL;
use miner_kit::summary::{Attention, Bets, Day, Look, Portrait, Theme, VirtualBets};

use crate::i18n;

pub const SIGN_IN: &str = "status_login_required";
pub const PROBLEM: &str = "status_error";
pub const DROP_TO_LINK: &str = "notify_drop_unlinked";
pub const DROP_TO_CLAIM: &str = "notify_drop_ready";
pub const STREAK_AT_RISK: &str = "summary_streak_at_risk";

pub static LOOK: Look = Look {
    theme: Theme {
        band: "#53fc18",
        on_band: "#0e0e10",
        background: "#0b0e0f",
        card: "#16191b",
        border: "#2c3134",
        text: "#efeff1",
        muted: "#adb3b8",
        points: "#ff8fbc",
        success: "#53fc18",
        drops: "#8f96ff",
        warning: "#ffd37a",
        warning_card: "#33280a",
    },
    maker: "Kick Alerts",
    maker_logo: include_bytes!(
        "../../node_modules/miner-kit/ui/src/lib/brands/logos/kick-alerts.svg"
    ),
    site: "kick-alerts.com",
    text: i18n::text,
    number: i18n::number,
    accent: 0x53fc18,
};

pub fn drops_label(drops: u32) -> &'static str {
    if drops == 1 {
        "notify_drop_claimed"
    } else {
        "stats_tile_drops"
    }
}

// ! How many the sample tells: as many tiles, drawn by the app where the catalogue gives no picture.
pub const SAMPLE_REWARDS: usize = 4;

// ! Its names are the test message's own, its rewards (`pictures`) some of those to win now.
pub fn sample(
    language: &str,
    date: Date,
    per_account: bool,
    virtual_bets: bool,
    pictures: Vec<String>,
) -> Day {
    let mut rewards: Vec<Option<String>> = pictures.into_iter().map(Some).collect();

    rewards.resize(SAMPLE_REWARDS, None);

    let portrait = |key: &str, channel: bool| Portrait {
        name: i18n::text(language, key, &[]),
        login: i18n::text(language, key, &[]),
        avatar: Some(TEST_PICTURE_URL.to_owned()),
        chosen_avatar: None,
        channel,
    };

    Day {
        date,
        accounts: 3,
        account: per_account.then(|| portrait("notify_test_account", false)),
        points: 3240,
        minutes: 560,
        bets: Bets { won: 3, settled: 5 },
        virtual_bets: virtual_bets.then_some(VirtualBets {
            net: 3900,
            won: 3,
            settled: 8,
        }),
        drops: SAMPLE_REWARDS as u32,
        drops_label: drops_label(4),
        rewards,
        attention: vec![
            Attention {
                text: SIGN_IN,
                of: portrait("notify_test_account", false),
            },
            Attention {
                text: DROP_TO_LINK,
                of: portrait("notify_test_account", false),
            },
        ],
    }
}
