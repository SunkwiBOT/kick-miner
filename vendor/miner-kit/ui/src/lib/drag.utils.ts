// ! The app's reorders drag with pointer events, never a native drag session: an image, a link or
// a selection dragged would open one the webview never needs (WebKitGTK on a Wayland session can
// lose its display over one), and a file, link or picture dropped would send the window to it
// instead of the app.
export const guardDrags = (root: Window): void => {
  for (const type of ["dragstart", "dragover", "drop"] as const) {
    root.addEventListener(type, (event) => {
      event.preventDefault();

      if (event.dataTransfer) {
        event.dataTransfer.dropEffect = "none";
      }
    });
  }
};
