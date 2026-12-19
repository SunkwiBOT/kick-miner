import {
  Mark,
  markInputRule,
  markPasteRule,
  mergeAttributes,
  Node,
  nodeInputRule,
  nodePasteRule,
} from "@tiptap/core";
import Bold, {
  starInputRegex as boldInputRegex,
  starPasteRegex as boldPasteRegex,
  underscoreInputRegex as underlineInputRegex,
  underscorePasteRegex as underlinePasteRegex,
} from "@tiptap/extension-bold";
import CodeBlock from "@tiptap/extension-code-block";
import Italic, {
  starInputRegex as italicInputRegex,
  starPasteRegex as italicPasteRegex,
} from "@tiptap/extension-italic";
import Underline from "@tiptap/extension-underline";

import { TemplateMark } from "./template-doc.utils";

// ! A whole `%name%`, its name inside: the rules put one variable in place of all of it.
const VARIABLE_INPUT = /(%([\p{L}\p{N}_]+)%)$/u;
const VARIABLE_PASTE = /%([\p{L}\p{N}_]+)%/gu;

declare module "@tiptap/core" {
  // oxlint-disable-next-line typescript/consistent-type-definitions
  interface Commands<ReturnType> {
    spoiler: { toggleSpoiler: () => ReturnType };
    variable: { insertVariable: (name: string) => ReturnType };
  }
}

// ! A variable is one piece the caret steps over, never typed letter by letter: typing `%name%`
// by hand becomes one on its closing `%`, and a pasted one becomes one too. One the event does not
// offer stands out.
export const Variable = Node.create<{ known: string[]; classes: string; unknownClasses: string }>({
  name: "variable",
  group: "inline",
  inline: true,
  atom: true,
  selectable: true,

  addOptions() {
    return { known: [], classes: "", unknownClasses: "" };
  },

  addAttributes() {
    return { name: { default: "" } };
  },

  parseHTML() {
    return [
      {
        tag: "span[data-variable]",
        getAttrs: (element) => ({ name: element.getAttribute("data-variable") ?? "" }),
      },
    ];
  },

  renderHTML({ node }) {
    const name = String(node.attrs.name);

    return [
      "span",
      {
        "data-variable": name,
        class: this.options.known.includes(name)
          ? this.options.classes
          : this.options.unknownClasses,
      },
      `%${name}%`,
    ];
  },

  renderText({ node }) {
    return `%${String(node.attrs.name)}%`;
  },

  addCommands() {
    return {
      // ! A space before it unless the caret already follows one or starts a line, as the sites'
      // editors do.
      insertVariable:
        (name) =>
        ({ commands, state }) => {
          const { $from } = state.selection;
          const before =
            $from.parentOffset > 0
              ? state.doc.textBetween($from.pos - 1, $from.pos, "\n", "\ufffc")
              : "";

          return commands.insertContent([
            ...(before !== "" && !/\s/.test(before) ? [{ type: "text", text: " " }] : []),
            { type: this.name, attrs: { name } },
          ]);
        },
    };
  },

  addInputRules() {
    return [
      nodeInputRule({
        find: VARIABLE_INPUT,
        type: this.type,
        getAttributes: (match) => ({ name: match[2] }),
      }),
    ];
  },

  addPasteRules() {
    return [
      nodePasteRule({
        find: VARIABLE_PASTE,
        type: this.type,
        getAttributes: (match) => ({ name: match[1] }),
      }),
    ];
  },
});

// ! The shortcuts typed as a line reads them: `**bold**` and `*italic*` with stars only, as `__`
// is underline and a lone `_` plain text.
export const TemplateBold = Bold.extend({
  addInputRules() {
    return [markInputRule({ find: boldInputRegex, type: this.type })];
  },

  addPasteRules() {
    return [markPasteRule({ find: boldPasteRegex, type: this.type })];
  },
});

export const TemplateItalic = Italic.extend({
  addInputRules() {
    return [markInputRule({ find: italicInputRegex, type: this.type })];
  },

  addPasteRules() {
    return [markPasteRule({ find: italicPasteRegex, type: this.type })];
  },
});

export const TemplateUnderline = Underline.extend({
  addInputRules() {
    return [markInputRule({ find: underlineInputRegex, type: this.type })];
  },

  addPasteRules() {
    return [markPasteRule({ find: underlinePasteRegex, type: this.type })];
  },
});

export const Spoiler = Mark.create<{ classes: string }>({
  name: TemplateMark.SPOILER,

  addOptions() {
    return { classes: "" };
  },

  parseHTML() {
    return [{ tag: "span[data-spoiler]" }];
  },

  renderHTML({ HTMLAttributes }) {
    return [
      "span",
      mergeAttributes(HTMLAttributes, { "data-spoiler": "", class: this.options.classes }),
      0,
    ];
  },

  addCommands() {
    return {
      toggleSpoiler:
        () =>
        ({ commands }) =>
          commands.toggleMark(this.name),
    };
  },
});

// ! A code block shows its text as typed, its variables still filled in.
export const TemplateCodeBlock = CodeBlock.extend({ content: "(text | variable)*" });
