import type { Component } from "svelte";

import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import type { FarmRowKind } from "../lib/bindings/FarmRowKind";

// ! A farm row's own choice under its description: none here.
export const PLATFORM_FARM_ROW_EXTRAS: Partial<
  Record<FarmRowKind, Component<{ account: AccountSnapshotType }>>
> = {};
