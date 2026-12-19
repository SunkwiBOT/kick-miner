// ! A notification line as the miner stores it (`miner-kit` `format::parse`: `%name%`, `%%`, `**bold**`,
// `*italic*`, `__underline__`, `~~strike~~`, `` `code` ``, ```` ```block``` ````, `||spoiler||`,
// `[label](address)`, `\` before a marker) and as the editor holds it (ProseMirror JSON).

export enum TemplateMark {
  LINK = "link",
  BOLD = "bold",
  ITALIC = "italic",
  UNDERLINE = "underline",
  STRIKE = "strike",
  SPOILER = "spoiler",
  CODE = "code",
}

export type TemplateMarkType = { type: TemplateMark; attrs?: { href: string } };

export type TemplateInlineType =
  | { type: "text"; text: string; marks?: TemplateMarkType[] }
  | { type: "variable"; attrs: { name: string }; marks?: TemplateMarkType[] }
  | { type: "hardBreak" };

export type TemplateBlockType = {
  type: "paragraph" | "codeBlock";
  content?: TemplateInlineType[];
};

export type TemplateDocType = { type: "doc"; content: TemplateBlockType[] };

// ! Outermost first: a link wraps the styles of its label, code stands inside every other one.
const MARK_ORDER: TemplateMark[] = Object.values(TemplateMark);

const MARKERS: Record<Exclude<TemplateMark, TemplateMark.LINK>, string> = {
  [TemplateMark.BOLD]: "**",
  [TemplateMark.ITALIC]: "*",
  [TemplateMark.UNDERLINE]: "__",
  [TemplateMark.STRIKE]: "~~",
  [TemplateMark.SPOILER]: "||",
  [TemplateMark.CODE]: "`",
};

const FENCE = "```";
const ESCAPED = /[\\*_~|`[\]]/g;
const CODE_ESCAPED = /[\\`]/g;
const NAME = /[\p{L}\p{N}_]/u;
const SURROGATE_PAIRS = /[\uD800-\uDBFF][\uDC00-\uDFFF]/g;
const EDGE_SPACES = /^(\s*)([\s\S]*?)(\s*)$/;

const escapeText = (text: string, code: boolean): string =>
  text.replace(code ? CODE_ESCAPED : ESCAPED, (char) => `\\${char}`).replaceAll("%", "%%");

const sameMark = (left: TemplateMarkType, right: TemplateMarkType): boolean =>
  left.type === right.type && left.attrs?.href === right.attrs?.href;

const opener = (mark: TemplateMarkType): string =>
  mark.type === TemplateMark.LINK ? "[" : MARKERS[mark.type];

const closer = (mark: TemplateMarkType): string =>
  mark.type === TemplateMark.LINK
    ? `](${(mark.attrs?.href ?? "").replaceAll(")", "%29")})`
    : MARKERS[mark.type];

const ordered = (marks: TemplateMarkType[] | undefined): TemplateMarkType[] =>
  [...(marks ?? [])].sort(
    (left, right) => MARK_ORDER.indexOf(left.type) - MARK_ORDER.indexOf(right.type),
  );

const marksOf = (node: TemplateInlineType | undefined): TemplateMarkType[] =>
  node && node.type !== "hardBreak" ? (node.marks ?? []) : [];

const sharedMarks = (marks: TemplateMarkType[], other: TemplateMarkType[]): TemplateMarkType[] =>
  marks.filter((mark) => other.some((item) => sameMark(item, mark)));

// ! The spaces at either end of a styled run keep only the marks of the run beside them, as the
// miner writes them (code aside, shown as typed): Discord reads no italic that opens or closes on
// a space.
const spacesOutside = (nodes: TemplateInlineType[]): TemplateInlineType[] =>
  nodes.flatMap((node, index): TemplateInlineType[] => {
    if (
      node.type !== "text" ||
      !node.marks?.length ||
      node.marks.some((mark) => mark.type === TemplateMark.CODE)
    ) {
      return [node];
    }

    const before = sharedMarks(node.marks, marksOf(nodes[index - 1]));
    const after = sharedMarks(node.marks, marksOf(nodes[index + 1]));
    const [, lead = "", core = "", trail = ""] = EDGE_SPACES.exec(node.text) ?? [];

    if (core === "") {
      return [{ ...node, marks: sharedMarks(before, after) }];
    }

    return [
      ...(lead === "" ? [] : [{ type: "text" as const, text: lead, marks: before }]),
      { ...node, text: core },
      ...(trail === "" ? [] : [{ type: "text" as const, text: trail, marks: after }]),
    ];
  });

