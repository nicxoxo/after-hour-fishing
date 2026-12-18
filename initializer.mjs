// Trunk initializer (`data-initializer` in index.html): reports the wasm
// download to the hourglass preloader defined in index.html. The game itself
// reports asset loading and when it is ready (src/loading.rs).

export default function initializer() {
  // Read once by the game (src/game.rs) to shorten the catch animation.
  window.prefersReducedMotion = () =>
    window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;

  return {
    onProgress: ({ current, total }) => {
      // `total` is the wasm file size, or 0 if trunk didn't know it.
      if (total > 0) {
        window.preloader.setDownloadProgress(current / total);
      }
    },
    onFailure: (error) => console.error("The game failed to start:", error),
  };
}
