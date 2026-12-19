import type { AccountRemovalType } from "../lib/accounts/removal.types";
import type { SetupStreamersSwitchType } from "../lib/accounts/streamer-slots.types";
import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import { CommandName } from "../lib/bindings/CommandName";
import type { SlotViewType } from "../lib/bindings/SlotViewType";
import { peopleMarkers } from "../lib/format.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { personMarker, strong } from "../lib/text.utils";

export const accountAlert: (account: AccountSnapshotType) => string | null = () => null;

// ! Without a streak, the level alone, as the account overview says « No streak yet ».
export const accountStats = (account: AccountSnapshotType): string[] => {
  const { level, streak_days: streakDays } = account.gamification;

  if (level === undefined) {
    return [""];
  }

  return [
    streakDays
      ? t.gamification_summary({ level: strong(level), streakDays: strong(streakDays) })
      : t.gamification_level({ level: strong(level) }),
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

export const slotLastMinute: (slot: SlotViewType) => string | null = () => null;

// ! Kick's watch asks for no video segment: nothing to count.
export const slotSegments: (slot: SlotViewType) => string | null = () => null;

export const PLATFORM_SETUP_STREAMERS_SWITCH: SetupStreamersSwitchType | null = null;
