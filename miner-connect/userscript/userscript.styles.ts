// ! The userscript's card, styled on its own inside its shadow root: Kick Miner's dark theme,
// its green, 4 px corners, and the miner's name drawn as the extension's brand link.
export const USERSCRIPT_STYLES = `
:host { all: initial; }
.card {
  position: fixed; top: 16px; right: 16px; z-index: 2147483647; box-sizing: border-box;
  width: min(400px, calc(100vw - 32px)); padding: 16px; border-radius: 4px;
  border: 1px solid #2a2d33; background: #0f1012; color: #f4f4f5;
  font: 14px/1.45 system-ui, -apple-system, "Segoe UI", sans-serif;
  box-shadow: 0 12px 32px rgb(0 0 0 / 45%);
}
.header { display: flex; align-items: center; gap: 8px; margin-bottom: 12px; }
.header img { width: 24px; height: 24px; image-rendering: pixelated; }
.name { font-weight: 600; }
.body { display: flex; flex-direction: column; gap: 10px; }
p { margin: 0; overflow-wrap: anywhere; }
.muted { color: #a1a1aa; font-size: 12px; }
.muted .value { color: #f4f4f5; }
.error { color: #f87171; }
.success { color: #53fc18; }
.value { font-weight: 600; }
.miner { display: inline-flex; align-items: baseline; gap: 0.25em; color: inherit; font-weight: 600;
  text-decoration: underline; text-decoration-thickness: 0.08em; text-underline-offset: 3px; }
.miner:hover, .miner:focus-visible { text-decoration-thickness: 0.16em; color: #53fc18; }
.miner img { width: 1.15em; height: 1.15em; align-self: center; image-rendering: pixelated; }
.address-block { display: flex; flex-direction: column; gap: 4px; border-radius: 8px;
  border: 1px solid #2a2d33; background: #08090a; padding: 8px 6px 6px 12px; }
.address-text { margin: 0; padding-right: 6px; overflow-wrap: anywhere;
  font: 12px/1.6 ui-monospace, SFMono-Regular, Menlo, monospace; }
.address-text .origin { font-weight: 600; color: #f4f4f5; }
.address-text .path { color: #a1a1aa; }
.pane { margin: 0; overflow: hidden; border-radius: 8px; border: 1px solid #2a2d33; background: #08090a; }
.pane-bar { display: flex; align-items: center; gap: 4px; min-height: 36px; padding: 4px 6px 4px 12px;
  border-bottom: 1px solid #2a2d33; background: #18191c; font-size: 12px; font-weight: 600; color: #a1a1aa; }
.pane-title { margin-right: auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.pane-value { margin: 0; padding: 10px 14px; white-space: pre-wrap; word-break: break-all; color: #f4f4f5;
  font: 13px/1.6 ui-monospace, SFMono-Regular, Menlo, monospace; }
.actions { display: grid; grid-template-columns: 1fr auto; gap: 8px; }
.actions:has(> :only-child) { grid-template-columns: auto; justify-content: end; }
.button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; cursor: pointer;
  border-radius: 4px; padding: 8px 14px; font: inherit; font-weight: 600; white-space: nowrap;
  border: 1px solid #3f3f46; background: transparent; color: #f4f4f5; }
.button .icon { width: 16px; height: 16px; flex: none; }
.button.ghost { border-color: transparent; padding: 4px 8px; font-size: 12px; color: #a1a1aa; }
.button.ghost .icon { width: 14px; height: 14px; }
.button.ghost:hover { color: #f4f4f5; }
.address-block > .button { align-self: flex-end; }
.button:hover { background: #1c1d21; }
.button.primary { border-color: #53fc18; background: #53fc18; color: #0b0e0f; }
.button.primary:hover { background: #6bff38; }
.button:disabled { cursor: default; opacity: 0.6; }
`;
