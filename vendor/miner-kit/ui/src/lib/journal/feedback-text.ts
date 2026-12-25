import { t } from "../i18n/i18n.svelte";
import { JOURNAL_TAB_PARAM, JournalTab } from "../state/routes.constants";
import { navigate, navigateTab } from "../state/router";
import { Page } from "../state/state.constants";
import { linkMarker, type TextLinkType } from "../text.utils";

export type FeedbackTextType = { text: string; links: TextLinkType[] };

// ! What a bug report needs: the technical logs, their tab and its page named as links that open them.
export const feedbackText = (beforeOpen?: () => void): FeedbackTextType => ({
  text: t.settings_feedback_text({ tab: linkMarker(0), journal: linkMarker(1) }),
  links: [
    {
      label: t.journal_tab_technical(),
      open: () => {
        beforeOpen?.();
        navigateTab(Page.HISTORY, JOURNAL_TAB_PARAM, JournalTab.TECHNICAL);
      },
    },
    {
      label: t.nav_history(),
      open: () => {
        beforeOpen?.();
        navigate(Page.HISTORY);
      },
    },
  ],
});
