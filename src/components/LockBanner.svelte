<script lang="ts">
  import type { DisplayMode } from "../lib/types";

  interface Props {
    displayMode: DisplayMode;
    onUnlock: () => void;
    compact?: boolean;
  }

  let { displayMode, onUnlock, compact = false }: Props = $props();

  let isLocked = $derived(displayMode === "BlackScreen" || displayMode === "Logo");
  let modeLabel = $derived(displayMode === "BlackScreen" ? "BLACK SCREEN" : "LOGO");
  let bgClass = $derived(
    displayMode === "BlackScreen"
      ? "bg-state-black hover:bg-red-600 border-red-400/40"
      : "bg-state-logo hover:bg-violet-600 border-violet-400/40"
  );
</script>

{#if isLocked}
  <button
    type="button"
    data-testid="lock-banner"
    data-lock-mode={displayMode}
    onclick={onUnlock}
    class={`w-full flex items-center justify-center gap-2 border-b font-semibold text-white transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-state-accent ${bgClass} ${
      compact ? "px-3 py-2 text-xs" : "px-4 py-2.5 text-sm"
    }`}
  >
    <span class="inline-block h-2 w-2 rounded-full bg-white animate-pulse" aria-hidden="true"></span>
    <span>LAYAR TERKUNCI: {modeLabel} - Klik untuk kembali Live</span>
  </button>
{/if}
