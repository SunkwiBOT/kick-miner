<script lang="ts">
  import { onDestroy, onMount, untrack } from "svelte";
  import { Editor, type ChainedCommands, type JSONContent } from "@tiptap/core";
  import StarterKit from "@tiptap/starter-kit";
  import { Placeholder } from "@tiptap/extensions";

  import { Input } from "$lib/components/ui/input";
  import { cn } from "$lib/utils";
  import type { NotificationVariable } from "../../lib/bindings/NotificationVariable";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import {
    parseTemplate,
    serializeTemplate,
    TemplateMark,
    templateDoc,
    templateLength,
    type TemplateDocType,
  } from "../../lib/notifications/template-doc.utils";
  import {
    Spoiler,
    TemplateBold,
    TemplateCodeBlock,
    TemplateItalic,
    TemplateUnderline,
    Variable,
  } from "../../lib/notifications/template-editor.extensions";
  import IconButton from "../ui/IconButton.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  type TemplateEditorPropsType = {
    id: string;
    value: string;
    variables: string[];
    max: number;
    invalid: boolean;
    label: string;
    placeholder: string;
    edited: boolean;
    onchange: (text: string) => void;
    onemoji: () => void;
    onreset: () => void;
  };

  let {
    id,
    value,
    variables,
    max,
    invalid,
    label,
    placeholder,
    edited,
    onchange,
    onemoji,
    onreset,
  }: TemplateEditorPropsType = $props();

  const LINK: NotificationVariable = "link";
  const LINK_VARIABLE = `%${LINK}%`;
  const WEB_ADDRESS = /^https?:\/\/\S+$/i;
  const LINK_ADDRESS = /^(https?:\/\/\S+|%[\p{L}\p{N}_]+%\S*)$/iu;

  const FORMATS: {
    mark: string;
    icon: IconName;
    label: () => string;
    apply: (chain: ChainedCommands) => ChainedCommands;
  }[] = [
    {
      mark: TemplateMark.BOLD,
      icon: IconName.BOLD,
      label: () => t.notify_style_bold(),
      apply: (chain) => chain.toggleBold(),
    },
    {
      mark: TemplateMark.ITALIC,
      icon: IconName.ITALIC,
      label: () => t.notify_style_italic(),
      apply: (chain) => chain.toggleItalic(),
    },
    {
      mark: TemplateMark.UNDERLINE,
      icon: IconName.UNDERLINE,
      label: () => t.notify_style_underline(),
      apply: (chain) => chain.toggleUnderline(),
    },
    {
      mark: TemplateMark.STRIKE,
      icon: IconName.STRIKETHROUGH,
      label: () => t.notify_style_strike(),
      apply: (chain) => chain.toggleStrike(),
    },
    {
      mark: TemplateMark.CODE,
      icon: IconName.CODE,
      label: () => t.notify_style_code(),
      apply: (chain) => chain.toggleCode(),
    },
    {
      mark: "codeBlock",
      icon: IconName.CODE_BLOCK,
      label: () => t.notify_style_code_block(),
      apply: (chain) => chain.toggleCodeBlock(),
    },
    {
      mark: TemplateMark.SPOILER,
      icon: IconName.EYE_OFF,
      label: () => t.notify_style_spoiler(),
      apply: (chain) => chain.toggleSpoiler(),
    },
  ];

  const PRESSED_CLASSES = "aria-pressed:bg-muted aria-pressed:text-foreground";

  let host = $state<HTMLDivElement | null>(null);
  let editor = $state.raw<Editor | null>(null);
  let revision = $state(0);
  let linking = $state(false);
  let address = $state("");
  let written = "";

  const text = (): string =>
    editor ? serializeTemplate(editor.getJSON() as TemplateDocType) : value;

  const length = $derived.by(() => {
    void revision;

    return templateLength(text());
  });

  const active = $derived.by(() => {
    void revision;

    return Object.fromEntries(
      [...FORMATS.map((format) => format.mark), TemplateMark.LINK].map((mark) => [
        mark,
        Boolean(editor?.isActive(mark)),
      ]),
    );
  });

  // ! What the page sets (a reset, another language's default) replaces the content; what the editor wrote comes back unchanged.
  $effect(() => {
    const next = value;

    untrack(() => {
      if (editor && next !== written) {
        written = next;
        editor.commands.setContent(templateDoc(next) as JSONContent, { emitUpdate: false });
      }
    });
  });

  const run = (apply: (chain: ChainedCommands) => ChainedCommands): void => {
    if (editor) {
      apply(editor.chain().focus()).run();
    }
  };

  export const insertVariable = (name: string): void => {
    run((chain) => chain.insertVariable(name));
  };

  const openLink = (): void => {
    address = String(editor?.getAttributes(TemplateMark.LINK).href ?? "");
    linking = true;
  };

  // ! With nothing selected, the address names itself, or the page link the word « link ».
  const applyLink = (href: string): void => {
    run((chain) => {
      const marked = chain.extendMarkRange(TemplateMark.LINK);

      if (editor?.state.selection.empty && !editor.isActive(TemplateMark.LINK)) {
        return marked.insertContent({
          type: "text",
          text: href === LINK_VARIABLE ? t.notify_style_link() : href,
          marks: [{ type: TemplateMark.LINK, attrs: { href } }],
        });
      }

      return marked.setLink({ href });
    });
    linking = false;
  };

  const removeLink = (): void => {
    run((chain) => chain.extendMarkRange(TemplateMark.LINK).unsetLink());
    linking = false;
  };

  onMount(() => {
    if (!host) {
      return;
    }

    written = value;
    editor = new Editor({
      element: host,
      content: templateDoc(value) as JSONContent,
      extensions: [
        StarterKit.configure({
          heading: false,
          bold: false,
          italic: false,
          underline: false,
          blockquote: false,
          bulletList: false,
          orderedList: false,
          listItem: false,
          listKeymap: false,
          horizontalRule: false,
          codeBlock: false,
          trailingNode: false,
          link: {
            openOnClick: false,
            autolink: false,
            linkOnPaste: false,
            isAllowedUri: (url) => LINK_ADDRESS.test(url),
            HTMLAttributes: { class: "text-primary underline", rel: null, target: null },
          },
        }),
        TemplateBold,
        TemplateItalic,
        TemplateUnderline,
        TemplateCodeBlock.configure({
          HTMLAttributes: {
            class: "my-1 block rounded-md bg-muted px-2 py-1 font-mono text-[0.9em]",
          },
        }),
        Spoiler.configure({ classes: "rounded-sm bg-foreground/15 px-0.5" }),
        Variable.configure({
          known: variables,
          classes:
            "rounded-sm bg-primary/15 px-0.5 font-mono text-[0.9em] font-semibold text-primary",
          unknownClasses:
            "rounded-sm bg-destructive/15 px-0.5 font-mono text-[0.9em] font-semibold text-destructive underline decoration-wavy",
        }),
        Placeholder.configure({ placeholder }),
      ],
      editorProps: {
        // ! Plain text, as copied from another line or a site's field, reads as a line when it is
        // one: its styles, links and variables come in as they would be sent.
        handlePaste: (_view, event) => {
          const text = event.clipboardData?.getData("text/plain");
          const doc =
            text && !event.clipboardData?.types.includes("text/html") ? parseTemplate(text) : null;
          const [first] = doc?.content ?? [];

          if (!doc || !first || !editor) {
            return false;
          }

          const content =
            doc.content.length === 1 && first.type === "paragraph"
              ? (first.content ?? [])
              : doc.content;

          return editor.commands.insertContent(content as JSONContent[]);
        },
        attributes: {
          id,
          role: "textbox",
          "aria-label": label,
          "aria-multiline": "true",
          "aria-invalid": String(invalid),
          spellcheck: "false",
          class:
            "min-h-24 px-2.5 py-2 text-base leading-relaxed break-words whitespace-pre-wrap outline-hidden md:text-sm [&_p.is-editor-empty:first-child]:before:pointer-events-none [&_p.is-editor-empty:first-child]:before:float-left [&_p.is-editor-empty:first-child]:before:h-0 [&_p.is-editor-empty:first-child]:before:text-muted-foreground [&_p.is-editor-empty:first-child]:before:content-[attr(data-placeholder)] [&_code]:rounded-sm [&_code]:bg-muted [&_code]:px-1 [&_code]:font-mono [&_code]:text-[0.9em]",
        },
      },
      onUpdate: () => {
        written = text();
        onchange(written);
      },
      // ! ProseMirror reports from inside DOM updates, which may be Svelte's own: state is written once they are over.
      onTransaction: () => {
        queueMicrotask(() => {
          revision += 1;
        });
      },
    });
  });

  $effect(() => {
    editor?.view.dom.setAttribute("aria-invalid", String(invalid));
  });

  onDestroy(() => {
    editor?.destroy();
  });
