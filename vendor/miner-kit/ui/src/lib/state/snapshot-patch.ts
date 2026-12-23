import type { SnapshotType } from "../bindings/SnapshotType";

// ! What changed since the last snapshot, as the core writes it (`snapshot_patch.rs`): a value put
// whole (`v`), an object's changed keys (`o`) and the ones it lost (`d`), an array's changed items
// by their index (`i`).
export type SnapshotPatchType =
  | { v: unknown }
  | { o: Record<string, SnapshotPatchType>; d?: string[] }
  | { i: Record<string, SnapshotPatchType> };

const patched = (known: unknown, patch: SnapshotPatchType): unknown => {
  if ("v" in patch) {
    return patch.v;
  }

  if ("i" in patch) {
    const items = [...(known as unknown[])];

    for (const [index, change] of Object.entries(patch.i)) {
      items[Number(index)] = patched(items[Number(index)], change);
    }

    return items;
  }

  const next = { ...(known as Record<string, unknown>) };

  for (const key of patch.d ?? []) {
    delete next[key];
  }

  for (const [key, change] of Object.entries(patch.o)) {
    next[key] = patched(next[key], change);
  }

  return next;
};

export type SnapshotPatchMessageType = { from: number; number: number; patch: SnapshotPatchType };

// ! The snapshot as the server has it, each push applied to the one it follows by its number. Any
// other one is left alone and the whole snapshot asked for. What goes out is a copy where the
// interface writes (its edits not saved yet, over `settings`): the next patch applies to the
// server's own.
export class PatchedSnapshot {
  readonly #ask: () => void;
  #known: SnapshotType | null = null;
  #number: number | null = null;

  constructor(ask: () => void) {
    this.#ask = ask;
  }

  whole(snapshot: SnapshotType, number: number | undefined): SnapshotType {
    this.#known = snapshot;
    this.#number = number ?? null;

    return this.#shown(snapshot);
  }

  // ! Null while the whole snapshot is on its way.
  patch({ from, number, patch }: SnapshotPatchMessageType): SnapshotType | null {
    if (this.#known === null) {
      return null;
    }

    if (this.#number !== from) {
      this.#known = null;
      this.#ask();

      return null;
    }

    this.#known = patched(this.#known, patch) as SnapshotType;
    this.#number = number;

    return this.#shown(this.#known);
  }

  #shown(snapshot: SnapshotType): SnapshotType {
    return {
      ...snapshot,
      settings: { ...snapshot.settings },
      accounts: snapshot.accounts.map((account) => ({ ...account })),
    };
  }
}
