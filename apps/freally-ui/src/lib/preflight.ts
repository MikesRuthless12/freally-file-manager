/** What the preflight says about a copy of `required` bytes onto a volume
 * with `free` bytes free, keeping `reserve` free.
 *
 * `free` is `null` when the probe couldn't tell. It answered 0 for that
 * and for a full disk alike, and 0 was read as "couldn't tell", so a copy
 * onto a full disk went ahead with a warning (Gemini's review, B-107).
 * `required` below 0 is a source too big to count quickly. */
export function preflightStatus(
  free: number | null,
  required: number,
  reserve: number,
): "ok" | "warn" | "block" | "unknown" {
  if (required < 0) {
    // Too big to count: let the user proceed (the engine's reserve guard
    // is the safety net), unless even an empty source breaches the reserve.
    return reserve > 0 && free !== null && free < reserve ? "block" : "unknown";
  }
  if (free === null) return "unknown";
  if (required > free) return "block";
  if (reserve > 0 && required > free - reserve) return "warn";
  return "ok";
}
