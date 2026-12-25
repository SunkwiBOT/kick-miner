import { demoRestartStrategy, demoResumeBetting } from "./demo-betting";
import { followPinnedOnly } from "../accounts/farm.utils";
import { PLATFORM_FARM_ROWS } from "../../platform/farm";
import { readDemoFollows, savedDemoFollows } from "./demo-follow-sync";
import { AccountStatus } from "../bindings/AccountStatus";
import type { CommandType } from "../bindings/CommandType";
import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import { newAccount } from "./demo-accounts";
import { emit, push } from "./demo-snapshot";
import { type DemoAccountType, demo, now } from "./demo-state";
import { loadLiveData } from "./demo-ticks";

export const settleLogin = (): void => {
  const account = newAccount(AccountStatus.STARTING, { watchingLogins: ["amouranth"], level: 1 });

  demo.accounts.push(account);
  account.status = AccountStatus.MINING;
  demo.kickLogin = {
    ...demo.kickLogin,
    armed: true,
    completed_account_id: account.id,
    refreshed: false,
  };
  emit(account, EventKind.LOGIN_COMPLETED, EventCategory.OTHER, "Account added");
  push();
};

export const randomKey = (): string =>
  Array.from(
    { length: 8 },
    () => "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"[Math.floor(Math.random() * 32)],
  ).join("");

export const handleCommand = (command: CommandType): void => {
  switch (command.command) {
    case "CANCEL_IMPORT_TOKENS":
    case "DISMISS_IMPORT_TOKENS": {
      demo.pendingImport = null;
      break;
    }

    case "REMOVE_ACCOUNT": {
      demo.accounts = demo.accounts.filter((account) => account.id !== command.account_id);
      break;
    }

    case "SET_ACCOUNT_SETTINGS": {
      const account = demo.accounts.find((candidate) => candidate.id === command.account_id);

      if (account) {
        const before = account.settings;

        // ! As the core does: a save keeps what only its own commands change.
        account.settings = {
          ...command.settings,
          paused_until: account.settings.paused_until,
          dismissed_notices: account.settings.dismissed_notices,
        };
        account.rowsSetAside = followPinnedOnly(
          before.farm,
          account.settings.farm,
          account.rowsSetAside ?? [],
          PLATFORM_FARM_ROWS,
        );
        savedDemoFollows(account, before, null, push);
      }

      break;
    }

    case "REORDER_ACCOUNTS": {
      const byId = new Map(demo.accounts.map((account) => [account.id, account]));

      demo.accounts = command.account_ids
        .map((id) => byId.get(id))
        .filter((account): account is DemoAccountType => account !== undefined);
      break;
    }

    case "SET_GLOBAL_SETTINGS": {
      demo.globalSettings = command.settings;
      break;
    }

    case "SYNC_FOLLOWS": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account) {
        readDemoFollows(account, null, push);
      }

      break;
    }

    case "REFRESH_ACCOUNT": {
      void loadLiveData();
      break;
    }

    case "REFRESH_INVENTORY": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account) {
        account.inventoryReadAt = now();
      }

      break;
    }

    case "CLAIM_DROP": {
      const account = demo.accounts.find((candidate) => candidate.id === command.account_id);

      if (!account) {
        break;
      }

      for (const campaign of demo.catalogCampaigns) {
        const drop = campaign.drops.find(
          (candidate) => candidate.instance_id === command.drop_instance_id,
        );

        if (drop && !drop.claimed) {
          drop.claimed = true;
          account.dropsClaimed += 1;
          emit(account, EventKind.DROP_CLAIMED, EventCategory.DROPS, drop.name, {
            campaign_id: campaign.id,
            campaign_name: campaign.name,
            drop_id: drop.id,
          });
        }
      }

      break;
    }

    case "SET_PASSPHRASE":
    case "UNLOCK": {
      demo.vaultUnlocked = true;
      break;
    }

    case "LOCK": {
      demo.vaultUnlocked = false;
      break;
    }

    case "DISMISS_STAR_PROMPT": {
      demo.starPrompt = false;
      break;
    }

    case "DISMISS_WELCOME": {
      demo.welcomeDone = true;
      break;
    }

    case "RESUME_BETTING":
      demoResumeBetting(command.account_id, command.login);
      break;

    case "RESTART_VIRTUAL_STRATEGY":
      demoRestartStrategy(command.strategy_id);
      break;

    case "DISMISS_NOTICE": {
      const account = demo.accounts.find((candidate) => candidate.id === command.account_id);

      if (account && !account.settings.dismissed_notices?.includes(command.notice)) {
        account.settings = {
          ...account.settings,
          dismissed_notices: [...(account.settings.dismissed_notices ?? []), command.notice],
        };
      }

      break;
    }

    case "SET_ACCOUNT_NICKNAME": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account) {
        account.nickname = command.nickname?.trim() || undefined;
      }

      break;
    }

    case "PAUSE_ACCOUNT": {
      const account = demo.accounts.find((candidate) => candidate.id === command.account_id);

      if (account) {
        account.status = AccountStatus.PAUSED;
        account.settings = { ...account.settings, paused_until: command.until };
      }

      break;
    }

    case "PAUSE_ALL_ACCOUNTS": {
      for (const account of demo.accounts) {
        if (account.status === AccountStatus.MINING || account.status === AccountStatus.IDLE) {
          account.status = AccountStatus.PAUSED;
          account.settings = { ...account.settings, paused_until: command.until };
        }
      }

      break;
    }

    case "DISARM_KICK_LOGIN": {
      demo.kickLogin = { armed: false, refreshed: false };
      clearTimeout(demo.kickLoginTimer);
      break;
    }

    case "CANCEL_ACCOUNT_SIGN_IN": {
      demo.site_account = {
        connection: { type: "SIGNED_OUT" },
        sync_minutes: demo.site_account.sync_minutes,
        miner_name: demo.site_account.miner_name,
      };
      break;
    }

    case "SIGN_OUT_ACCOUNT": {
      demo.site_account = {
        connection: { type: "SIGNED_OUT" },
        sync_minutes: demo.site_account.sync_minutes,
        miner_name: demo.site_account.miner_name,
      };
      break;
    }

    case "SET_MINER_NAME": {
      demo.site_account = {
        ...demo.site_account,
        miner_name: {
          ...demo.site_account.miner_name,
          name: command.name?.trim() || undefined,
        },
      };
      break;
    }
  }

  push();
};
