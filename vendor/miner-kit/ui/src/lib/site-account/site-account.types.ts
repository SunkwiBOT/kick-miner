// ! A platform's first launch: the site sign-in opens by itself under this title and sentence, and
// its close button (`later`) ends the welcome for good (`dismiss`).
export type PlatformWelcomeType = {
  title: () => string;
  intro: () => string;
  later: () => string;
  dismiss: () => void;
};
