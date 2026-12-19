import { PARTNER_IDS, REPO_URL, SITE_PARTNER } from "../platform/platform.constants";
import kickAlertsLogo from "./brands/logos/kick-alerts.svg";
import ticketsLogo from "./brands/logos/tickets.svg";
import twitchAlertsLogo from "./brands/logos/twitch-alerts.svg";
import { PartnerId } from "./partner-ids.constants";
import { publicAsset } from "./public-asset.utils";

// ! `name` is the bot's Discord name (« Twitch Alerts 🔔 »); `product` is how sentences write it.
type PartnerType = { id: PartnerId; url: string; mark: string; name: string; product: string };

export const PARTNER_SITES: Record<PartnerId, Omit<PartnerType, "id">> = {
  [PartnerId.TWITCH_ALERTS]: {
    url: "https://twitch-alerts.com",
    mark: twitchAlertsLogo,
    name: "Twitch Alerts 🔔",
    product: "Twitch Alerts",
  },
  [PartnerId.KICK_ALERTS]: {
    url: "https://kick-alerts.com",
    mark: kickAlertsLogo,
    name: "Kick Alerts 🔔",
    product: "Kick Alerts",
  },
};

// ! Our products with no site yet: a sentence names them with their logo, never as a link.
export const UPCOMING_PRODUCTS: readonly Pick<PartnerType, "mark" | "product">[] = [
  { product: "Tickets", mark: ticketsLogo },
];

export const PARTNERS: readonly PartnerType[] = PARTNER_IDS.map((id) => ({
  id,
  ...PARTNER_SITES[id],
}));

// ! The app's own product site as released: its name and mark, and its
// address until the backend names the one in use (`site-account/site.utils`).
export const SITE = PARTNER_SITES[SITE_PARTNER];

export const ROTATION_MS = 30_000;
export const ROTATION_FADE_MS = 350;
export const APP_ICON_URL = publicAsset("/app-icon.png");
export const APP_LOGO_URL = publicAsset("/app-mark.svg");
export const ISSUES_URL = `${REPO_URL}/issues/new`;
export const LATEST_RELEASE_URL = `${REPO_URL}/releases/latest`;
// ! Every version: a data folder a newer version wrote may need one past the latest release.
export const RELEASES_URL = `${REPO_URL}/releases`;
export const DISCORD_URL = "https://discord.gg/support-bots-891685895781113886";
export const SUPPORT_SERVER_NAME = "Support Bots Alerts";
export const TOPGG_URL = "https://top.gg";
// ! What the per-account stats card compares the coming year-end recap to.
export const TWITCH_ANNUAL_RECAP_URL = "https://www.twitch.tv/annual-recap";
export const DISCORD_NAME = "Discord";
export const GITHUB_NAME = "GitHub";
