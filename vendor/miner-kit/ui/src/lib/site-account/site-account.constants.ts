export enum AccountBannerKind {
  SIGN_IN = "SIGN_IN",
  DISCONNECTED = "DISCONNECTED",
  UNREACHABLE = "UNREACHABLE",
}

// ! How long a sign-in's toast waits for the account's name before it goes without it.
export const SIGNED_IN_TOAST_PROFILE_WAIT_MS = 5_000;
