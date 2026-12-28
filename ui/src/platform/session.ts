import type { SnapshotType } from "../lib/bindings/SnapshotType";

export const PLATFORM_EVENT_TOASTS = {};

export const PLATFORM_LISTENERS = {};

// ! Kick has no sign-in of its own that goes on in the background: a token is pasted.
export const platformSignIn: (snapshot: SnapshotType) => unknown = () => null;
