import type { AccountRemovalType } from "../lib/accounts/removal.types";
import type { SetupStreamersSwitchType } from "../lib/accounts/streamer-slots.types";
import type { AccountAlertType } from "../lib/accounts/account-alert.types";
import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import { CommandName } from "../lib/bindings/CommandName";
import { PointsReason } from "../lib/bindings/PointsReason";
import type { SlotViewType } from "../lib/bindings/SlotViewType";
import { WATCH_IDLE_TEXTS } from "../lib/events/watch-idle.constants";
import { peopleMarkers } from "../lib/format.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { type LiveTextType, personMarker, strong } from "../lib/text.utils";

export const accountAlert: (account: AccountSnapshotType) => AccountAlertType | null = () => null;

// ! Without a streak, the level alone, as the account overview says « No streak yet ».
export const accountStats = (account: AccountSnapshotType): LiveTextType[] => {
  const { level, streak_days: streakDays } = account.gamification;

  if (level === undefined) {
    return [];
  }

  return [
    {
      text: streakDays
        ? t.gamification_summary({ level: strong(level), streakDays: strong(streakDays) })
        : t.gamification_level({ level: strong(level) }),
      widest: [],
    },
  ];
};

// ! Kick lets no application end a session: removing an account only forgets it here.
export const accountRemoval: AccountRemovalType = {
  revocable: () => false,
  revokeLabel: null,
  command: (account) => ({ command: CommandName.REMOVE_ACCOUNT, account_id: account.id }),
  text: (accounts) =>
    accounts.length > 1
      ? t.accounts_remove_many_text({ account: peopleMarkers(0, accounts.length) })
      : t.accounts_remove_text({ account: personMarker(0) }),
};

export const noAccountsText = (): string => t.dashboard_add_account_hint();

export const slotLastMinute: (slot: SlotViewType) => LiveTextType | null = () => null;

// ! Kick's watch asks for no video segment: nothing to count.
export const slotSegments: (slot: SlotViewType) => LiveTextType | null = () => null;

// ! Why a channel is watched when it is not plain to see, in the Journal's own words.
export const slotReason = ({ purpose }: SlotViewType): string | null => {
  switch (purpose.kind) {
    case "IDLE":
      return WATCH_IDLE_TEXTS[purpose.reason][0]();
    case "POINTS":
      return purpose.reason === PointsReason.FOLLOWED ? t.ev_watch_points_followed_short() : null;
    default:
      return null;
  }
};

export const PLATFORM_SETUP_STREAMERS_SWITCH: SetupStreamersSwitchType | null = null;
