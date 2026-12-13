<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { isLinux } from "./platform";

  type ResizeDirection = Parameters<ReturnType<typeof getCurrentWindow>["startResizeDragging"]>[0];

  let { cornerOnWindows = false, onResizeStart }: { cornerOnWindows?: boolean; onResizeStart?: () => void } = $props();

  const win = getCurrentWindow();
  const allHandles: { dir: ResizeDirection; cls: string }[] = [
    { dir: "North", cls: "n" },
    { dir: "South", cls: "s" },
    { dir: "East", cls: "e" },
    { dir: "West", cls: "w" },
    { dir: "NorthWest", cls: "nw" },
    { dir: "NorthEast", cls: "ne" },
    { dir: "SouthWest", cls: "sw" },
    { dir: "SouthEast", cls: "se" },
  ];
  const handles = $derived(isLinux ? allHandles : cornerOnWindows ? [allHandles[7]] : []);

  function start(direction: ResizeDirection, event: PointerEvent) {
    if (event.button !== 0) return;
    event.preventDefault();
    event.stopPropagation();
    onResizeStart?.();
    void win.startResizeDragging(direction).catch(() => {});
  }
</script>

{#each handles as handle (handle.dir)}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="resize-handle {handle.cls}"
    class:grip={isLinux && handle.cls === "se"}
    aria-hidden="true"
    data-tauri-drag-region="false"
    onpointerdown={(event) => start(handle.dir, event)}
    onmousedown={(event) => { if (event.button === 0) event.stopPropagation(); }}
  ></div>
{/each}

<style>
  .resize-handle {
    position: fixed;
    z-index: 40;
    touch-action: none;
    user-select: none;
  }

  .n { top: 0; left: 6px; right: 6px; height: 4px; cursor: ns-resize; }
  .s { bottom: 0; left: 10px; right: 14px; height: 5px; cursor: ns-resize; }
  .w { top: 6px; bottom: 10px; left: 0; width: 4px; cursor: ew-resize; }
  .e { top: 6px; bottom: 14px; right: 0; width: 4px; cursor: ew-resize; }
  .nw { top: 0; left: 0; width: 6px; height: 6px; cursor: nwse-resize; }
  .ne { top: 0; right: 0; width: 6px; height: 6px; cursor: nesw-resize; }
  .sw { bottom: 0; left: 0; width: 10px; height: 10px; cursor: nesw-resize; }
  .se { bottom: 0; right: 0; width: 14px; height: 14px; cursor: nwse-resize; }

  .se.grip::after {
    content: "";
    position: absolute;
    right: 3px;
    bottom: 3px;
    width: 7px;
    height: 7px;
    background: linear-gradient(
      135deg,
      transparent 0 42%,
      currentColor 42% 52%,
      transparent 52% 68%,
      currentColor 68% 78%,
      transparent 78%
    );
    opacity: 0.16;
    transition: opacity 140ms;
    pointer-events: none;
  }

  .se.grip:hover::after {
    opacity: 0.45;
  }
</style>
