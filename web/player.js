const canvas = document.querySelector("canvas");
const statusText = document.querySelector("#status");
var Module = {
  canvas,
  onAbort(reason) {
    statusText.hidden = false;
    statusText.textContent = `Game could not start: ${reason}`;
  },
};
globalThis.eggScreen = function (screen) {
  canvas.dataset.screen = screen;
  // Inside the gizlet.io player the player page keeps the focus and reads the keys.
  if (!globalThis.gizletInput?.hosted) canvas.focus();
  statusText.hidden = true;
};
globalThis.eggBest = function (best) {
  canvas.dataset.best = String(best);
};
