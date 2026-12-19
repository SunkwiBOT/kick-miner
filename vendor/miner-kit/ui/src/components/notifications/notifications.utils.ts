import type { DiscordEmbedFieldType } from "../../lib/bindings/DiscordEmbedFieldType";
import type { NotificationVariable } from "../../lib/bindings/NotificationVariable";
import { TemplateProblemKind } from "../../lib/bindings/TemplateProblemKind";
import type { TemplateProblemType } from "../../lib/bindings/TemplateProblemType";
import { number } from "../../lib/format.utils";
import { t } from "../../lib/i18n/i18n.svelte";
import { code, strong } from "../../lib/text.utils";
import { DISCORD_DEFAULT_COLOR, DISCORD_FIELDS_PER_ROW } from "./notifications.constants";
import { siteHost } from "../../lib/site-account/site.utils";

const HEX_DIGITS = 6;

export const embedColor = (color: number): string =>
  color === 0 ? DISCORD_DEFAULT_COLOR : `#${color.toString(16).padStart(HEX_DIGITS, "0")}`;

// ! Consecutive inline fields share a row, three at most; any other field takes a whole row.
export const fieldRows = (fields: DiscordEmbedFieldType[]): DiscordEmbedFieldType[][] =>
  fields.reduce<DiscordEmbedFieldType[][]>((rows, field) => {
    const last = rows.at(-1);

    if (field.inline && last?.[0]?.inline && last.length < DISCORD_FIELDS_PER_ROW) {
      last.push(field);
    } else {
      rows.push([field]);
    }

    return rows;
  }, []);

// ! The time a message shows: its embed's own when it has one, else now.
export const previewTime = (locale: string, at: string | undefined): string =>
  new Date(at ?? Date.now()).toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" });

const VARIABLE_LABELS: Record<NotificationVariable, () => string> = {
  account: () => t.notify_var_account(),
  channel: () => t.notify_var_channel(),
  event: () => t.notify_var_event(),
  message: () => t.notify_var_message(),
  game: () => t.notify_var_game(),
  points: () => t.notify_var_points(),
  balance: () => t.notify_var_balance(),
  campaign: () => t.notify_var_campaign(),
  reward: () => t.notify_var_reward(),
  minutes: () => t.notify_var_minutes(),
  required: () => t.notify_var_required(),
  progress: () => t.notify_var_progress(),
  link: () => t.notify_var_link({ domain: siteHost() }),
  current_version: () => t.notify_var_current_version(),
  new_version: () => t.notify_var_new_version(),
};

// ! A name the miner gives that the page has no label for reads as itself.
export const variableLabel = (name: string): string =>
  Object.hasOwn(VARIABLE_LABELS, name) ? VARIABLE_LABELS[name as NotificationVariable]() : name;

export const templateProblemText = (problem: TemplateProblemType): string => {
  switch (problem.kind) {
    case TemplateProblemKind.TOO_LONG:
      return t.notify_template_too_long({ max: strong(number(problem.max)) });
    case TemplateProblemKind.UNCLOSED:
      return t.notify_template_unclosed({ at: strong(number(problem.at + 1)) });
    case TemplateProblemKind.LONE:
      return t.notify_template_lone({ at: strong(number(problem.at + 1)) });
    case TemplateProblemKind.STYLE_UNCLOSED:
      return t.notify_template_style_unclosed({
        marker: code(problem.marker),
        at: strong(number(problem.at + 1)),
      });
    case TemplateProblemKind.STYLE_CROSSED:
      return t.notify_template_style_crossed({
        marker: code(problem.marker),
        at: strong(number(problem.at + 1)),
      });
    case TemplateProblemKind.UNKNOWN:
      return t.notify_template_unknown({
        count: problem.names.length,
        names: code(problem.names.map((name) => `%${name}%`).join(", ")),
      });
    // ! `UNKNOWN_EVENT`: the event the line is saved under, not the line, is wrong.
    default:
      return t.error_invalid_template();
  }
};