// ! Each run keeps the marks open around it that it still has, closes the others innermost first,
// and opens its new ones: the markers always nest, as the miner reads them.
const serializeInline = (nodes: TemplateInlineType[]): string => {
  const open: TemplateMarkType[] = [];
  let out = "";

  for (const node of spacesOutside(nodes)) {
    const wanted = node.type === "hardBreak" ? [] : ordered(node.marks);
    let kept = 0;

    while (kept < open.length && wanted.some((mark) => sameMark(mark, open[kept]))) {
      kept += 1;
    }

    for (const mark of open.splice(kept).reverse()) {
      out += closer(mark);
    }

    for (const mark of wanted.filter((mark) => !open.some((item) => sameMark(item, mark)))) {
      out += opener(mark);
      open.push(mark);
    }

    const code = open.some((mark) => mark.type === TemplateMark.CODE);

    if (node.type === "text") {
      out += escapeText(node.text, code);
    } else if (node.type === "variable") {
      out += `%${node.attrs.name}%`;
    } else {
      out += "\n";
    }
  }

  for (const mark of open.reverse()) {
    out += closer(mark);
  }

  return out;
};

const serializeCodeBlock = (nodes: TemplateInlineType[]): string => {
  const body = nodes
    .map((node) =>
      node.type === "text"
        ? escapeText(node.text, true)
        : node.type === "variable"
          ? `%${node.attrs.name}%`
          : "\n",
    )
    .join("");
  // ! The miner drops one line break right after the opening fence and one right before the closing one.
  const head = body.startsWith("\n") ? "\n" : "";
  const tail = body.endsWith("\n") ? "\n" : "";

  return `${FENCE}${head}${body}${tail}${FENCE}`;
};

export const serializeTemplate = (doc: TemplateDocType): string =>
  doc.content
    .map((block) =>
      block.type === "codeBlock"
        ? serializeCodeBlock(block.content ?? [])
        : serializeInline(block.content ?? []),
    )
    .join("\n");

// ! What a line counts against its limit: characters, as the miner counts them.
export const templateLength = (template: string): number =>
  template.length - (template.match(SURROGATE_PAIRS)?.length ?? 0);

type OpenType = { mark: TemplateMarkType } | { block: true };

class Reader {
  readonly blocks: TemplateBlockType[] = [];
  private line: TemplateInlineType[] = [];
  private block: TemplateInlineType[] | null = null;
  private skipBreak = false;

  constructor(private readonly open: OpenType[]) {}

  // ! Code stands alone, as on Telegram: the editor keeps no other mark on it.
  private marks(): TemplateMarkType[] | undefined {
    const marks = this.open.flatMap((item) => ("mark" in item ? [item.mark] : []));
    const code = marks.find((mark) => mark.type === TemplateMark.CODE);

    if (code) {
      return [code];
    }

    return marks.length > 0 ? marks : undefined;
  }

  private push(node: TemplateInlineType): void {
    (this.block ?? this.line).push(node);
  }

  text(text: string): void {
    if (this.block) {
      if (text) {
        this.push({ type: "text", text });
      }

      return;
    }

    const parts = text.split("\n");

    parts.forEach((part, index) => {
      if (index > 0) {
        if (this.skipBreak) {
          this.skipBreak = false;
        } else {
          this.endLine();
        }
      }

      if (part) {
        this.skipBreak = false;
        this.push({ type: "text", text: part, ...(this.marks() ? { marks: this.marks() } : {}) });
      }
    });
  }

  variable(name: string): void {
    this.skipBreak = false;

    const marks = this.block ? undefined : this.marks();

    this.push({ type: "variable", attrs: { name }, ...(marks ? { marks } : {}) });
  }

  private endLine(): void {
    this.blocks.push({
      type: "paragraph",
      ...(this.line.length > 0 ? { content: this.line } : {}),
    });
    this.line = [];
  }

  // ! A code block is a block of its own: the line breaks around its fences are its edges.
  openBlock(): void {
    if (this.line.length > 0) {
      this.endLine();
    }

    this.block = [];
  }

  closeBlock(): void {
    this.blocks.push({
      type: "codeBlock",
      ...(this.block && this.block.length > 0 ? { content: this.block } : {}),
    });
    this.block = null;
    this.skipBreak = true;
  }

  finish(): TemplateDocType {
    if (this.line.length > 0 || !this.skipBreak || this.blocks.length === 0) {
      this.endLine();
    }

    return { type: "doc", content: this.blocks };
  }
}

const STYLE_MARKS = new Map<string, TemplateMark>([
  ["~", TemplateMark.STRIKE],
  ["_", TemplateMark.UNDERLINE],
  ["|", TemplateMark.SPOILER],
]);

