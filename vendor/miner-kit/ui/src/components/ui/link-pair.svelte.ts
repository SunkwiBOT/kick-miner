import { getContext, setContext } from "svelte";

const LINK_PAIR = Symbol("link-pair");

export class LinkPairState {
  // ! `hovered`: the picture is pointed at, its name reacts. `named`: the name is pointed at or focused,
  // its picture reacts.
  hovered = $state(false);
  named = $state(false);
}

export const provideLinkPair = (): LinkPairState => setContext(LINK_PAIR, new LinkPairState());

export const linkPair = (): LinkPairState | undefined => getContext(LINK_PAIR);
