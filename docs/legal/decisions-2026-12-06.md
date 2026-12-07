# Patent findings of 2026-12-06: the record (waiting for the owner's choice)

**Freally File Manager.** Kept as the record of what was found, what was done about it, and why, in case it is ever asked for. Written on the night of 2026-12-06 to 2026-12-07 (US Central time) by Claude, the AI coding assistant working at the owner's direction while he was away. Claude is not a lawyer: each reading below is a reading of a patent's published claims against this program's code, not a legal opinion.

**Status: both items wait for the owner's choice.** Neither was changed: the first is a planned lever that was not built, and the second is existing code whose recommended answer is to change nothing. His decision, in his words and with its date, goes under each item once he makes it, and then into the roadmap, the build-prompts guide where it changes the plan, and the changelog.

## Why the check was run

The owner's standing rule *Nothing of anyone else's*, and its part *Before a new task list is started, every item on it is checked first*. His word for the night (2026-12-06, the roadmap's *OVERNIGHT* block): 17.5ak ULTRA-OPTIMIZE's whole task list checked first, two background agents at the same time, then *"build what the check finds clean"*, with *"anything a finding touches … held for his choice"*. And his rule relayed through Freally Wavelyne's session the same night (about 23:40): *"for patent/copyright/trademark questions consult the global and fleet-wide and repo-wide rules and if you are still unsure … then don't act on it and leave any fully unsure questions for me for the morning"*.

## How it was checked

1. One agent listed what 17.5ak (and 17.5l, 17.5m, 17.5h after it) would build, from the code and the docs: where each lever lands and what it does.
2. A second agent, at the same time, searched the patents in force against those techniques: candidates by web search, then each candidate's own Google Patents page read for its status and independent claims, element by element against the code.
3. What the 2026-12-05 check already cleared was not searched again.

The full search: [`patent-search-2026-12-06-ultra-optimize.md`](patent-search-2026-12-06-ultra-optimize.md). The register: [`../legal-review.md`](../legal-review.md) › *The 17.5ak check*.

## The findings, each as theirs, then ours

Dates marked *(est.)* are estimates; the rest are read from each patent's own page on 2026-12-06.

### 1. A redraw slowed down during fast copies (17.5ak, planned): held, not built

**Theirs.** Patents, one family. **US 8,345,600 B2**, **US 9,514,627 B2** and **US 10,509,679 B2** (continuations), and **EP 2,449,459 B1**. Owner: **Skype**, now **Microsoft Technology Licensing, LLC**. Priority GB 0912507, 2009-07-17. In force; ends about 2031-03-23 (US 8,345,600), 2030-04-24 (US 9,514,627), 2029-12-17 (US 10,509,679), 2030-07-06 (EP 2,449,459, granted 2020-02-26) *(each the page's anticipated expiry)*. The claims that came near: a user interface whose refresh is postponed by a delay that **adjusts with the timing of the events received before**: longer when events arrive fast, shorter when slow (US 9,514,627 claims 1, 8 and 16; US 10,509,679 claim 1; US 8,345,600 read from its summary, the page did not serve its claim text).

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Does now:* the window's file list is drawn from a queue flushed on one **fixed 100 ms timer** (`apps/freally-ui/src/lib/stores.ts`, `ACTIVITY_FLUSH_MS`); the engine sends progress every fixed 50 ms (`PROGRESS_MIN_INTERVAL`). Neither changes with how fast events come, so no claim reads today.
- *Would do (17.5ak as written):* *"draw the file rows four times a second during very fast copies"*. A list that redraws ten times a second and drops to four when the copy runs fast lengthens its delay when events come fast: the element every claim above recites. **Not built.**
- *How it would stay different:* one fixed rate at every speed (four a second, or today's ten) never adjusts with the events, so the claims' central element is absent.
- *The ways offered (free first; the recommended one first):*
  1. **Keep today's fixed 100 ms (recommended tonight, and what ships):** no change. Free. It redraws 2.5 times as often as four a second during a fast copy; what that costs a copy is measured in 17.5ak before anything changes (the 2026-11-22 measurements found window work slowing copies, so a figure is owed).
  2. **One fixed rate of four a second, always:** free. During a fast copy it draws exactly as often as the switched design, so the copy's speed is the same as the switched design's by construction; on a slow copy a row appears up to 250 ms after its event instead of 100 ms.
  3. **A rate the person picks in Settings,** fixed for the session: free; clear on the same ground as 2.
  4. **A rate fixed per job before it starts** from what is known in advance (a planned file count above a set number): free; the claims key on events received, which this doesn't use, but it is a step closer to their idea, so it is listed, not recommended.
  5. **Wait** until about 2031-03-23 (the last member): free; the switched design waits five years.
  6. *For later, if money allows:* a licence from Microsoft (none offered publicly; to negotiate).
- *The figure owed, measured 2026-12-07 05:19–05:26* (`Benchmarks-11-26.md` § 12): the release app built twice from the same tree, once with today's 100 ms and once with a fixed 250 ms (way 2, built only to measure, never committed), timed alternately four rounds each by `bench-app.mjs`. 10,000 files of 4 KB: **4.976 s with 100 ms, 4.981 s with 250 ms** (medians; the same within 0.1 %). 1,200 mixed files: 0.707 s against 0.750 s (250 ms a little slower, within the run's noise). **Today's redraw costs a fast copy nothing measurable**, so way 1 gives up no speed against way 2 or against the switched design, which during a fast copy draws exactly as often as way 2. The lever has nothing left to win: recommended, way 1, and 17.5ak's redraw item dropped.
- *His decision:* waiting.

### 2. Moving a folder into one that already exists (existing code): flagged, a question of claim reach

**Theirs.** Patent. *Merging file directories*, **US 8,694,550 B2**. Owner: **Apple Inc.** Priority 2008-06-06. In force; ends about 2031-03-09 *(the page's anticipated expiry)*. No continuation was shown. The claim that came near, claim 1 (claims 4 and 7 the same as a storage medium and a system), merging a source directory into a destination directory, for each source item: **when** a file clashes with one at the destination, delete the destination's file and move the source file without copying it; **when** a subdirectory has no counterpart, move it whole, without copying; **when** it has one, merge inside it; once the source's items are gone, delete the source directory.

**Ours.** App: **Freally File Manager**, brand **Freally**.
- *Does now:* moving a folder where nothing is at the destination is one rename of the whole folder (not a merge). Moving a folder into one that already exists goes **file by file**: each file through the job's clash choice, renamed on the same drive (replacing a clashing file when the choice is to replace), else copied and then its source removed; a source subfolder missing at the destination is **made there and its files renamed one by one, never moved whole**; at the end, the source folders the move emptied are removed, deepest first.
- *The code:* `crates/freally-core/src/tree.rs`: `move_tree` (the rename when the destination is free; else `copy_tree_inner` with `moving = true`), `move_one`, `remove_emptied_dirs`.
- *How it is different:* the step "a subdirectory with no counterpart, moved whole" is never performed, so claim 1's method as a whole never is.
- *Why it is still a question:* each branch of the claim starts with "when …". If a court reads a step as needed only when its condition arises, one kind of run could match: a same-drive move into a folder where every source subfolder already exists at the destination, clashes replaced. That turns on how far the claim reaches, so under his rules it is his to decide, with this recommendation. Product prior art may exist (folder merging on a move is old in file managers), but validity is also a lawyer's question, and his rules choose the clean alternative over a lawyer.
- *The ways offered (free first; the recommended one first):*
  1. **Keep moving file by file, never a whole missing subfolder in one rename (recommended):** no change; free; speed unchanged. It leaves only the narrow conditional reading above.
  2. **Leave the emptied source folders after a move into an existing folder** (the app says so): the claim's last step, deleting the source directory, is then never performed, so neither reading applies. Free; the moves' speed unchanged (the same renames, no folder removals); the person sees empty folders left behind, where Explorer removes them.
  3. **Clashing files replaced by copy-then-delete instead of a rename,** paired with 2: only the clashing files are copied, about 5 s per 10 GB of them on an NVMe drive and about 70 s on a hard disk (est., at 2 GB/s and 150 MB/s). Free. Not enough on its own: a run with no clash is untouched.
  4. **Wait** until about 2031-03-09: free.
  5. *For later, if money allows:* a licence from Apple Inc. (none offered publicly; to negotiate).
- ⚠ **Never to be added while it is in force:** an optimisation that, inside a merge-move, renames a whole subfolder missing at the destination in one step. That is the one branch we lack, and with it every merge-move that replaces clashes would match claim 1 in full.
- *His decision:* waiting. Until then the register holds this as **flagged**, so nothing is released (no download is posted anyway, under *No installer on GitHub, ever*).
