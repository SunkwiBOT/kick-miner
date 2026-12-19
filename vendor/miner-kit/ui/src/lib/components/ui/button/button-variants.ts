import { type VariantProps, tv } from "tailwind-variants";

// ! Hover and press use `not-disabled:not-aria-disabled:` rather than `disabled:pointer-events-none`,
// to keep the `not-allowed` cursor and the explanation tip of a disabled control.
// Each variant names its two state tints (`--button-hover`, `--button-active`), drawn over its own
// background whatever it is, so every theme gets a hover and a press at least 1.2:1 from rest: the
// text's colour for the quiet variants, black over the primary, the danger colour over its tint.
const HOVER =
  "not-disabled:not-aria-disabled:hover:bg-[image:linear-gradient(var(--button-hover),var(--button-hover))]";
const ACTIVE =
  "not-disabled:not-aria-disabled:active:bg-[image:linear-gradient(var(--button-active),var(--button-active))]";
const EXPANDED =
  "aria-expanded:bg-[image:linear-gradient(var(--button-hover),var(--button-hover))]";
const TEXT_TINTS =
  "[--button-hover:color-mix(in_oklab,var(--foreground)_10%,transparent)] [--button-active:color-mix(in_oklab,var(--foreground)_18%,transparent)]";
const DANGER_TINTS =
  "[--button-hover:color-mix(in_oklab,var(--destructive)_16%,transparent)] [--button-active:color-mix(in_oklab,var(--destructive)_22%,transparent)]";

export const buttonVariants = tv({
  base: `aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 rounded-lg border border-transparent text-sm font-semibold aria-invalid:ring-3 [&_svg:not([class*='size-'])]:size-4 group/button inline-flex shrink-0 items-center justify-center whitespace-nowrap transition-all outline-hidden focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring select-none disabled:opacity-50 aria-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 ${HOVER} ${ACTIVE}`,
  variants: {
    variant: {
      default:
        "bg-primary text-primary-foreground [--button-hover:rgb(0_0_0/14%)] [--button-active:rgb(0_0_0/26%)]",
      outline: `bg-clip-padding border-border bg-background dark:bg-input/30 dark:border-input not-disabled:not-aria-disabled:hover:text-foreground aria-expanded:text-foreground ${TEXT_TINTS} ${EXPANDED}`,
      secondary: `bg-secondary text-secondary-foreground ${TEXT_TINTS} ${EXPANDED}`,
      ghost: `not-disabled:not-aria-disabled:hover:text-foreground aria-expanded:text-foreground ${TEXT_TINTS} ${EXPANDED}`,
      destructive: `bg-destructive/10 text-destructive-foreground ${DANGER_TINTS}`,
      "destructive-ghost": `text-destructive-foreground ${DANGER_TINTS}`,
      link: "text-primary underline-offset-4 not-disabled:not-aria-disabled:hover:underline not-disabled:not-aria-disabled:active:underline not-disabled:not-aria-disabled:active:decoration-2",
    },
    size: {
      default:
        "h-8 gap-1.5 px-2.5 has-data-[icon=inline-end]:pr-2 has-data-[icon=inline-start]:pl-2",
      xs: "h-6 gap-1 rounded-[min(var(--radius-md),10px)] px-2 text-xs in-data-[slot=button-group]:rounded-lg has-data-[icon=inline-end]:pr-1.5 has-data-[icon=inline-start]:pl-1.5 [&_svg:not([class*='size-'])]:size-3",
      sm: "h-7 gap-1 rounded-[min(var(--radius-md),12px)] px-2.5 text-[13px] leading-4 in-data-[slot=button-group]:rounded-lg has-data-[icon=inline-end]:pr-1.5 has-data-[icon=inline-start]:pl-1.5 [&_svg:not([class*='size-'])]:size-3.5",
      lg: "h-9 gap-1.5 px-2.5 has-data-[icon=inline-end]:pr-2 has-data-[icon=inline-start]:pl-2",
      icon: "size-8",
      "icon-xs":
        "size-6 rounded-[min(var(--radius-md),10px)] in-data-[slot=button-group]:rounded-lg [&_svg:not([class*='size-'])]:size-3",
      "icon-sm":
        "size-7 rounded-[min(var(--radius-md),12px)] in-data-[slot=button-group]:rounded-lg",
      "icon-lg": "size-9",
    },
  },
  defaultVariants: {
    variant: "default",
    size: "default",
  },
});

export type ButtonVariant = VariantProps<typeof buttonVariants>["variant"];
export type ButtonSize = VariantProps<typeof buttonVariants>["size"];
