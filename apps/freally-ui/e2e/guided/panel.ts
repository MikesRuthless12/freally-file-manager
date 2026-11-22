import type { Page } from "@playwright/test";

/**
 * ⛔⛔ THE OWNER'S GUIDED PASS (roadmap 17.5m part 6; Freally MIDI Master's
 * TASK-228E is the reference): the message box, in the release window, over
 * the app.
 *
 * ⚠ **Put there over the DevTools protocol by the pass, never in the app's
 * bundle**: the shipped page carries none of it. A shadow root keeps the
 * app's styles off it and its own off the app.
 *
 * It says the step (where it is, what it needs of him, its words, what the app
 * shows for it) and gives his answers: **OK** (Enter), *Something's wrong* (a
 * note; a screenshot is taken with it), *Let me try* (the box steps aside and
 * the app stops showing the step), *Watch again*, *Back* and *Later*. The pass
 * reads them off `window.__guided`.
 */

/** What the box shows for one step. */
export interface StepView {
  index: number;
  total: number;
  section: string;
  text: string;
  /** `Needs you watching` or `Needs you`. */
  needs: string;
  /** What the app does for this step, said before it starts; empty when it only asks. */
  shows: string;
  canBack: boolean;
}

/** What he pressed: an answer, or a move. */
export type Pressed = { kind: "ok" } | { kind: "wrong"; note: string } | { kind: "skip" } | { kind: "back" };

declare global {
  interface Window {
    __guided?: {
      show: (view: StepView) => void;
      done: (said: string) => void;
      pressed: Pressed | null;
      /** `watch`: the app shows the step over and over; `trying`: his hands, nothing shown. */
      mode: "watch" | "trying";
    };
  }
}

