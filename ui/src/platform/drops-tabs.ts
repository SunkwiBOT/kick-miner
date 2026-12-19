import type { DropsPlatformTabType, OrderColumnType } from "../lib/accounts/drops-platform.types";
import { IconName } from "../lib/icons.constants";
import type { CampaignKindType, FinishedCampaignLinkType } from "../lib/state/page-views";

// ! No tab of its own: Kick has no badge collection and no Steam library.
export const PLATFORM_ACCOUNT_DROPS_TABS: DropsPlatformTabType[] = [];

// ! The account's own inventory is its Kick one: the tab carries the Kick mark, as Twitch's
// carries Twitch's, so an account with both platforms never confuses the two.
export const PLATFORM_INVENTORY_ICON = IconName.KICK;

// ! Every Kick campaign is a Drops one.
export const PLATFORM_CAMPAIGN_KINDS: CampaignKindType[] = [];

// ! No badge collection of its own: the Inventory alone already says where a finished campaign went.
export const PLATFORM_FINISHED_LINK: FinishedCampaignLinkType | null = null;

// ! The farm order tab holds the queue alone.
export const PLATFORM_ORDER_COLUMN: OrderColumnType | null = null;
