// ! The data attributes the Home list's column fitting reads (`home-list.utils.ts`).
export enum HomeListPart {
  GRID = "data-home-grid",
  ACCOUNT_SIZE = "data-home-account-size",
  GRIP = "data-home-edit",
}

export const HOME_ACCOUNT_VAR = "--home-account";

// ! The account column's bounds: its content's width within them, never empty room before the Drop.
export const HOME_ACCOUNT_MIN_REM = 8;
export const HOME_ACCOUNT_MAX_REM = 12;
export const HOME_GRIP_GAP_REM = 0.75;
