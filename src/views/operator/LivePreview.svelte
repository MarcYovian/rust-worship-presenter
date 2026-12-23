<script lang="ts">
  import LowerThirdRenderer from "../../components/LowerThirdRenderer.svelte";
  import SlideRenderer from "../../components/SlideRenderer.svelte";
  import type { PresentationState, Theme } from "../../lib/types";

  interface Props {
    presentation: PresentationState;
    theme: Theme;
  }

  let { presentation, theme }: Props = $props();

  let previewMode = $state<"projector" | "obs">("projector");

  const statusPill = $derived.by(() => {
    switch (presentation.displayMode) {
      case "Live":
        return { label: "LIVE", cls: "bg-state-live text-bg-base" };
      case "ClearText":
        return { label: "CLEAR TEXT", cls: "bg-state-clear text-bg-base" };
      case "BlackScreen":
        return { label: "BLACK LOCK", cls: "bg-state-black text-white" };
      case "Logo":
        return { label: "LOGO LOCK", cls: "bg-state-logo text-white" };
    }
  });
</script>

<div data-testid="live-preview-panel" class="space-y-2">
  <div class="flex items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <span class="text-xs font-bold uppercase tracking-wider text-text-secondary">
        Live Preview
      </span>
      <span class={`rounded px-1.5 py-0.5 font-mono text-[10px] font-bold ${statusPill.cls}`}>
        {statusPill.label}
      </span>
    </div>

    <!-- Proyektor | OBS Toggle (DESIGN.md 6.1) -->
    <div class="inline-flex rounded-md border border-border-subtle bg-bg-base p-0.5 text-[11px]">
      <button
        type="button"
        data-testid="preview-tab-projector"
        onclick={() => (previewMode = "projector")}
        class={`rounded px-2.5 py-1 font-medium transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
          previewMode === "projector"
            ? "bg-bg-elevated text-text-primary"
            : "text-text-secondary hover:text-text-primary"
        }`}
      >
        Proyektor
      </button>
      <button
        type="button"
        data-testid="preview-tab-obs"
        onclick={() => (previewMode = "obs")}
        class={`rounded px-2.5 py-1 font-medium transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
          previewMode === "obs"
            ? "bg-bg-elevated text-text-primary"
            : "text-text-secondary hover:text-text-primary"
        }`}
      >
        OBS
      </button>
    </div>
  </div>

  <!-- 16:9 Live Preview Canvas -->
  <div
    data-testid="live-preview-canvas"
    data-preview-surface={previewMode}
    class={`relative aspect-video w-full overflow-hidden rounded-lg border border-border-strong ${
      previewMode === "obs" ? "obs-checkerboard" : "bg-black"
    }`}
  >
    {#if previewMode === "projector"}
      <SlideRenderer
        text={presentation.currentSlideText}
        reference={presentation.currentSlideReference}
        displayMode={presentation.displayMode}
        {theme}
        lowGpuPreview={presentation.lowGpuPreview}
        previewMode={true}
      />
    {:else}
      <LowerThirdRenderer
        text={presentation.currentSlideText}
        reference={presentation.currentSlideReference}
        displayMode={presentation.displayMode}
        style={theme.obsLowerThirdStyle}
        previewMode={true}
      />
      <span class="pointer-events-none absolute top-2 left-2 rounded bg-bg-base/80 px-1.5 py-0.5 font-mono text-[10px] text-text-secondary">
        OBS Alpha Canvas
      </span>
    {/if}
  </div>
</div>
