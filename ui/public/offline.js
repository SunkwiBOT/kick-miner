const TEXTS = self.OFFLINE_TEXTS ?? {};
const PREFIX = self.STORAGE_PREFIX ?? "";

const recall = (key) => {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
};

const language = (() => {
  const shown = recall(`${PREFIX}language`);

  if (shown && TEXTS[shown]) {
    return shown;
  }

  for (const tag of navigator.languages ?? [navigator.language]) {
    if (TEXTS[tag]) {
      return tag;
    }

    const base = tag.split("-")[0];
    const near = Object.keys(TEXTS).find((code) => code.split("-")[0] === base);

    if (near) {
      return near;
    }
  }

  return "en";
})();

const [title, text, retry] = TEXTS[language] ?? TEXTS.en ?? [];

if (title) {
  document.documentElement.lang = language;
  document.title = `${title} · Kick Miner`;
  document.getElementById("title").textContent = title;
  document.getElementById("text").textContent = text;
  document.getElementById("retry").textContent = retry;
}

document.getElementById("retry").addEventListener("click", () => location.reload());
