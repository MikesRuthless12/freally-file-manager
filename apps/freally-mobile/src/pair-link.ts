/** The pairing token a scanned QR put in this page's address, taken out of
 *  the address at once, whichever screen opens next. Only the pairing screen
 *  took it out, so a phone already paired kept it in the address bar and in
 *  its history (Gemini's review, S-24).
 *
 *  The token lives in the fragment so it never reaches the server hosting
 *  this app. */
export function takePairFragment(): string | null {
  const fragment = window.location.hash;
  if (!fragment.startsWith("#cthat-pair://")) return null;
  history.replaceState(null, "", window.location.pathname + window.location.search);
  return fragment.slice(1);
}
