import { errorText } from "./errors";
import { pushToast } from "./stores";

/**
 * Runs what a button or a menu item started, and shows its failure as an
 * error toast. They dropped the promise, so a failure was an unhandled
 * rejection and the person saw nothing (Gemini's review, B-114).
 */
export function orToast(work: Promise<unknown>): void {
  work.catch((e) => pushToast("error", errorText(e)));
}
