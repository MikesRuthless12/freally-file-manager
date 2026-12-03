/**
 * ⛔ A picture of the app's window for a report (the owner, 2026-12-03: the same
 * image in the GitHub issue and the email, copied when the person sends one).
 * Report a bug lives in Settings, so Settings steps aside while the picture is
 * taken (`hide(true)`, a frame or two for the screen to show the app), then comes
 * back whatever happens. `true` when the picture is on the clipboard.
 */
export async function withWindowPicture(
  hide: (hidden: boolean) => void,
  take: () => Promise<boolean>,
  frame: () => Promise<void> = nextFrames,
): Promise<boolean> {
  hide(true);
  try {
    await frame();
    return await take();
  } catch {
    return false;
  } finally {
    hide(false);
  }
}

/** Two animation frames: the hidden dialog has left the screen. */
function nextFrames(): Promise<void> {
  return new Promise((resolve) => {
    requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
  });
}
