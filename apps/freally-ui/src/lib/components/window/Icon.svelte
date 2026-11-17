<!--
  The main window's line icons: one stroke width, one size scale, drawn
  in `currentColor`. Decorative unless `label` is given (then it is an
  image with that name).
-->
<script lang="ts">
  type Name =
    | "copy"
    | "move"
    | "test"
    | "verify"
    | "delete"
    | "ok"
    | "warn"
    | "error"
    | "stopped"
    | "running"
    | "restart"
    | "remove"
    | "plus"
    | "folder"
    | "file"
    | "star"
    | "drive"
    | "compact"
    | "expand"
    | "sidebar"
    | "pause"
    | "stop"
    | "play"
    | "queue"
    | "browse";

  type Props = { name: Name; size?: number; label?: string };
  let { name, size = 16, label }: Props = $props();

  const PATHS: Record<Name, string> = {
    copy: "M8 8h12v12H8zM16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2",
    move: "M5 12h14M13 6l6 6-6 6",
    test: "M9 3h6M10 3v6l-5 9a2 2 0 0 0 2 3h10a2 2 0 0 0 2-3l-5-9V3",
    verify: "M12 3l7 3v5c0 4.5-3 8-7 10-4-2-7-5.5-7-10V6zM9 12l2 2 4-4",
    delete: "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3",
    ok: "M5 12l4 4 10-10",
    warn: "M12 4l9 16H3zM12 10v4M12 17h.01",
    error: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM9 9l6 6M15 9l-6 6",
    stopped: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM9 9h6v6H9z",
    running: "M12 3a9 9 0 1 1-9 9",
    restart: "M4 4v6h6M20 12a8 8 0 0 0-14.3-4.9L4 10M20 20v-6h-6M4 12a8 8 0 0 0 14.3 4.9L20 14",
    remove: "M6 6l12 12M18 6L6 18",
    plus: "M12 5v14M5 12h14",
    folder: "M3 7h6l2 2h10v10H3z",
    file: "M6 3h8l4 4v14H6zM14 3v4h4",
    star: "M12 4l2.5 5 5.5.8-4 3.9.9 5.5-4.9-2.6-4.9 2.6.9-5.5-4-3.9 5.5-.8z",
    drive: "M3 13h18v6H3zM5 13l2-8h10l2 8M7 16h.01",
    compact: "M4 9h16v7H4z",
    expand: "M4 9V4h5M20 15v5h-5M4 4l6 6M20 20l-6-6",
    sidebar: "M3 4h18v16H3zM9 4v16",
    pause: "M9 6v12M15 6v12",
    stop: "M7 7h10v10H7z",
    play: "M8 5l11 7-11 7z",
    queue: "M4 6h16M4 12h16M4 18h10",
    browse: "M3 7h6l2 2h10v10H3zM12 13h6M15 10v6",
  };
</script>

<svg
  class="icon"
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.8"
  stroke-linecap="round"
  stroke-linejoin="round"
  role={label ? "img" : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : "true"}
>
  <path d={PATHS[name]} />
</svg>

<style>
  .icon {
    flex: none;
    display: block;
  }
</style>
