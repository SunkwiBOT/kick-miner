// ! A sentence of the extension, split for drawing: `**…**` in a translation marks a value or a
// control's name in bold, and the miner's name is its brand link (logo, bold, underlined), the
// way the miner's own sentences draw it.
export enum RichPartKind {
  TEXT = "TEXT",
  STRONG = "STRONG",
  MINER = "MINER",
}

export type RichPartType = { kind: RichPartKind; text: string };

const EMPHASIS = "**";

export const richParts = (sentence: string, minerName: string): RichPartType[] =>
  sentence.split(EMPHASIS).flatMap((piece, index): RichPartType[] => {
    if (piece === "") {
      return [];
    }

    if (index % 2 === 1) {
      return [{ kind: RichPartKind.STRONG, text: piece }];
    }

    return piece
      .split(minerName)
      .flatMap((text, at): RichPartType[] => [
        ...(at > 0 ? [{ kind: RichPartKind.MINER, text: minerName }] : []),
        ...(text === "" ? [] : [{ kind: RichPartKind.TEXT, text }]),
      ]);
  });
