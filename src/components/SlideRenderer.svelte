<script lang="ts">
  import { DEFAULT_THEME } from "../lib/defaults";
  import { isVideoFilename, resolveMediaUrl } from "../lib/runtime";
  import type { DisplayMode, Theme } from "../lib/types";

  interface Props {
    text: string;
    reference?: string | null;
    displayMode: DisplayMode;
    theme?: Theme | null;
    lowGpuPreview?: boolean;
    /** Disables <video> decoding entirely (used by lightweight Mobile Remote preview). */
    lightweight?: boolean;
    /** Scales projector typography proportionally inside small 16:9 preview cards. */
    previewMode?: boolean;
    serverPort?: number;
  }

  let {
    text,
    reference = null,
    displayMode,
    theme = null,
    lowGpuPreview = false,
    lightweight = false,
    previewMode = false,
    serverPort = 38450,
  }: Props = $props();

  let containerEl = $state<HTMLDivElement | null>(null);
  let videoEl = $state<HTMLVideoElement | null>(null);
  let containerWidth = $state(1280);

  const activeTheme = $derived(theme ?? DEFAULT_THEME);
  const style = $derived(activeTheme.projectorStyle);

  const bgMediaUrl = $derived(resolveMediaUrl(style.backgroundMedia, serverPort));
  const logoMediaUrl = $derived(resolveMediaUrl(activeTheme.logoMediaPath, serverPort));

  const showVideoBg = $derived(
    !lightweight &&
      style.backgroundType === "video" &&
      Boolean(bgMediaUrl) &&
      (isVideoFilename(style.backgroundMedia) || style.backgroundType === "video")
  );
  const showImageBg = $derived(
    style.backgroundType === "image" && Boolean(bgMediaUrl)
  );

  // Proportional scaling relative to 1280px reference width when rendered in preview cards.
  const scaleFactor = $derived.by(() => {
    if (!previewMode) return 1;
    return Math.max(0.14, Math.min(1, containerWidth / 1280));
  });

  const computedFontSizePx = $derived(
    Math.max(previewMode ? 9 : 20, Math.round(style.fontSizePx * scaleFactor))
  );
  const computedRefFontSizePx = $derived(
    Math.max(previewMode ? 7 : 16, Math.round(style.fontSizePx * 0.4 * scaleFactor))
  );
  const safePaddingPercent = $derived(Math.max(0, Math.min(25, style.paddingPercent ?? 8)));

  const justifyClass = $derived(
    style.textAlign === "left"
      ? "items-start text-left"
      : style.textAlign === "right"
        ? "items-end text-right"
        : "items-center text-center"
  );

  const textVisible = $derived(displayMode === "Live" && text.trim().length > 0);
  const blackVisible = $derived(displayMode === "BlackScreen");
  const logoVisible = $derived(displayMode === "Logo");

  $effect(() => {
    if (!previewMode || !containerEl || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver((entries) => {
      const width = entries[0]?.contentRect?.width;
      if (width && width > 0) {
        containerWidth = width;
      }
    });
    observer.observe(containerEl);
    return () => observer.disconnect();
  });

  $effect(() => {
    if (!videoEl) return;
    if (lowGpuPreview) {
      videoEl.pause();
    } else {
      videoEl.play().catch(() => {
        // Autoplay may be blocked before gesture in non-muted contexts; video is muted.
      });
    }
  });
</script>

<div
  bind:this={containerEl}
  data-testid="slide-renderer"
  data-display-mode={displayMode}
  class="relative h-full w-full overflow-hidden select-none"
  style:background-color={style.backgroundColor || "#0b0e14"}
>
  <!-- Background Layer -->
  {#if showVideoBg && bgMediaUrl}
    <video
      bind:this={videoEl}
      src={bgMediaUrl}
      autoplay={!lowGpuPreview}
      loop
      muted
      playsinline
      class="absolute inset-0 h-full w-full object-cover"
      data-testid="slide-bg-video"
      data-paused={lowGpuPreview ? "true" : "false"}
    ></video>
  {:else if showImageBg && bgMediaUrl}
    <img
      src={bgMediaUrl}
      alt=""
      class="absolute inset-0 h-full w-full object-cover"
      data-testid="slide-bg-image"
    />
  {/if}

  <!-- Subtle readability scrim over image/video backgrounds -->
  {#if showVideoBg || showImageBg}
    <div class="absolute inset-0 bg-black/30 pointer-events-none"></div>
  {/if}

  <!-- Foreground Text Layer (180ms opacity crossfade per DESIGN.md 6.2) -->
  <div
    data-testid="slide-text-layer"
    data-visible={textVisible ? "true" : "false"}
    class={`relative z-10 flex h-full w-full flex-col justify-center transition-opacity duration-[180ms] transition-broadcast ${justifyClass}`}
    style:padding={`${safePaddingPercent}%`}
    style:opacity={textVisible ? 1 : 0}
  >
    {#key `${text}|${reference ?? ""}`}
      <div
        data-testid="slide-text"
        class="w-full whitespace-pre-line font-bold leading-[1.25] break-words"
        style:font-family={`"${style.fontFamily}", "Plus Jakarta Sans", "Inter", system-ui, sans-serif`}
        style:font-size={`${computedFontSizePx}px`}
        style:color={style.textColor || "#ffffff"}
        style:text-shadow={style.textShadow || "0 4px 16px rgba(0, 0, 0, 0.75)"}
      >
        {text}
      </div>

      {#if reference && reference.trim().length > 0}
        <div
          data-testid="slide-reference"
          class="mt-3 inline-flex items-center rounded-full bg-black/45 px-3 py-1 font-semibold tracking-wide text-amber-200"
          style:font-size={`${computedRefFontSizePx}px`}
          style:text-shadow="0 2px 6px rgba(0, 0, 0, 0.85)"
        >
          {reference}
        </div>
      {/if}
    {/key}
  </div>

  <!-- BlackScreen Lock Overlay -->
  <div
    data-testid="projector-black-overlay"
    data-active={blackVisible ? "true" : "false"}
    class="pointer-events-none absolute inset-0 z-20 bg-black transition-opacity duration-[180ms] transition-broadcast"
    style:opacity={blackVisible ? 1 : 0}
  ></div>

  <!-- Logo Lock Overlay -->
  <div
    data-testid="projector-logo-overlay"
    data-active={logoVisible ? "true" : "false"}
    class="pointer-events-none absolute inset-0 z-30 flex items-center justify-center bg-[#0b0e14] transition-opacity duration-[180ms] transition-broadcast"
    style:opacity={logoVisible ? 1 : 0}
  >
    {#if logoMediaUrl}
      <img
        src={logoMediaUrl}
        alt="Logo Ibadah"
        class="max-h-[65%] max-w-[65%] object-contain"
      />
    {:else}
      <div class="flex flex-col items-center gap-2 text-center">
        <div
          class="flex items-center justify-center rounded-2xl border border-state-logo/50 bg-state-logo/15 font-display font-bold tracking-wider text-white"
          style:width={previewMode ? "48px" : "120px"}
          style:height={previewMode ? "48px" : "120px"}
          style:font-size={previewMode ? "16px" : "36px"}
        >
          RWP
        </div>
        {#if !previewMode}
          <span class="text-lg font-medium tracking-[0.2em] text-text-secondary uppercase">
            Worship Presenter
          </span>
        {/if}
      </div>
    {/if}
  </div>

  <!-- Low-GPU paused indicator inside Operator preview only -->
  {#if previewMode && lowGpuPreview && showVideoBg}
    <div
      data-testid="low-gpu-paused-badge"
      class="pointer-events-none absolute top-2 left-2 z-40 rounded bg-bg-base/85 px-2 py-0.5 text-[10px] font-medium text-state-clear border border-state-clear/40"
    >
      Video Dijeda (Hemat GPU)
    </div>
  {/if}
</div>
