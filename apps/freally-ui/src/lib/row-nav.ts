/**
 * The row before (`-1`) or after (`1`) `row` in a list where each row sits
 * alone in its `.holder`. The row's own sibling is always null there, so
 * the arrow keys did nothing (Gemini's review, B-107).
 */
export function neighbourRow(row: HTMLElement, step: 1 | -1): HTMLElement | null {
  const holder = row.closest(".holder");
  const next = step === 1 ? holder?.nextElementSibling : holder?.previousElementSibling;
  return next?.querySelector<HTMLElement>(".row") ?? null;
}
