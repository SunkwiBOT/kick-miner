<script lang="ts">
  import type { GamificationViewType } from "../../lib/bindings/GamificationViewType";
  import type { ChallengeViewType } from "../../lib/bindings/ChallengeViewType";
  import { campaignEnd } from "../../lib/catalogue/campaign.utils";
  import { isRarity, RARITY_LABELS, RARITY_MEANINGS } from "../../lib/accounts/rarity.utils";
  import { challengeProgressLabel } from "../../lib/accounts/challenge.utils";
  import {
    picturedName,
    strong,
    type SentenceType,
    type TextCategoryType,
  } from "../../lib/text.utils";
  import { tilePicture } from "../../lib/catalogue/campaign-picture.utils";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import Badge from "../ui/Badge.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Icon from "../ui/Icon.svelte";
  import ProgressLine from "../ui/ProgressLine.svelte";
  import { dropLook, ProgressLayout, ProgressLook } from "../ui/ui.constants";
  import RichText from "../ui/RichText.svelte";
  import StreakDays from "./StreakDays.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { type BadgeViewType, CLAIMED_VIEW, READY_VIEW } from "../../lib/badge-views.constants";
  import { badgeProps } from "../../lib/badge-views.utils";
  import { number } from "../../lib/format.utils";
  import { IconName } from "../../lib/icons.constants";

  // ! `watching`: the account watches a stream now, which its challenges counted in minutes follow.
  // `followed`: it is being read, neither paused nor signed out.
  type GamificationCardPropsType = {
    gamification: GamificationViewType;
    watching: boolean;
    followed: boolean;
  };

  let { gamification, watching, followed }: GamificationCardPropsType = $props();

  const xpRequired = $derived(
    (gamification.progress_xp ?? 0) + (gamification.xp_to_next_level ?? 0),
  );

  const IN_PROGRESS_VIEW = {
    text: () => t.challenge_status_in_progress(),
    meaning: BadgeMeaning.PENDING,
  } satisfies BadgeViewType;

  const statusOf = (challenge: ChallengeViewType): BadgeViewType => {
    if (challenge.claimed_at) {
      return CLAIMED_VIEW;
    }

    return challenge.claimable ? READY_VIEW : IN_PROGRESS_VIEW;
  };

  const wonItem = (challenge: ChallengeViewType): boolean =>
    challenge.claimed_at !== undefined &&
    (challenge.last_reward_image_url !== undefined || isRarity(challenge.last_reward_rarity));

  const wonSentence = (name: string, image: string | undefined): SentenceType => {
    const categories: TextCategoryType[] = [];
    const item = picturedName(name, tilePicture(image), categories);

    return { text: t.challenge_won_item({ item }), links: [], people: [], categories };
  };
</script>

<div class="flex flex-col gap-4">
  <div class="flex items-center gap-3">
    <Thumb
      src={gamification.badge_image_url}
      kind={PictureKind.TILE}
      size={ThumbSize.MD}
      fallback={{ icon: IconName.TROPHY }}
    />
    <div class="flex min-w-0 flex-1 flex-col gap-1">
      {#if gamification.level !== undefined}
        <span class="font-semibold">
          <RichText text={t.gamification_level({ level: strong(number(gamification.level)) })} />
        </span>
        <ProgressLine
          current={gamification.progress_xp ?? 0}
          required={xpRequired}
          label={t.gamification_xp_progress({
            current: strong(number(gamification.progress_xp ?? 0)),
            required: strong(number(xpRequired)),
          })}
          layout={ProgressLayout.BESIDE}
          look={ProgressLook.PLAIN}
        />
        <span class="text-hint text-muted-foreground">
          <RichText
            text={t.gamification_xp_to_next({
              xp: strong(number(gamification.xp_to_next_level ?? 0)),
            })}
          />
        </span>
      {/if}
    </div>
  </div>

  <div class="flex items-center gap-2 text-sm">
    <Icon name={IconName.FLAME} size={18} />
    <span class="text-muted-foreground">
      {#if gamification.streak_days}
        <RichText
          text={t.gamification_streak_days({ days: strong(number(gamification.streak_days)) })}
        />
      {:else}
        {t.gamification_streak_none()}
      {/if}
    </span>
  </div>

  {#if gamification.streak}
    <StreakDays streak={gamification.streak} {followed} />
  {/if}

  <div class="flex flex-col gap-2">
    <span class="text-hint font-semibold text-muted-foreground">{t.challenges_title()}</span>
    {#if gamification.challenges.length === 0}
      <EmptyState text={t.challenges_empty()} />
    {:else}
      <ul class="flex flex-col gap-2">
        {#each gamification.challenges as challenge (challenge.id)}
          <li class="flex flex-col gap-1.5 rounded-md bg-muted/60 p-2.5">
            <div class="flex items-center justify-between gap-2">
              <span class="flex min-w-0 items-center gap-1.5 text-sm font-medium">
                <span class="min-w-0 truncate">{shownName(challenge.name)}</span>
                {#if challenge.is_daily}<Badge
                    text={t.challenge_daily_tag()}
                    meaning={BadgeMeaning.LABEL}
                  />{/if}
              </span>
              <Badge {...badgeProps(statusOf(challenge))} />
            </div>
            <ProgressLine
              current={challenge.progress}
              required={challenge.threshold}
              label={challengeProgressLabel(challenge)}
              stated={true}
              layout={ProgressLayout.BESIDE}
              look={dropLook(watching && challenge.in_minutes && !challenge.claimed_at)}
            />
            {#if challenge.ends_at}
              <!-- ! A challenge has no start date: its end alone. -->
              <span class="text-tiny text-muted-foreground" data-dates-none>
                <RichText text={campaignEnd(challenge.ends_at, ticker.now)} />
              </span>
            {/if}
            {#if wonItem(challenge)}
              <div class="mt-1 flex items-center gap-2" data-won-item>
                {#if !challenge.last_reward_name}
                  <Thumb
                    src={challenge.last_reward_image_url}
                    kind={PictureKind.TILE}
                    size={ThumbSize.XS}
                    fallback={{ icon: IconName.GIFT }}
                  />
                {/if}
                <span class="min-w-0 text-tiny text-muted-foreground">
                  {#if challenge.last_reward_name}
                    <RichText
                      {...wonSentence(challenge.last_reward_name, challenge.last_reward_image_url)}
                    />
                  {:else}
                    {t.challenge_won_item_title()}
                  {/if}
                </span>
                {#if isRarity(challenge.last_reward_rarity)}
                  <Badge
                    text={RARITY_LABELS[challenge.last_reward_rarity]()}
                    meaning={RARITY_MEANINGS[challenge.last_reward_rarity]}
                  />
                {/if}
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</div>
