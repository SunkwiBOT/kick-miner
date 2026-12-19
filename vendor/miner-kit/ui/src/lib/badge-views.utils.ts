import type { BadgeViewType } from "./badge-views.constants";
import type { IconName } from "./icons.constants";
import type { BadgeMeaning } from "./badge-meanings.constants";

export type BadgePropsType = {
  text: string;
  meaning: BadgeMeaning;
  icon?: IconName;
  hint?: string;
};

export const badgeProps = (view: BadgeViewType): BadgePropsType => ({
  text: view.text(),
  meaning: view.meaning,
  icon: view.icon,
  hint: view.hint?.(),
});
