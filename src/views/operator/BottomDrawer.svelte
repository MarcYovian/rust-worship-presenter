<script lang="ts">
  import ThemeEditor from "../../components/ThemeEditor.svelte";
  import { formatBytes } from "../../lib/defaults";
  import { resolveMediaUrl } from "../../lib/runtime";
  import type {
    BibleVerse,
    MediaAsset,
    SaveThemeInput,
    SongSummary,
    Theme,
  } from "../../lib/types";
  import BiblePanel from "./BiblePanel.svelte";

  export type DrawerTab = "songs" | "scripture" | "media" | "themes";

  interface Props {
    activeTab: DrawerTab;
    collapsed: boolean;
    canUseIpc: boolean;
    songs: SongSummary[];
    songSearchQuery: string;
    mediaAssets: MediaAsset[];
    themes: Theme[];
    activeTheme: Theme;
    obsUrl: string;
    onTabChange: (tab: DrawerTab) => void;
    onToggleCollapse: () => void;
    onSongSearchChange: (q: string) => void;
    onNewSong: () => void;
    onEditSong: (songId: string) => void;
    onDeleteSong: (songId: string) => void;
    onAddSongToSchedule: (songId: string) => void;
    onProjectSong: (songId: string) => void;
    onOpenImport: (kind: "songs" | "bible") => void;
    onProjectBibleVerses: (verses: BibleVerse[]) => Promise<void>;
    onAddBibleVersesToSchedule: (verses: BibleVerse[]) => void;
    onImportMedia: () => Promise<MediaAsset | null>;
    onApplyMediaAsBackground: (asset: MediaAsset) => Promise<void>;
    onApplyMediaAsLogo: (asset: MediaAsset) => Promise<void>;
    onSelectTheme: (themeId: string) => void;
    onSaveTheme: (input: SaveThemeInput) => Promise<void>;
    onPreviewDraftTheme: (draft: Theme) => void;
  }

  let {
    activeTab,
    collapsed,
    canUseIpc,
    songs,
    songSearchQuery,
    mediaAssets,
    themes,
    activeTheme,
    obsUrl,
    onTabChange,
    onToggleCollapse,
    onSongSearchChange,
    onNewSong,
    onEditSong,
    onDeleteSong,
    onAddSongToSchedule,
    onProjectSong,
    onOpenImport,
    onProjectBibleVerses,
    onAddBibleVersesToSchedule,
    onImportMedia,
    onApplyMediaAsBackground,
    onApplyMediaAsLogo,
    onSelectTheme,
    onSaveTheme,
    onPreviewDraftTheme,
  }: Props = $props();

  const TABS: Array<{ id: DrawerTab; label: string }> = [
    { id: "songs", label: "Songs" },
    { id: "scripture", label: "Scripture (Alkitab TB)" },
    { id: "media", label: "Media" },
    { id: "themes", label: "Themes (Proyektor & OBS)" },
  ];

  const mediaCards = $derived(
    mediaAssets.map((asset) => ({
      asset,
      mediaUrl: resolveMediaUrl(asset.filename),
    }))
  );
</script>

<section
  data-testid="bottom-drawer"
  data-collapsed={collapsed ? "true" : "false"}
  class={`flex shrink-0 flex-col border-t border-border-subtle bg-bg-surface transition-[height] duration-150 ${
    collapsed ? "h-10" : "h-64 lg:h-72"
  }`}
