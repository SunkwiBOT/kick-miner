import { DEMO_FOLLOWED_CHANNELS } from "./demo-follow-sync";
import { AccountStatus } from "../bindings/AccountStatus";
import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import { DEMO_SPEED_MULTIPLIER, DEMO_TICK_MS } from "./demo.constants";
import { readDemoCatalogue } from "./demo-catalogue";
import { liveCampaigns } from "./demo-live";
import { applyScenarioCatalogue } from "./demo-scenarios";
import { emit, farmedCampaign, firstUnclaimedDrop, push } from "./demo-snapshot";
import { type DemoAccountType, demo, iso, now } from "./demo-state";
import { DEMO_CATALOGUE_CADENCE_SECONDS } from "./catalogue-pace.constants";

const XP_PER_TICK = 4;

const tickAccount = (account: DemoAccountType): void => {
  if (account.status !== AccountStatus.MINING) {
    return;
  }

  const current = firstUnclaimedDrop(account);

  if (current) {
    const minuteStep = (DEMO_TICK_MS / 60_000) * DEMO_SPEED_MULTIPLIER;

    current.drop.current_minutes = Math.min(
      current.drop.required_minutes,
      current.drop.current_minutes + minuteStep,
    );
    account.minutesWatched += minuteStep;

    if (current.drop.current_minutes >= current.drop.required_minutes && !current.drop.claimed) {
      if (account.settings.drops.auto_claim) {
        current.drop.claimed = true;
        current.drop.instance_id = `demo-instance-${current.drop.id}`;
        account.dropsClaimed += 1;
        emit(account, EventKind.DROP_CLAIMED, EventCategory.DROPS, current.drop.name, {
          campaign_id: current.campaign.id,
          campaign_name: current.campaign.name,
          drop_id: current.drop.id,
        });
      } else {
        current.drop.instance_id = `demo-instance-${current.drop.id}`;
      }
    }
  }

  for (const streamer of account.settings.channel_points.streamers) {
    if (DEMO_FOLLOWED_CHANNELS.some((channel) => channel.login === streamer.login)) {
      continue;
    }

    const subscribed = account.subscribedTo.has(streamer.login);
    const gain = Math.round(
      (subscribed ? 24 : 12) * DEMO_SPEED_MULTIPLIER * (DEMO_TICK_MS / 60_000),
    );

    account.pointsBalance[streamer.login] = (account.pointsBalance[streamer.login] ?? 0) + gain;
    account.pointsEarned += gain;
  }

  account.progressXp += XP_PER_TICK;

  if (account.progressXp >= account.xpToNextLevel) {
    account.progressXp -= account.xpToNextLevel;
    account.level += 1;
    account.totalXp += account.xpToNextLevel;
    account.xpToNextLevel = Math.round(account.xpToNextLevel * 1.15);
    emit(account, EventKind.LEVEL_UP, EventCategory.LEVEL, `Level ${account.level}`);
  }

  for (const challenge of account.challenges) {
    if (challenge.claimed_at || challenge.progress >= challenge.threshold) {
      continue;
    }

    challenge.progress = Math.min(challenge.threshold, challenge.progress + 1);

    if (challenge.progress >= challenge.threshold) {
      challenge.claimable = true;
    }
  }
};

export const tick = (): void => {
  demo.catalogCampaigns = demo.catalogCampaigns.filter(
    (campaign) => new Date(campaign.ends_at).getTime() > now(),
  );

  for (const account of demo.accounts) {
    tickAccount(account);
  }

  push();
};

export const loadLiveData = async (): Promise<void> => {
  try {
    const catalogue = liveCampaigns(await readDemoCatalogue(now()), now());
    const previous = new Map(
      demo.catalogCampaigns.flatMap((campaign) =>
        campaign.drops.map((drop) => [`${campaign.id}/${drop.id}`, drop] as const),
      ),
    );

    // ! The catalogue is read again every few minutes: a reward keeps its mined minutes and claim.
    for (const campaign of catalogue) {
      for (const drop of campaign.drops) {
        const before = previous.get(`${campaign.id}/${drop.id}`);

        if (before) {
          drop.current_minutes = before.current_minutes;
          drop.claimed = before.claimed;
          drop.instance_id = before.instance_id;
        }
      }
    }

    demo.catalogCampaigns = catalogue;
    applyScenarioCatalogue(farmedCampaign);
  } catch (e: unknown) {
    // ! A host's catalogue of an unexpected shape: keep the campaigns already shown, never an
    // error banner in the demo.
    console.warn("kept the demo's campaigns over an unexpected catalogue", e);
  } finally {
    demo.catalogMeta = {
      read_at: iso(now()),
      updated_at: iso(now()),
      fetched_at: iso(now()),
      interval_seconds: DEMO_CATALOGUE_CADENCE_SECONDS,
      cadence_seconds: DEMO_CATALOGUE_CADENCE_SECONDS,
    };
    push();
  }
};