// ! The line the miner would read, as the editor holds it; `null` for a line the miner refuses.
export const parseTemplate = (template: string): TemplateDocType | null => {
  const open: OpenType[] = [];
  const reader = new Reader(open);
  let link: { close: number; end: number; depth: number } | null = null;
  let text = "";
  let index = 0;

  const flush = (): void => {
    if (text) {
      reader.text(text);
      text = "";
    }
  };
  const top = (): OpenType | undefined => open.at(-1);
  const inCode = (): boolean => {
    const last = top();

    return last !== undefined && ("block" in last || last.mark.type === TemplateMark.CODE);
  };
  const innermost = (type: TemplateMark): boolean => {
    const floor = link?.depth ?? 0;
    const last = top();

    return open.length > floor && last !== undefined && "mark" in last && last.mark.type === type;
  };
  const innermostOver = (type: TemplateMark, under: TemplateMark): boolean => {
    const below = open.at(-2);
    const last = top();

    return (
      open.length > (link?.depth ?? 0) + 1 &&
      below !== undefined &&
      "mark" in below &&
      below.mark.type === under &&
      last !== undefined &&
      "mark" in last &&
      last.mark.type === type
    );
  };
  const toggle = (type: TemplateMark): boolean => {
    if (innermost(type)) {
      flush();
      open.pop();

      return true;
    }

    if (open.some((item) => "mark" in item && item.mark.type === type)) {
      return false;
    }

    flush();
    open.push({ mark: { type } });

    return true;
  };

  while (index < template.length) {
    const char = template.charAt(index);
    const next = template.charAt(index + 1);

    if (char === "%") {
      if (next === "%") {
        text += "%";
        index += 2;
        continue;
      }

      let end = index + 1;

      while (end < template.length && NAME.test(template.charAt(end))) {
        end += 1;
      }

      if (end === index + 1 || template[end] !== "%") {
        return null;
      }

      flush();
      reader.variable(template.slice(index + 1, end));
      index = end + 1;
      continue;
    }

    if (char === "\\") {
      if (/[\\*_~|`[\]]/.test(next)) {
        text += next;
        index += 2;
      } else {
        text += "\\";
        index += 1;
      }

      continue;
    }

    if (char === "`") {
      if (innermost(TemplateMark.CODE)) {
        toggle(TemplateMark.CODE);
        index += 1;
        continue;
      }

      if (template.startsWith(FENCE, index)) {
        const last = top();

        if (last && "block" in last) {
          if (text.endsWith("\n")) {
            text = text.slice(0, -1);
          }

          flush();
          open.pop();
          reader.closeBlock();
          index += FENCE.length;
        } else {
          // ! A block stands outside every style open around it, as the miner writes it.
          flush();
          open.push({ block: true });
          reader.openBlock();
          index += FENCE.length;

          if (template[index] === "\n") {
            index += 1;
          }
        }

        continue;
      }

      if (!inCode()) {
        toggle(TemplateMark.CODE);
        index += 1;
        continue;
      }
    }

    if (inCode()) {
      text += char;
      index += 1;
      continue;
    }

    if (char === "*") {
      let run = 1;

      while (template[index + run] === "*") {
        run += 1;
      }

      index += run;

      while (run > 0) {
        const type =
          run === 1 ||
          (run === 3 && innermost(TemplateMark.ITALIC)) ||
          (run === 4 && innermostOver(TemplateMark.ITALIC, TemplateMark.BOLD))
            ? TemplateMark.ITALIC
            : TemplateMark.BOLD;

        if (!toggle(type)) {
          return null;
        }

        run -= MARKERS[type].length;
      }

      continue;
    }

    const style = STYLE_MARKS.get(char);

    if (style && next === char) {
      if (!toggle(style)) {
        return null;
      }

      index += 2;
      continue;
    }

    if (char === "[" && link === null) {
      const bounds = linkBounds(template, index + 1);

      if (bounds) {
        flush();
        link = { ...bounds, depth: open.length };
        open.push({
          mark: {
            type: TemplateMark.LINK,
            attrs: { href: template.slice(bounds.close + 2, bounds.end) },
          },
        });
        index += 1;
        continue;
      }
    }

    if (char === "]" && link !== null && link.close === index) {
      if (open.length !== link.depth + 1) {
        return null;
      }

      flush();
      open.pop();
      index = link.end + 1;
      link = null;
      continue;
    }

    text += char;
    index += 1;
  }

  flush();

  if (open.length > 0) {
    return null;
  }

  return reader.finish();
};

const linkBounds = (template: string, from: number): { close: number; end: number } | null => {
  let close = from;

  while (close < template.length && template[close] !== "\n") {
    if (template.startsWith("](", close)) {
      break;
    }

    close += template[close] === "\\" && template[close + 1] !== "\n" ? 2 : 1;
  }

  if (!template.startsWith("](", close)) {
    return null;
  }

  let end = close + 2;

  while (end < template.length && template[end] !== ")" && template[end] !== "\n") {
    end += 1;
  }

  return template[end] === ")" && end > close + 2 ? { close, end } : null;
};

// ! A line the miner refuses still opens, as plain text, so it can be fixed.
export const templateDoc = (template: string): TemplateDocType =>
  parseTemplate(template) ?? {
    type: "doc",
    content: template.split("\n").map((line) => ({
      type: "paragraph",
      ...(line ? { content: [{ type: "text", text: line }] } : {}),
    })),
  };
