import type { BetRuleType } from "../bindings/BetRuleType";
import type { CoreLimitsType } from "../bindings/CoreLimitsType";
import { RuleShare } from "../bindings/RuleShare";

export const BET_RULE_SHARE_MAX = 100;

const SIGNS: Record<RuleShare, string> = { [RuleShare.AT_MOST]: "<=", [RuleShare.AT_LEAST]: ">=" };

// ! The table as people send it to each other: the same words in every language, one line per rule.
export const rulesText = (rules: readonly BetRuleType[]): string =>
  rules
    .map((rule) =>
      [
        `${SIGNS[rule.when]} ${rule.share}% : ${rule.stake}%`,
        rule.max_points === undefined ? "" : `max ${rule.max_points}`,
        rule.chance === undefined ? "" : `chance ${rule.chance}%`,
      ]
        .filter(Boolean)
        .join(" "),
    )
    .join("\n");

export const BET_RULES_EXAMPLE = rulesText([
  { when: RuleShare.AT_MOST, share: 10, stake: 0.5, max_points: 5_000, chance: 30 },
]);

const NUMBER = String.raw`(\d+(?:[.,]\d+)?)`;

const LINE = new RegExp(
  String.raw`^(<=|>=|≤|≥)\s*${NUMBER}\s*%\s*[:|]\s*${NUMBER}\s*%(?:\s*max\s*(\d+(?:\s+\d+)*))?(?:\s*chance\s*(\d+)\s*%)?$`,
  "iu",
);

export type RuleBoundsType = Pick<
  CoreLimitsType,
  | "bet_rule_stake_min_tenths"
  | "bet_rule_stake_max"
  | "bet_rule_chance_min"
  | "bet_rule_chance_max"
  | "bet_stake_min"
  | "bet_points_max"
>;

const isTenth = (value: number): boolean => Math.abs(value * 10 - Math.round(value * 10)) < 1e-6;

const readNumber = (text: string): number => Number(text.replace(",", "."));

const readRule = (line: string, limits: RuleBoundsType): BetRuleType | null => {
  const found = LINE.exec(line.trim());

  if (!found) {
    return null;
  }

  const [, sign = "", share = "", stake = "", max = "", chance = ""] = found;
  const rule: BetRuleType = {
    when: sign === "<=" || sign === "≤" ? RuleShare.AT_MOST : RuleShare.AT_LEAST,
    share: readNumber(share),
    stake: readNumber(stake),
    max_points: max === "" ? undefined : Number(max.replaceAll(/\s/gu, "")),
    chance: chance === "" || Number(chance) === 100 ? undefined : Number(chance),
  };
  const fits =
    rule.share <= BET_RULE_SHARE_MAX &&
    isTenth(rule.stake) &&
    rule.stake >= limits.bet_rule_stake_min_tenths / 10 &&
    rule.stake <= limits.bet_rule_stake_max &&
    (rule.max_points === undefined ||
      (rule.max_points >= limits.bet_stake_min && rule.max_points <= limits.bet_points_max)) &&
    (rule.chance === undefined ||
      (rule.chance >= limits.bet_rule_chance_min && rule.chance <= limits.bet_rule_chance_max));

  return fits ? rule : null;
};

// ! The rules, or the first line that cannot be read, counted from 1. Empty lines are nothing.
export const readRules = (
  text: string,
  bounds: RuleBoundsType,
): { rules: BetRuleType[]; problem: number | null } => {
  const rules: BetRuleType[] = [];

  for (const [index, line] of text.split("\n").entries()) {
    if (line.trim() === "") {
      continue;
    }

    const rule = readRule(line, bounds);

    if (!rule) {
      return { rules: [], problem: index + 1 };
    }

    rules.push(rule);
  }

  return { rules, problem: null };
};
