import type { SnapshotType } from "../lib/bindings/SnapshotType";

export const PLATFORM_EVENT_TOASTS = {};

export const PLATFORM_LISTENERS = {};

// ! Miner Connect's hand-off: its progress shows at once, even behind kick.com's window.
export const platformSignIn = (snapshot: SnapshotType): unknown => snapshot.kick_login;
