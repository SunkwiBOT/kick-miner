// ! The data attributes the Home list's column fitting reads (`home-list.utils.ts`).
export enum HomeListPart {
  GRID = "data-home-grid",
  ACCOUNT = "data-home-account",
  DROP = "data-home-drops",
  POINTS = "data-home-points",
  MEASURE = "data-home-measure",
}

export enum HomeColumnVar {
  ACCOUNT = "--home-account",
  POINTS = "--home-points",
}

export const HOME_ACCOUNT_MIN_REM = 16;
export const HOME_ACCOUNT_MAX_REM = 22;
