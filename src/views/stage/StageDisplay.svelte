<script lang="ts">
  import { onMount } from "svelte";
  import ConnectionPill from "../../components/ConnectionPill.svelte";
  import { DEFAULT_PRESENTATION_STATE } from "../../lib/defaults";
  import { resolveWsUrl } from "../../lib/runtime";
  import { getSectionColor } from "../../lib/sectionColors";
  import type { PresentationState, ServerEvent } from "../../lib/types";
  import { WorshipWsClient, type ConnectionStatus } from "../../lib/wsClient";

  interface Props {
    embedded?: boolean;
  }

  let { embedded = false }: Props = $props();

  let presentation = $state<PresentationState>({ ...DEFAULT_PRESENTATION_STATE });
  let connectionStatus = $state<ConnectionStatus>("connecting");
  let clockText = $state(formatClock(new Date()));

  function formatClock(date: Date): string {
    const hh = String(date.getHours()).padStart(2, "0");
    const mm = String(date.getMinutes()).padStart(2, "0");
    const ss = String(date.getSeconds()).padStart(2, "0");
    return `${hh}:${mm}:${ss}`;
  }

  function handleEvent(event: ServerEvent): void {
    switch (event.type) {
      case "StateSnapshot":
        presentation = event.state;
        break;
      case "PresentationUpdated":
        presentation = event.state;
        break;
    }
  }

  const sectionToken = $derived(getSectionColor(undefined, presentation.activeSectionLabel));
  const slideCounter = $derived(
    presentation.totalSlides > 0
      ? `${presentation.activeSlideIndex + 1}/${presentation.totalSlides}`
      : "0/0"
  );

  const modeBadge = $derived.by(() => {
    switch (presentation.displayMode) {
      case "BlackScreen":
        return { label: "BLACK SCREEN", cls: "bg-state-black/25 text-red-300 border-state-black/60" };
      case "Logo":
        return { label: "LOGO", cls: "bg-state-logo/25 text-violet-300 border-state-logo/60" };
      case "ClearText":
        return { label: "CLEAR TEXT", cls: "bg-state-clear/25 text-amber-300 border-state-clear/60" };
      default:
        return null;
    }
  });

  onMount(() => {
    const timer = setInterval(() => {
      clockText = formatClock(new Date());
    }, 1000);

    const client = new WorshipWsClient({
      url: resolveWsUrl("/ws/view"),
      onEvent: handleEvent,
      onStatusChange: (status) => {
        connectionStatus = status;
      },
    });
    client.connect();

    return () => {
      clearInterval(timer);
      client.disconnect();
    };
  });
</script>

<!-- Read-only Stage Display: pure #000000 background, 3 vertical zones (10% / 65% / 25%) -->
<main
  data-testid="stage-display"
  class={`flex flex-col overflow-hidden bg-black text-white select-none ${
    embedded ? "h-full w-full" : "h-dvh w-screen"
  }`}
>
  <!-- Zone 1: Header (10%) -->
  <header class="flex h-[10%] min-h-[56px] items-center justify-between border-b border-border-subtle px-6 lg:px-10">
    <div class="flex min-w-0 items-center gap-3">
      {#if presentation.activeSectionLabel}
        <span
          data-testid="stage-section-label"
          class="rounded px-2.5 py-1 text-sm font-bold uppercase tracking-wider"
          style:color={sectionToken.hex}
          style:background-color={sectionToken.badgeBg}
        >
          {presentation.activeSectionLabel}
        </span>
      {/if}
      <span data-testid="stage-slide-counter" class="text-lg font-semibold text-text-secondary tabular-nums">
        {slideCounter}
      </span>
      {#if presentation.activeItemTitle}
        <span class="hidden truncate text-base text-text-muted sm:inline">
          · {presentation.activeItemTitle}
        </span>
      {/if}
      {#if modeBadge}
        <span
          data-testid="stage-mode-badge"
          class={`rounded border px-2 py-0.5 text-xs font-bold tracking-wider ${modeBadge.cls}`}
        >
          {modeBadge.label}
        </span>
      {/if}
    </div>

    <div class="flex items-center gap-4 shrink-0">
      <ConnectionPill status={connectionStatus} />
      <time
        data-testid="stage-clock"
        class="font-mono text-2xl font-bold tracking-wider text-white tabular-nums lg:text-3xl"
      >
        {clockText}
      </time>
    </div>
  </header>

  <!-- Zone 2: Active Lyrics (65%) -->
  <section class="flex h-[65%] flex-col items-center justify-center overflow-hidden px-8 py-4 text-center lg:px-14">
    {#if presentation.currentSlideText.trim().length > 0}
      <div
        data-testid="stage-active-text"
        class="max-w-6xl whitespace-pre-line font-sans font-bold leading-[1.2] text-white break-words"
        style:font-size="clamp(2.25rem, 5vw, 4.5rem)"
      >
        {presentation.currentSlideText}
      </div>
      {#if presentation.currentSlideReference}
        <div
          data-testid="stage-reference"
          class="mt-4 rounded-full border border-amber-300/30 bg-amber-400/10 px-4 py-1 text-lg font-semibold text-amber-200 lg:text-2xl"
        >
          {presentation.currentSlideReference}
        </div>
      {/if}
    {:else}
      <div data-testid="stage-active-text" class="text-2xl font-medium text-text-muted">
        Menunggu slide aktif...
      </div>
    {/if}
  </section>

  <!-- Zone 3: Next Slide Preview (25%) -->
  <footer class="flex h-[25%] flex-col justify-center overflow-hidden border-t border-border-subtle px-8 py-3 lg:px-14">
    <div class="flex items-start gap-3">
      <span class="mt-1 shrink-0 font-mono text-sm font-bold tracking-widest text-amber-200 uppercase lg:text-base">
        NEXT:
      </span>
      <div
        data-testid="stage-next-text"
        class="line-clamp-3 whitespace-pre-line font-medium leading-[1.25] text-[#FDE68A]"
        style:font-size="clamp(1.25rem, 2.8vw, 2.25rem)"
      >
        {presentation.nextSlideText?.trim() || "Akhir item"}
      </div>
    </div>
  </footer>
</main>
