import { t } from "../i18n/i18n.svelte";

const titleCase = (value: string): string =>
  value
    .toLowerCase()
    .split("_")
    .filter(Boolean)
    .map((word) => word[0].toUpperCase() + word.slice(1))
    .join(" ");

// ! Kick's points carry no reason: they are all just points earned.
export const reasonLabel = (reason: string): string =>
  reason === "" ? t.stats_tile_points() : titleCase(reason);