/** The box, once a page: a reload takes it, so the pass puts it back before each step. */
export async function mountPanel(page: Page): Promise<void> {
  await page.evaluate(() => {
    if (window.__guided) return;
    const host = document.createElement("div");
    host.id = "freally-guided";
    host.style.cssText = "position:fixed;right:16px;bottom:16px;z-index:2147483600";
    const root = host.attachShadow({ mode: "open" });
    root.innerHTML = `<style>
      :host { all: initial; }
      .box { width: 440px; max-height: 70vh; overflow: auto; box-sizing: border-box; padding: 16px 18px;
        border-radius: 12px; border: 1px solid #2f3a31; background: rgba(12,16,12,.96); color: #e8eaf0;
        font: 14px/1.5 'Noto Sans', system-ui, sans-serif; box-shadow: 0 12px 40px rgba(0,0,0,.55); }
      .top { display: flex; justify-content: space-between; gap: 8px; font-size: 12px; color: #9aa3b2; }
      .needs { color: #090c09; background: #79d920; border-radius: 999px; padding: 1px 9px; font-weight: 600; }
      .needs[data-kind='you'] { background: #fbbf24; }
      h2 { margin: 8px 0 4px; font-size: 13px; color: #9aa3b2; font-weight: 600; }
      .text { margin: 0 0 10px; }
      .shows { margin: 0 0 12px; font-size: 13px; color: #b7f07a; }
      code { font: 12px 'Noto Sans Mono', ui-monospace, monospace; background: #1a211a; padding: 0 4px; border-radius: 4px; }
      .row { display: flex; flex-wrap: wrap; gap: 8px; }
      button { font: 600 13px/1 'Noto Sans', system-ui, sans-serif; border-radius: 8px; padding: 9px 12px;
        border: 1px solid #2f3a31; background: #1a211a; color: #e8eaf0; }
      button:hover:not(:disabled) { background: #27302a; }
      button:disabled { opacity: .45; }
      button.ok { background: #79d920; border-color: #79d920; color: #090c09; }
      button.ok:hover { background: #8cf523; }
      textarea { width: 100%; box-sizing: border-box; min-height: 64px; margin: 8px 0; border-radius: 8px;
        border: 1px solid #2f3a31; background: #131813; color: #e8eaf0; font: 13px/1.4 'Noto Sans', system-ui, sans-serif; padding: 8px; }
      .pill { display: none; }
      :host([data-trying]) .box { display: none; }
      :host([data-trying]) .pill { display: block; }
      [hidden] { display: none !important; }
    </style>
    <div class="box" role="dialog" aria-label="The guided pass">
      <div class="top"><span data-part="where"></span><span class="needs" data-part="needs"></span></div>
      <h2 data-part="section"></h2>
      <p class="text" data-part="text"></p>
      <p class="shows" data-part="shows"></p>
      <div data-part="note" hidden>
        <textarea data-part="noteText" placeholder="What is wrong? A screenshot is taken with it."></textarea>
        <div class="row"><button class="ok" data-press="save">Save the note</button><button data-press="unnote">Never mind</button></div>
      </div>
      <div class="row" data-part="answers">
        <button class="ok" data-press="ok">OK</button>
        <button data-press="wrong">Something's wrong</button>
        <button data-press="try">Let me try</button>
        <button data-press="back">Back</button>
        <button data-press="skip">Later</button>
      </div>
    </div>
    <button class="pill" data-press="watch">Watch again</button>`;

    const part = (name: string) => root.querySelector<HTMLElement>(`[data-part="${name}"]`)!;
    const press = (name: string) => root.querySelector<HTMLButtonElement>(`.row [data-press="${name}"]`)!;
    // The step's words, with their bold, italics and code: escaped first, so a row is never HTML.
    const marked = (text: string) =>
      text
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")
        .replace(/>/g, "&gt;")
        .replace(/`([^`]+)`/g, "<code>$1</code>")
        .replace(/\*\*([^*]+)\*\*/g, "<b>$1</b>")
        .replace(/\*([^*]+)\*/g, "<i>$1</i>");

    const guided: NonNullable<Window["__guided"]> = {
      pressed: null,
      mode: "watch",
      show(view) {
        guided.pressed = null;
        guided.mode = "watch";
        host.removeAttribute("data-trying");
        part("where").textContent = `The guided pass · step ${view.index + 1} of ${view.total}`;
        part("needs").textContent = view.needs;
        part("needs").dataset.kind = view.needs === "Needs you" ? "you" : "watching";
        part("section").textContent = view.section;
        part("text").innerHTML = marked(view.text);
        part("shows").textContent = view.shows;
        part("shows").hidden = view.shows === "";
        part("note").hidden = true;
        part("answers").hidden = false;
        press("back").disabled = !view.canBack;
        press("try").hidden = view.shows === "";
      },
      done(said) {
        part("where").textContent = "The guided pass";
        part("needs").textContent = "Done";
        part("section").textContent = "";
        part("text").textContent = said;
        part("shows").hidden = true;
        part("answers").hidden = true;
      },
    };
    root.addEventListener("click", (event) => {
      const name = (event.target as HTMLElement).closest<HTMLElement>("[data-press]")?.dataset.press;
      if (name === "ok") guided.pressed = { kind: "ok" };
      else if (name === "skip") guided.pressed = { kind: "skip" };
      else if (name === "back") guided.pressed = { kind: "back" };
      else if (name === "wrong") {
        part("answers").hidden = true;
        part("note").hidden = false;
        part("noteText").focus();
      } else if (name === "unnote") {
        part("note").hidden = true;
        part("answers").hidden = false;
      } else if (name === "save") {
        const text = part("noteText") as HTMLTextAreaElement;
        const note = text.value.trim();
        text.value = "";
        guided.pressed = { kind: "wrong", note };
      } else if (name === "try") {
        guided.mode = "trying";
        host.setAttribute("data-trying", "");
      } else if (name === "watch") {
        guided.mode = "watch";
        host.removeAttribute("data-trying");
      }
    });
    // OK under Enter, as the roadmap asks, unless he is writing a note.
    window.addEventListener(
      "keydown",
      (event) => {
        if (event.key !== "Enter" || guided.pressed || guided.mode !== "watch") return;
        if (!part("note").hidden || part("answers").hidden) return;
        event.preventDefault();
        event.stopPropagation();
        guided.pressed = { kind: "ok" };
      },
      true,
    );
    document.body.append(host);
    window.__guided = guided;
  });
}

/** Show `view` (the box is put back first if a reload took it). */
export async function showStep(page: Page, view: StepView): Promise<void> {
  await mountPanel(page);
  await page.evaluate((v) => window.__guided!.show(v), view);
}

/** What he has pressed so far, and the box's mode, without waiting. */
export async function readPanel(page: Page): Promise<{ pressed: Pressed | null; mode: "watch" | "trying" }> {
  return page.evaluate(() => ({
    pressed: window.__guided?.pressed ?? null,
    mode: window.__guided?.mode ?? "watch",
  }));
}

/** The pass is over: the box says so. */
export async function showDone(page: Page, said: string): Promise<void> {
  await mountPanel(page);
  await page.evaluate((s) => window.__guided!.done(s), said);
}
