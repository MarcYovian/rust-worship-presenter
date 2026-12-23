<script lang="ts">
  import LockBanner from "../../components/LockBanner.svelte";
  import { getSectionColor } from "../../lib/sectionColors";
  import type { DisplayMode, ScheduleItemSummary } from "../../lib/types";

  interface Props {
    activeItem: ScheduleItemSummary | null;
    activeSlideIndex: number;
    selectedSlideIndex: number;
    displayMode: DisplayMode;
    columns: number;
    onColumnsChange: (cols: number) => void;
    onSelectSlide: (slideIndex: number) => void;
    onUnlockLive: () => void;
    onEditActiveItem?: () => void;
  }

  let {
    activeItem,
    activeSlideIndex,
    selectedSlideIndex,
    displayMode,
    columns,
    onColumnsChange,
    onSelectSlide,
    onUnlockLive,
    onEditActiveItem,
  }: Props = $props();

  const slideCards = $derived(
    (activeItem?.slides ?? []).map((slide, idx) => {
      const isLive = idx === activeSlideIndex;
      return {
        slide,
        idx,
        isLive,
        isSelected: idx === selectedSlideIndex && !isLive,
        token: getSectionColor(slide.sectionType, slide.sectionLabel, activeItem?.itemType),
      };
    })
  );
</script>

<section
  data-testid="slide-grid-panel"
  class="flex min-w-0 flex-1 flex-col overflow-hidden bg-bg-base"
>
  <!-- Lock Banner immediately above Slide Grid when BlackScreen or Logo is locked -->
  <LockBanner {displayMode} onUnlock={onUnlockLive} />

  <!-- Item Header Bar -->
  <div class="flex items-center justify-between gap-2 border-b border-border-subtle bg-bg-surface/60 px-4 py-2">
    <div class="flex min-w-0 items-center gap-2">
      <h2 class="truncate text-sm font-bold text-text-primary">
        {activeItem?.title || "Pilih Lagu, Ayat, atau Jadwal"}
      </h2>
      {#if activeItem}
        <span class="shrink-0 rounded bg-bg-elevated px-2 py-0.5 font-mono text-[11px] text-text-secondary tabular-nums">
          {activeItem.slides.length} slide
        </span>
      {/if}
    </div>

    {#if activeItem && onEditActiveItem && (activeItem.itemType === "song" || activeItem.itemType === "announcement")}
      <button
        type="button"
        onclick={onEditActiveItem}
        class="shrink-0 rounded border border-border-subtle bg-bg-elevated px-2.5 py-1 text-xs font-medium text-text-secondary hover:bg-bg-hover hover:text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        Edit Konten
      </button>
    {/if}
  </div>

  <!-- Dense FreeShow-Style 16:9 Slide Grid -->
  <div class="flex-1 overflow-y-auto p-3">
    {#if !activeItem || activeItem.slides.length === 0}
      <div class="flex h-full flex-col items-center justify-center rounded-xl border border-dashed border-border-subtle p-8 text-center">
        <p class="text-sm font-semibold text-text-secondary">
          Belum ada slide yang dipilih
        </p>
        <p class="mt-1 max-w-sm text-xs text-text-muted">
          Pilih item dari Jadwal Ibadah di kiri, atau pilih lagu/ayat Alkitab dari laci bawah untuk memproyeksikan slide.
        </p>
      </div>
    {:else}
      <div
        data-testid="operator-slide-grid"
        class="grid gap-2.5"
        style:grid-template-columns={`repeat(${columns}, minmax(0, 1fr))`}
      >
        {#each slideCards as { slide, idx, isLive, isSelected, token } (slide.index)}
          <button
            type="button"
            data-testid="operator-slide-card"
            data-slide-index={idx}
            data-live={isLive ? "true" : "false"}
            onclick={() => onSelectSlide(idx)}
            class={`group relative flex aspect-video flex-col overflow-hidden rounded-lg bg-bg-elevated text-left transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
              isLive
                ? "border-2 border-state-live shadow-[0_0_0_1px_rgba(16,185,129,0.3)]"
                : isSelected
                  ? "border-2 border-state-accent"
                  : "border border-border-subtle hover:border-border-strong hover:bg-bg-hover/70"
            }`}
          >
            <!-- Slide text preview -->
            <div class="flex flex-1 flex-col items-center justify-center overflow-hidden px-2.5 py-1.5 text-center">
              <p class="line-clamp-3 whitespace-pre-line text-[11px] font-semibold leading-snug text-text-primary">
                {slide.text}
              </p>
              {#if slide.reference}
                <span class="mt-0.5 truncate text-[10px] font-medium text-amber-300">
                  {slide.reference}
                </span>
              {/if}
            </div>

            <!-- Thin FreeShow-style bottom accent bar + compact index, label & inline LIVE badge -->
            <div class="shrink-0 bg-bg-base/85">
              <div class="flex items-center justify-between gap-1.5 px-2 py-1 text-[10px]">
                <span class="min-w-0 truncate font-semibold text-text-secondary tabular-nums">
                  <span class="font-mono text-text-muted">{idx + 1}</span>
                  {" "}
                  <span style:color={token.hex}>{slide.sectionLabel}</span>
                </span>
                {#if isLive}
                  <span
                    data-testid="slide-live-badge"
                    class="shrink-0 rounded bg-state-live px-1.5 py-0.5 font-mono text-[9px] font-bold leading-none tracking-wider text-bg-base"
                  >
                    LIVE
                  </span>
                {/if}
              </div>
              <div class="h-[3px] w-full" style:background-color={token.hex}></div>
            </div>
          </button>
        {/each}
      </div>
    {/if}
  </div>

  <!-- Grid Bottom Bar with Zoom Slider (2..6 columns) -->
  <div class="flex h-8 shrink-0 items-center justify-between border-t border-border-subtle bg-bg-surface px-4 text-[11px] text-text-secondary">
    <span class="tabular-nums">
      {#if activeItem && activeItem.slides.length > 0}
        Slide {activeSlideIndex + 1} dari {activeItem.slides.length}
      {:else}
        0 slide
      {/if}
    </span>

    <label class="flex items-center gap-2">
      <span class="text-text-muted">Kolom Grid:</span>
      <input
        type="range"
        data-testid="grid-zoom-slider"
        min="2"
        max="6"
        step="1"
        value={columns}
        oninput={(e) => onColumnsChange(Number(e.currentTarget.value))}
        class="w-24 accent-state-accent cursor-pointer"
      />
      <span class="w-4 text-right font-mono tabular-nums text-text-primary">{columns}</span>
    </label>
  </div>
</section>
