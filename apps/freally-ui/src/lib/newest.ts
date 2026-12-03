/**
 * Keeps only the newest ask's answer: take a ticket with `ask()` before
 * each request, and once it answers, use it only if `isNewest(ticket)`.
 * Without it, whichever answer arrived last was shown, even an older ask's
 * (Gemini's review, B-108).
 */
export class Newest {
  private latest = 0;

  ask(): number {
    return ++this.latest;
  }

  isNewest(ticket: number): boolean {
    return ticket === this.latest;
  }
}
