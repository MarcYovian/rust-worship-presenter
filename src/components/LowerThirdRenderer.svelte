<script lang="ts">
  import { DEFAULT_OBS_STYLE } from "../lib/defaults";
  import { formatLowerThirdText, MIN_OBS_FONT_SIZE_PX } from "../lib/lowerThirdFormatter";
  import type { DisplayMode, ObsLowerThirdStyle } from "../lib/types";

  interface Props {
    text: string;
    reference?: string | null;
    displayMode: DisplayMode;
    style?: ObsLowerThirdStyle | null;
    /** Proportional scale for 16:9 preview box inside Operator UI. */
    previewMode?: boolean;
  }

  let {
    text,
    reference = null,
    displayMode,
    style = null,
    previewMode = false,
  }: Props = $props();

  let wrapperEl = $state<HTMLDivElement | null>(null);
  let containerWidthPx = $state(1920);

  const activeStyle = $derived(style ?? DEFAULT_OBS_STYLE);

  $effect(() => {
    if (!wrapperEl || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver((entries) => {
      const width = entries[0]?.contentRect?.width;
      if (width && width > 0) {
        containerWidthPx = width;
      }
    });
    observer.observe(wrapperEl);
    return () => observer.disconnect();
  });

  // In preview mode, scale visually against a 1920px broadcast frame while keeping layout identical.
  const previewScale = $derived(previewMode ? Math.max(0.15, Math.min(1, containerWidthPx / 1920)) : 1);

  const effectiveSafeWidth = $derived(
    previewMode ? 1728 : Math.max(320, Math.round(containerWidthPx * 0.9))
  );

  const formatted = $derived(
    formatLowerThirdText({
      text,
      fontSizePx: activeStyle.fontSizePx,
      maxLines: activeStyle.maxLines,
      autoFitLongText: activeStyle.autoFitLongText,
      containerWidthPx: effectiveSafeWidth,
      minFontSizePx: MIN_OBS_FONT_SIZE_PX,
    })
  );

  // FR-005 & DESIGN.md 6.3: On ClearText, BlackScreen, or Logo, fade to opacity 0 (100% transparent).
  const isVisible = $derived(displayMode === "Live" && formatted.lines.length > 0);

  const renderedFontSizePx = $derived(
    previewMode
      ? Math.max(8, Math.round(formatted.fontSizePx * previewScale))
      : formatted.fontSizePx
  );
  const renderedRefFontSizePx = $derived(
    previewMode
      ? Math.max(7, Math.round(formatted.fontSizePx * 0.48 * previewScale))
      : Math.max(16, Math.round(formatted.fontSizePx * 0.48))
  );
  const renderedBottomPx = $derived(Math.round((activeStyle.bottomMarginPx ?? 48) * previewScale));
  const renderedBoxRadiusPx = $derived(Math.round((activeStyle.backdropRadiusPx ?? 12) * previewScale));
</script>

<div
  bind:this={wrapperEl}
  data-testid="obs-lower-third"
  data-visible={isVisible ? "true" : "false"}
  data-display-mode={displayMode}
  data-font-size={formatted.fontSizePx}
  class="pointer-events-none absolute inset-0 overflow-hidden bg-transparent select-none transition-opacity duration-[150ms] transition-broadcast"
  style:opacity={isVisible ? 1 : 0}
>
  <!-- Optional subtle bottom gradient backdrop (fades out cleanly to 100% transparent) -->
  {#if activeStyle.backdropMode === "gradient"}
    <div
      class="obs-bottom-gradient absolute inset-x-0 bottom-0"
      style:height={previewMode ? "42%" : "30%"}
    ></div>
  {/if}

  <!-- Lower-Third Content Container -->
  <div
    class="absolute inset-x-[5%] flex flex-col items-center justify-end"
    style:bottom={`${renderedBottomPx}px`}
  >
    <div
      class={`max-w-full text-center ${
        activeStyle.backdropMode === "box" ? "px-6 py-3" : ""
      }`}
      style:background-color={
        activeStyle.backdropMode === "box"
          ? activeStyle.backdropColor || "rgba(11, 14, 20, 0.55)"
          : "transparent"
      }
      style:border-radius={
        activeStyle.backdropMode === "box" ? `${renderedBoxRadiusPx}px` : "0px"
      }
      style:padding={
        activeStyle.backdropMode === "box"
          ? `${Math.max(4, Math.round(12 * previewScale))}px ${Math.max(8, Math.round(24 * previewScale))}px`
          : "0px"
      }
    >
      <div
        data-testid="obs-slide-text"
        class="obs-text-outline font-bold leading-[1.2] break-words"
        style:font-family={`"${activeStyle.fontFamily}", "Plus Jakarta Sans", "Inter", system-ui, sans-serif`}
        style:font-size={`${renderedFontSizePx}px`}
        style:color={activeStyle.textColor || "#ffffff"}
        style:text-shadow={
          activeStyle.textShadow || "0 2px 8px rgba(0, 0, 0, 0.9), 0 0 2px rgba(0, 0, 0, 0.95)"
        }
      >
        {#each formatted.lines as line, idx (idx)}
          <div>{line}</div>
        {/each}
      </div>

      {#if reference && reference.trim().length > 0}
        <div
          data-testid="obs-slide-reference"
          class="obs-text-outline mt-1.5 inline-block rounded-full bg-black/45 px-3 py-0.5 font-semibold tracking-wide text-amber-200"
          style:font-size={`${renderedRefFontSizePx}px`}
        >
          {reference}
        </div>
      {/if}
    </div>
  </div>
</div>
