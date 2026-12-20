import { SITE } from "../partners.constants";
import { app } from "../state/app.svelte";

// ! The product site every link and every « on {domain} » is built from: the
// backend's (`snapshot.site_url`, the real site or a test site on this machine
// while the app talks to its test server), the real one until the first snapshot.
export const siteUrl = (): string => app.snapshot?.site_url ?? SITE.url;

// ! With its port: a test site on this machine is told apart by it.
export const siteHost = (): string => new URL(siteUrl()).host;

// ! The account's « Miners » page on the site, where the stats this app sent are viewed and deleted:
// the app never deletes them itself.
const SITE_STATS_PATH = "/account/miners";

export const siteStatsUrl = (): string => new URL(SITE_STATS_PATH, siteUrl()).href;

// ! Where the account's name and picture are changed: the app reads them again at each sync.
const SITE_PROFILE_PATH = "/account/profile";

export const siteProfileUrl = (): string => new URL(SITE_PROFILE_PATH, siteUrl()).href;
