import { REVOKE_DOWNLOAD_URL_MS } from "./api.constants";

export const downloadFile = (content: string, type: string, filename: string): void => {
  const blob = new Blob([content], { type });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");

  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  // ! Revoked on a timer, not right after `click()`: an immediate revoke
  // cancels the download on iOS Safari and some Firefox versions
  // (https://bugs.webkit.org/show_bug.cgi?id=211234).
  setTimeout(() => URL.revokeObjectURL(url), REVOKE_DOWNLOAD_URL_MS);
};