>
  <!-- Drawer Tab Bar + Import + Live Search (DESIGN.md 6.1) -->
  <div class="flex h-10 shrink-0 items-center justify-between gap-2 border-b border-border-subtle px-3">
    <div class="flex items-center gap-1 overflow-x-auto">
      {#each TABS as tab (tab.id)}
        <button
          type="button"
          data-testid={`drawer-tab-${tab.id}`}
          onclick={() => {
            onTabChange(tab.id);
            if (collapsed) onToggleCollapse();
          }}
          class={`shrink-0 rounded-md px-2.5 py-1 text-xs font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
            activeTab === tab.id && !collapsed
              ? "bg-bg-elevated text-text-primary border border-border-strong"
              : "text-text-secondary hover:bg-bg-hover hover:text-text-primary"
          }`}
        >
          {tab.label}
        </button>
      {/each}
    </div>

    <div class="flex items-center gap-2 shrink-0">
      <button
        type="button"
        data-testid="btn-open-import"
        disabled={!canUseIpc}
        onclick={() => onOpenImport(activeTab === "scripture" ? "bible" : "songs")}
        class="rounded border border-border-subtle bg-bg-elevated px-2.5 py-1 text-[11px] font-medium text-text-secondary hover:bg-bg-hover hover:text-text-primary disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        Impor TXT/JSON
      </button>

      <!-- Live Search Box (bottom right per DESIGN.md 6.1) -->
      <input
        type="search"
        data-testid="drawer-search-input"
        placeholder={activeTab === "scripture" ? "Cari ayat..." : "Live search lagu & lirik..."}
        value={songSearchQuery}
        oninput={(e) => {
          onSongSearchChange(e.currentTarget.value);
          if (collapsed) onToggleCollapse();
        }}
        class="w-44 rounded-md border border-border-subtle bg-bg-base px-2.5 py-1 text-xs text-text-primary placeholder:text-text-muted focus-visible:outline-2 focus-visible:outline-state-accent lg:w-60"
      />

      <button
        type="button"
        data-testid="drawer-collapse-btn"
        onclick={onToggleCollapse}
        title={collapsed ? "Buka laci bawah" : "Lipat laci bawah"}
        class="rounded border border-border-subtle bg-bg-elevated px-2 py-1 text-[11px] text-text-secondary hover:bg-bg-hover hover:text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        {collapsed ? "▲ Buka" : "▼ Lipat"}
      </button>
    </div>
  </div>

  <!-- Drawer Body -->
  {#if !collapsed}
    <div class="min-h-0 flex-1 overflow-y-auto p-3">
      {#if activeTab === "songs"}
        <div class="space-y-2">
          <div class="flex items-center justify-between">
            <span class="text-xs font-semibold text-text-secondary tabular-nums">
              Bank Lagu Lokal ({songs.length})
            </span>
            <button
              type="button"
              data-testid="btn-new-song"
              disabled={!canUseIpc}
              onclick={onNewSong}
              class="rounded-md bg-state-accent px-2.5 py-1 text-xs font-semibold text-white hover:bg-blue-500 disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
            >
              + Lagu Baru
            </button>
          </div>

          {#if songs.length === 0}
            <div class="rounded-lg border border-dashed border-border-subtle py-8 text-center text-xs text-text-muted">
              {#if songSearchQuery.trim()}
                Tidak ditemukan lagu untuk kata kunci "{songSearchQuery}".
              {:else}
                Bank lagu masih kosong. Klik <strong class="text-text-secondary">+ Lagu Baru</strong> atau <strong class="text-text-secondary">Impor TXT/JSON</strong>.
              {/if}
            </div>
          {:else}
            <div class="grid grid-cols-1 gap-1.5 md:grid-cols-2 xl:grid-cols-3">
              {#each songs as song (song.id)}
                <div
                  data-testid="song-bank-item"
                  class="flex items-center justify-between gap-2 rounded-lg border border-border-subtle bg-bg-elevated/70 px-3 py-2 hover:border-border-strong"
                >
                  <div class="min-w-0 flex-1">
                    <div class="truncate text-xs font-semibold text-text-primary">
                      {song.title}
                    </div>
                    <div class="truncate text-[11px] text-text-secondary">
                      {song.author || "Tanpa penulis"} · {song.sectionCount} bagian
                    </div>
                    {#if song.snippet}
                      <div class="truncate text-[10px] text-text-muted">{song.snippet}</div>
                    {/if}
                  </div>
                  <div class="flex shrink-0 items-center gap-1">
                    <button
                      type="button"
                      disabled={!canUseIpc}
                      onclick={() => onProjectSong(song.id)}
                      title="Tampilkan langsung (Live)"
                      class="rounded bg-state-live/20 px-2 py-1 text-[11px] font-bold text-state-live hover:bg-state-live hover:text-bg-base cursor-pointer"
                    >
                      Live
                    </button>
                    <button
                      type="button"
                      disabled={!canUseIpc}
                      onclick={() => onAddSongToSchedule(song.id)}
                      title="Tambahkan ke Jadwal Ibadah"
                      class="rounded border border-border-subtle bg-bg-base px-2 py-1 text-[11px] text-text-primary hover:bg-bg-hover cursor-pointer"
                    >
                      + Jadwal
                    </button>
                    <button
                      type="button"
                      disabled={!canUseIpc}
                      onclick={() => onEditSong(song.id)}
                      title="Edit lagu"
                      class="rounded p-1 text-xs text-text-secondary hover:bg-bg-hover hover:text-text-primary cursor-pointer"
                    >
                      ✎
                    </button>
                    <button
                      type="button"
                      disabled={!canUseIpc}
                      onclick={() => onDeleteSong(song.id)}
                      title="Hapus lagu"
                      class="rounded p-1 text-xs text-text-muted hover:bg-state-black/20 hover:text-red-300 cursor-pointer"
                    >
                      ✕
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {:else if activeTab === "scripture"}
        <BiblePanel
          {canUseIpc}
          externalQuery={activeTab === "scripture" ? songSearchQuery : ""}
          onProjectVerses={onProjectBibleVerses}
          onAddVersesToSchedule={onAddBibleVersesToSchedule}
          onOpenImportBible={() => onOpenImport("bible")}
        />
      {:else if activeTab === "media"}
        <div class="space-y-2.5">
          <div class="flex items-center justify-between">
            <span class="text-xs font-semibold text-text-secondary tabular-nums">
              Aset Media Lokal ({mediaAssets.length}) — PNG, JPG, WebP, MP4, WebM
            </span>
            <button
              type="button"
              disabled={!canUseIpc}
              onclick={() => void onImportMedia()}
              class="rounded-md bg-state-accent px-3 py-1 text-xs font-semibold text-white hover:bg-blue-500 disabled:opacity-40 cursor-pointer"
            >
              + Unggah Gambar / Video
            </button>
          </div>

          {#if mediaAssets.length === 0}
            <div class="rounded-lg border border-dashed border-border-subtle py-8 text-center text-xs text-text-muted">
              Belum ada media lokal. Unggah gambar atau video looping untuk latar belakang Proyektor atau Logo gereja.
            </div>
          {:else}
            <div class="grid grid-cols-2 gap-2.5 sm:grid-cols-3 md:grid-cols-4 xl:grid-cols-6">
              {#each mediaCards as { asset, mediaUrl } (asset.filename)}
                <div class="flex flex-col overflow-hidden rounded-lg border border-border-subtle bg-bg-elevated">
                  <div class="relative aspect-video bg-bg-base flex items-center justify-center overflow-hidden">
                    {#if asset.mediaType === "image" && mediaUrl}
                      <img src={mediaUrl} alt={asset.filename} class="h-full w-full object-cover" />
                    {:else}
                      <span class="rounded bg-state-accent/20 px-2 py-0.5 font-mono text-[10px] font-bold text-state-accent">
                        VIDEO
                      </span>
                    {/if}
                    <span class="absolute bottom-1 right-1 rounded bg-black/70 px-1 py-0.5 font-mono text-[9px] text-text-secondary">
                      {formatBytes(asset.sizeBytes)}
                    </span>
                  </div>
                  <div class="p-2 space-y-1.5">
                    <div class="truncate text-[11px] font-medium text-text-primary" title={asset.filename}>
                      {asset.filename}
                    </div>
                    <div class="flex gap-1">
                      <button
                        type="button"
                        onclick={() => void onApplyMediaAsBackground(asset)}
                        class="flex-1 rounded bg-bg-base px-1.5 py-1 text-[10px] font-medium text-text-secondary hover:bg-bg-hover hover:text-text-primary cursor-pointer"
                      >
                        Latar
                      </button>
                      {#if asset.mediaType === "image"}
                        <button
                          type="button"
                          onclick={() => void onApplyMediaAsLogo(asset)}
                          class="flex-1 rounded bg-bg-base px-1.5 py-1 text-[10px] font-medium text-text-secondary hover:bg-bg-hover hover:text-text-primary cursor-pointer"
                        >
                          Logo
                        </button>
                      {/if}
                    </div>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {:else if activeTab === "themes"}
        <ThemeEditor
          {themes}
          {activeTheme}
          {mediaAssets}
          {obsUrl}
          canImportMedia={canUseIpc}
          {onSelectTheme}
          {onSaveTheme}
          {onImportMedia}
          onPreviewDraft={onPreviewDraftTheme}
        />
      {/if}
    </div>
  {/if}
</section>
