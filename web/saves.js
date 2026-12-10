addToLibrary({
  egg_screen_pixels(axis) {
    const viewport = globalThis.gizletViewport;
    if (viewport) return axis === 0 ? viewport.pixelWidth : viewport.pixelHeight;
    const canvas = document.querySelector("#canvas");
    const size = axis === 0 ? canvas.clientWidth : canvas.clientHeight;
    return Math.max(1, Math.round(size * (globalThis.devicePixelRatio || 1)));
  },
  egg_restore_save__deps: ["$FS"],
  egg_restore_save() {
    try {
      // gizlet-input keeps saves: in the gizlet.io player, which holds them for the sandboxed game, or in localStorage.
      const best = globalThis.gizletInput.storage.getItem("io.gizlet.egg-guard.best.v1");
      if (best !== null) {
        FS.mkdirTree("/save");
        FS.writeFile("/save/egg-guard-best.txt", best);
      }
    } catch (error) { console.warn("Could not restore the Egg Guard best score", error.message); }
  },
  egg_flush_save__deps: ["$FS"],
  egg_flush_save() {
    try {
      globalThis.gizletInput.storage.setItem("io.gizlet.egg-guard.best.v1", FS.readFile("/save/egg-guard-best.txt", { encoding: "utf8" }));
      return 1;
    } catch { return 0; }
  }
});
