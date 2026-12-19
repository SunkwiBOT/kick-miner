import type { RewardKindViewType } from "../lib/accounts/reward-priority.utils";
import type { BenefitKind } from "../lib/bindings/BenefitKind";

export const PLATFORM_REWARD_KINDS = {} satisfies Partial<Record<BenefitKind, RewardKindViewType>>;
