import { ImportEntryStatus } from "../../lib/accounts/accounts.constants";
import { t } from "../../lib/i18n/i18n.svelte";
import { badgeClasses } from "../ui/badge.constants";
import { BadgeMeaning } from "../../lib/badge-meanings.constants";

export const QUEUE_PREVIEW = 6;
export const RECENT_MAX = 12;

export const PROXY_EXAMPLE = "socks5://user:pass@host:1080";

export const STREAMER_BOX_CLASS =
  "border-muted-foreground bg-card data-[state=indeterminate]:border-primary data-[state=indeterminate]:bg-primary data-[state=indeterminate]:text-primary-foreground";

export const IMPORT_ENTRY_CLASSES: Record<ImportEntryStatus, string> = {
  [ImportEntryStatus.PENDING]: "border-dashed border-input text-muted-foreground",
  [ImportEntryStatus.FOUND]: badgeClasses(BadgeMeaning.DONE),
  [ImportEntryStatus.ALREADY]: badgeClasses(BadgeMeaning.OFF),
  [ImportEntryStatus.MISSING]: badgeClasses(BadgeMeaning.ERROR),
  [ImportEntryStatus.UNCHECKED]: badgeClasses(BadgeMeaning.ATTENTION),
  [ImportEntryStatus.INVALID]: badgeClasses(BadgeMeaning.ERROR),
};

export const IMPORT_ENTRY_TITLES: Record<ImportEntryStatus, (() => string) | null> = {
  [ImportEntryStatus.PENDING]: null,
  [ImportEntryStatus.FOUND]: null,
  [ImportEntryStatus.ALREADY]: () => t.import_entry_already(),
  [ImportEntryStatus.MISSING]: () => t.import_entry_missing(),
  [ImportEntryStatus.UNCHECKED]: () => t.import_entry_unchecked(),
  [ImportEntryStatus.INVALID]: () => t.import_entry_invalid(),
};
