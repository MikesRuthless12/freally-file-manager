import { flushSync, mount, tick, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

const { invoke } = vi.hoisted(() => ({
  invoke: vi.fn(async (_cmd: string, _args?: unknown) => [1]),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

import ResumePromptModal from "../../src/lib/components/ResumePromptModal.svelte";
import type { PendingResumeDto } from "../../src/lib/types";

let mounted: ReturnType<typeof mount> | null = null;

afterEach(() => {
  if (mounted) unmount(mounted);
  mounted = null;
  invoke.mockClear();
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let i = 0; i < 20; i += 1) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

function row(rowId: number): PendingResumeDto {
  return {
    rowId,
    kind: "copy",
    srcRoot: `C:/src/${rowId}`,
    dstRoot: `D:/dst/${rowId}`,
    destination: `D:/dst/${rowId}`,
    bytesDone: 10,
    bytesTotal: 100,
    filesDone: 1,
    filesTotal: 10,
    startedAtMs: 1,
    lastCheckpointAtMs: 1,
  } as unknown as PendingResumeDto;
}

describe("ResumePromptModal auto-resume", () => {
  // B-65 (Gemini, 2026-12-01): every resume shrank `rows`, which ran the
  // auto-resume effect again over what was left, so the same jobs were
  // started again and again, concurrently.
  it("resumes each interrupted job exactly once", async () => {
    mounted = mount(ResumePromptModal, {
      target: document.body,
      props: {
        rows: [row(1), row(2), row(3), row(4)],
        autoResume: true,
        onClose: () => {},
      },
    });
    await settle();
    const starts = invoke.mock.calls.filter(([cmd]) => cmd === "start_copy");
    const sources = starts.map(
      ([, args]) => (args as { sources: string[] }).sources[0],
    );
    expect(sources.sort()).toEqual([
      "C:/src/1",
      "C:/src/2",
      "C:/src/3",
      "C:/src/4",
    ]);
  });
});
