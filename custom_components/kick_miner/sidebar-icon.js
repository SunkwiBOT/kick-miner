// ! Kick Miner's mark (`ui/public/logo.svg` in its repository) as Home Assistant's icon set
// `kick-miner`: one colour, its darkest pixels as the half-opaque secondary path, one screen
// pixel per grid pixel at Home Assistant's 24 px icon size.
const LOGO = {
  path: "M6 1h4v1h-4zM5 2h1v1h-1zM10 2h1v1h-1zM1 3h2v2h-2zM4 3h1v4h-1zM8 3h2v1h-2zM11 3h1v4h-1zM13 3h2v2h-2zM9 4h1v1h-1zM2 7h2v1h-2zM5 7h1v1h-1zM10 7h1v1h-1zM12 7h2v1h-2zM1 8h1v2h-1zM6 8h4v1h-4zM14 8h1v2h-1zM0 10h16v1h-16zM0 11h1v3h-1zM7 11h2v1h-2zM15 11h1v3h-1zM0 14h16v1h-16z",
  secondaryPath: "M6 2h4v1h-4zM5 3h3v1h-3zM10 3h1v2h-1zM5 4h4v1h-4zM5 5h6v2h-6zM6 7h4v1h-4z",
  viewBox: "-4 -4 24 24",
};

window.customIcons ??= {};
window.customIcons["kick-miner"] = {
  getIcon: async () => LOGO,
  getIconList: async () => [{ name: "logo", keywords: ["kick", "miner"] }],
};
