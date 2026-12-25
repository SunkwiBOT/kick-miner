export const boundedInteger = (value: number, min: number, max: number): number =>
  Number.isNaN(value) ? min : Math.min(max, Math.max(min, Math.round(value)));

// ! Bounded back to the current value the setting does not change, so the typed number is written back by hand.
export const boundNumberInput = (
  input: HTMLInputElement,
  min: number,
  max: number,
  decimals = 0,
): number => {
  const scale = 10 ** decimals;
  const typed = Math.round(Number(input.value) * scale) / scale;
  const value = Number.isNaN(typed) ? min : Math.min(max, Math.max(min, typed));

  input.value = String(value);

  return value;
};
