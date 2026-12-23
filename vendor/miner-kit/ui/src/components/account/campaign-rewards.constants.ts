// ! What a campaign's bar shows under it: every reward's own bar (`LIST`), the same behind a toggle
// open for the campaign being farmed (`FOLDS`, `rewardsUnfolded`), or the reward in progress named
// with its step and minutes (`STEP`, the Home).
export enum CampaignRewards {
  LIST = "LIST",
  FOLDS = "FOLDS",
  STEP = "STEP",
}

// ! A reward's stretch of the bar: done, the one in progress, or one still to come.
export enum SegmentStage {
  DONE = "DONE",
  NOW = "NOW",
  NEXT = "NEXT",
}