</script>

<div
  class={cn(
    "flex min-w-0 flex-col rounded-lg border focus-within:outline-2 focus-within:-outline-offset-2 focus-within:outline-ring dark:bg-input/30",
    invalid && "border-destructive ring-3 ring-destructive/20",
  )}
>
  <div
    class="flex flex-wrap items-center gap-0.5 border-b p-1"
    role="toolbar"
    aria-label={t.notify_toolbar()}
    aria-controls={id}
  >
    {#each FORMATS as format (format.mark)}
      <IconButton
        icon={format.icon}
        label={format.label()}
        busy={false}
        disabled={false}
        variant={ButtonVariant.GHOST}
        size={ButtonSize.SM}
        pressed={active[format.mark]}
        class={PRESSED_CLASSES}
        onclick={() => run(format.apply)}
      />
    {/each}
    <IconButton
      icon={IconName.LINK}
      label={t.notify_style_link()}
      busy={false}
      disabled={false}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.SM}
      pressed={active[TemplateMark.LINK]}
      expanded={linking}
      class={PRESSED_CLASSES}
      onclick={() => (linking ? (linking = false) : openLink())}
    />
    <span class="mx-1 h-5 w-px bg-border" aria-hidden="true"></span>
    <IconButton
      icon={IconName.SMILE_PLUS}
      label={t.notify_emoji_title()}
      busy={false}
      disabled={false}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.SM}
      popup={true}
      onclick={onemoji}
    />
    <IconButton
      icon={IconName.UNDO}
      label={t.notify_template_reset()}
      busy={false}
      disabled={!edited}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.SM}
      onclick={onreset}
    />
    <span
      class={cn(
        "ms-auto px-1.5 text-xs tabular-nums",
        length > max ? "font-semibold text-destructive" : "text-muted-foreground",
      )}
    >
      {length}/{max}
    </span>
    <!-- ! Read out once the line runs past its limit, never at each keystroke below it. -->
    <span class="sr-only" aria-live="polite">{length > max ? `${length}/${max}` : ""}</span>
  </div>
  {#if linking}
    <form
      class="flex flex-wrap items-center gap-1.5 border-b p-1.5"
      onsubmit={(event) => {
        event.preventDefault();
        applyLink(address.trim());
      }}
    >
      <Input
        class="h-8 min-w-48 flex-1 font-mono text-sm"
        aria-label={t.notify_link_address()}
        placeholder="https://…"
        bind:value={address}
      />
      <TextButton
        label={t.notify_link_apply()}
        icon={IconName.CHECK}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.SM}
        type={ButtonType.SUBMIT}
        disabled={!WEB_ADDRESS.test(address.trim()) && address.trim() !== LINK_VARIABLE}
      />
      <TextButton
        label={t.notify_link_page()}
        icon={IconName.LINK}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        reason={variables.includes(LINK) ? undefined : t.notify_link_page_none()}
        onclick={() => applyLink(LINK_VARIABLE)}
      />
      {#if active[TemplateMark.LINK]}
        <TextButton
          label={t.notify_link_remove()}
          icon={IconName.X}
          variant={ButtonVariant.DANGER_GHOST}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={removeLink}
        />
      {/if}
    </form>
  {/if}
  <div bind:this={host}></div>
</div>
