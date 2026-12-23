<script lang="ts">
  import * as ipc from "../../lib/ipc";
  import type { BibleVerse } from "../../lib/types";

  interface Props {
    canUseIpc: boolean;
    externalQuery?: string;
    onProjectVerses: (verses: BibleVerse[]) => Promise<void>;
    onAddVersesToSchedule: (verses: BibleVerse[]) => void;
    onOpenImportBible: () => void;
  }

  let {
    canUseIpc,
    externalQuery = "",
    onProjectVerses,
    onAddVersesToSchedule,
    onOpenImportBible,
  }: Props = $props();

  let query = $state("");
  let mode = $state<"reference" | "keyword" | null>(null);
  let verses = $state<BibleVerse[]>([]);
  let selectedIds = $state<number[]>([]);
  let lastClickedIdx = $state<number | null>(null);
  let loading = $state(false);
  let errorMsg = $state<string | null>(null);
  let searchTimer: ReturnType<typeof setTimeout> | null = null;

  const selectedVerses = $derived(verses.filter((v) => selectedIds.includes(v.id)));
  const verseRows = $derived(
    verses.map((v, idx) => ({
      v,
      idx,
      checked: selectedIds.includes(v.id),
    }))
  );

  $effect(() => {
    if (externalQuery && externalQuery !== query) {
      query = externalQuery;
      scheduleSearch(externalQuery);
    }
  });

  function scheduleSearch(q: string): void {
    if (searchTimer) clearTimeout(searchTimer);
    if (!q.trim()) {
      verses = [];
      selectedIds = [];
      mode = null;
      errorMsg = null;
      return;
    }
    searchTimer = setTimeout(() => {
      void runSearch(q);
    }, 120);
  }

  async function runSearch(q: string): Promise<void> {
    if (!canUseIpc) {
      errorMsg = "Pencarian Alkitab lokal memerlukan runtime aplikasi desktop Tauri.";
      return;
    }
    loading = true;
    errorMsg = null;
    try {
      const res = await ipc.searchBible(q.trim(), 50);
      mode = res.mode;
      verses = res.verses;
      selectedIds = res.verses.length > 0 && res.mode === "reference" ? res.verses.map((v) => v.id) : [];
    } catch (err) {
      errorMsg = `Gagal mencari Alkitab: ${String(err)}`;
    } finally {
      loading = false;
    }
  }

  function toggleSelect(index: number, event: MouseEvent): void {
    const verse = verses[index];
    if (!verse) return;

    if (event.shiftKey && lastClickedIdx !== null) {
      const start = Math.min(lastClickedIdx, index);
      const end = Math.max(lastClickedIdx, index);
      const rangeIds = verses.slice(start, end + 1).map((v) => v.id);
      selectedIds = Array.from(new Set([...selectedIds, ...rangeIds]));
    } else if (selectedIds.includes(verse.id)) {
      selectedIds = selectedIds.filter((id) => id !== verse.id);
    } else {
      selectedIds = [...selectedIds, verse.id];
    }
    lastClickedIdx = index;
  }

  async function handleProjectSelected(): Promise<void> {
    if (selectedVerses.length === 0) return;
    await onProjectVerses(selectedVerses);
  }

  function handleAddSelectedToSchedule(): void {
    if (selectedVerses.length === 0) return;
    onAddVersesToSchedule(selectedVerses);
  }
</script>

<div data-testid="bible-panel" class="flex h-full flex-col gap-2">
  <!-- Search & Action Strip -->
  <div class="flex flex-wrap items-center gap-2">
    <input
      type="search"
      data-testid="bible-search-input"
      placeholder="Cari referensi (Yoh 3:16-18, 1 Kor 13:4) atau kata kunci (kasih)..."
      value={query}
      oninput={(e) => {
        query = e.currentTarget.value;
        scheduleSearch(query);
      }}
      onkeydown={(e) => {
        if (e.key === "Enter") void runSearch(query);
      }}
      class="min-w-[240px] flex-1 rounded-md border border-border-subtle bg-bg-elevated px-3 py-1.5 text-xs text-text-primary placeholder:text-text-muted focus-visible:outline-2 focus-visible:outline-state-accent"
    />

    <button
      type="button"
      data-testid="bible-project-btn"
      disabled={selectedVerses.length === 0}
      onclick={handleProjectSelected}
      class="rounded-md bg-state-live px-3 py-1.5 text-xs font-semibold text-bg-base hover:bg-emerald-400 disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
    >
      Proyeksikan ({selectedVerses.length})
    </button>

    <button
      type="button"
      data-testid="bible-add-schedule-btn"
      disabled={selectedVerses.length === 0}
      onclick={handleAddSelectedToSchedule}
      class="rounded-md border border-border-strong bg-bg-elevated px-3 py-1.5 text-xs font-medium text-text-primary hover:bg-bg-hover disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
    >
      + ke Jadwal
    </button>

    <button
      type="button"
      data-testid="bible-import-btn"
      disabled={!canUseIpc}
      onclick={onOpenImportBible}
      class="rounded-md border border-border-subtle bg-bg-base px-2.5 py-1.5 text-xs font-medium text-text-secondary hover:bg-bg-hover hover:text-text-primary disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
    >
      Impor Alkitab TB
    </button>
  </div>

  {#if errorMsg}
    <div class="rounded border border-state-black/40 bg-state-black/15 px-3 py-1.5 text-xs text-red-200">
      {errorMsg}
    </div>
  {/if}

  <!-- Verse Results -->
  <div class="flex-1 overflow-y-auto rounded-lg border border-border-subtle bg-bg-base divide-y divide-border-subtle">
    {#if loading}
      <div class="p-4 text-center text-xs text-text-secondary">Mencari ayat Alkitab TB...</div>
    {:else if verses.length === 0}
      <div class="p-4 text-center text-xs text-text-muted">
        {#if query.trim()}
          Tidak ada ayat ditemukan untuk "{query}". Pastikan data Alkitab TB sudah diimpor.
        {:else}
          Ketik referensi seperti <span class="font-mono text-amber-300">Yoh 3:16-18</span> atau kata kunci seperti <span class="font-mono text-amber-300">gembala</span>. Klik dua kali ayat untuk langsung proyeksi.
        {/if}
      </div>
    {:else}
      <div class="flex items-center justify-between bg-bg-surface px-3 py-1 text-[11px] text-text-secondary">
        <span>
          Ditemukan {verses.length} ayat ({mode === "reference" ? "Referensi" : "Kata Kunci FTS5"})
        </span>
        <span class="text-text-muted">Shift+Klik untuk rentang ayat · 2x Klik untuk langsung Live</span>
      </div>
      {#each verseRows as { v, idx, checked } (v.id)}
        <button
          type="button"
          data-testid="bible-verse-row"
          onclick={(e) => toggleSelect(idx, e)}
          ondblclick={() => onProjectVerses([v])}
          class={`flex w-full items-start gap-2.5 px-3 py-2 text-left text-xs transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
            checked ? "bg-state-accent/15" : "hover:bg-bg-surface"
          }`}
        >
          <span
            class={`mt-0.5 shrink-0 rounded px-1.5 py-0.5 font-mono text-[10px] font-bold ${
              checked
                ? "bg-state-accent text-white"
                : "bg-[#FBBF24]/15 text-[#FBBF24]"
            }`}
          >
            {v.reference}
          </span>
          <span class="flex-1 text-text-primary leading-relaxed">{v.text}</span>
        </button>
      {/each}
    {/if}
  </div>
</div>
