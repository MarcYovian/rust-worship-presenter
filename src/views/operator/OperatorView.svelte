<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import ConnectionPill from "../../components/ConnectionPill.svelte";
  import ThemeEditor from "../../components/ThemeEditor.svelte";
  import {
    bibleVersesToScheduleItem,
    createAnnouncementItem,
    DEFAULT_HOTKEY_CONFIG,
    DEFAULT_PRESENTATION_STATE,
    DEFAULT_THEME,
    extractSectionJumps,
    songDetailToScheduleItem,
  } from "../../lib/defaults";
  import * as ipc from "../../lib/ipc";
  import { isTauriRuntime, resolveWsUrl } from "../../lib/runtime";
  import { getSectionColor } from "../../lib/sectionColors";
  import type {
    BibleVerse,
    DisplayMode,
    HotkeyConfig,
    HotkeySettingsStatus,
    MediaAsset,
    MonitorInfo,
    PresentationState,
    RemoteCommand,
    RemoteConnectionInfo,
    SaveSongInput,
    SaveThemeInput,
    ScheduleDetail,
    ScheduleItemSummary,
    ScheduleListItem,
    ServerEvent,
    SongDetail,
    SongSummary,
    Theme,
  } from "../../lib/types";
  import { WorshipWsClient, type ConnectionStatus } from "../../lib/wsClient";
  import StageDisplay from "../stage/StageDisplay.svelte";
  import AnnouncementModal from "./AnnouncementModal.svelte";
  import BottomDrawer, { type DrawerTab } from "./BottomDrawer.svelte";
  import ImportModal from "./ImportModal.svelte";
  import LivePreview from "./LivePreview.svelte";
  import RemoteQrModal from "./RemoteQrModal.svelte";
  import SchedulePanel from "./SchedulePanel.svelte";
  import SettingsModal from "./SettingsModal.svelte";
  import SlideGrid from "./SlideGrid.svelte";
  import SongEditorModal from "./SongEditorModal.svelte";

  type TopModeTab = "show" | "edit" | "stage";

  const canUseIpc = isTauriRuntime();

  // Top-level UI state
  let topTab = $state<TopModeTab>("show");
  let drawerTab = $state<DrawerTab>("songs");
  let drawerCollapsed = $state(false);
  let gridColumns = $state(4);
  let selectedSlideIndex = $state(0);
  let toastMessage = $state<string | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  // Live synced broadcast state
  let wsClient: WorshipWsClient | null = null;
  let connectionStatus = $state<ConnectionStatus>("connecting");
  let presentation = $state<PresentationState>({ ...DEFAULT_PRESENTATION_STATE });
  let activeSchedule = $state<ScheduleDetail>({
    id: "",
    name: "Ibadah Minggu",
    serviceDate: new Date().toISOString().slice(0, 10),
    items: [],
  });
  let scheduleDirty = $state(false);
  let activeTheme = $state<Theme>({ ...DEFAULT_THEME });
  let draftPreviewTheme = $state<Theme | null>(null);
  let adHocItem = $state<ScheduleItemSummary | null>(null);

  // Desktop IPC resources
  let songs = $state<SongSummary[]>([]);
  let songSearchQuery = $state("");
  let songSearchTimer: ReturnType<typeof setTimeout> | null = null;
  let schedules = $state<ScheduleListItem[]>([]);
  let themes = $state<Theme[]>([{ ...DEFAULT_THEME }]);
  let mediaAssets = $state<MediaAsset[]>([]);
  let monitors = $state<MonitorInfo[]>([]);
  let selectedMonitorIndex = $state<number>(0);
  let projectorOpen = $state(false);
  let remoteInfo = $state<RemoteConnectionInfo | null>(null);
  let hotkeyStatus = $state<HotkeySettingsStatus | null>(null);

  // Modals
  let qrModalOpen = $state(false);
  let qrLoading = $state(false);
  let qrRegenerating = $state(false);
  let settingsModalOpen = $state(false);
  let songEditorOpen = $state(false);
  let editingSong = $state<SongDetail | null>(null);
  let importModalOpen = $state(false);
  let importModalKind = $state<"songs" | "bible">("songs");
  let announcementModalOpen = $state(false);
  let editingAnnouncement = $state<ScheduleItemSummary | null>(null);
  let copiedUrl = $state<"obs" | "stage" | null>(null);

  const previewTheme = $derived(draftPreviewTheme ?? activeTheme);

  const activeItem = $derived.by<ScheduleItemSummary | null>(() => {
    if (presentation.activeItemId) {
      const fromSched = activeSchedule.items.find((i) => i.id === presentation.activeItemId);
      if (fromSched) return fromSched;
      if (adHocItem && adHocItem.id === presentation.activeItemId) return adHocItem;
    }
    if (adHocItem && presentation.activeItemTitle === adHocItem.title) {
      return adHocItem;
    }
    return activeSchedule.items[0] ?? null;
  });

  const sectionJumpItems = $derived(
    extractSectionJumps(activeItem?.slides ?? []).map((group) => ({
      group,
      token: getSectionColor(group.sectionType, group.label, activeItem?.itemType),
    }))
  );
  const obsUrl = $derived(remoteInfo?.obsUrl ?? "http://localhost:38450/obs");
  const stageUrl = $derived(remoteInfo?.stageUrl ?? "http://localhost:38450/stage");
  const hotkeys = $derived(hotkeyStatus?.config ?? DEFAULT_HOTKEY_CONFIG);

  function showToast(msg: string): void {
    toastMessage = msg;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toastMessage = null;
    }, 3000);
  }

  function applyServerEvent(event: ServerEvent): void {
    switch (event.type) {
      case "StateSnapshot":
        presentation = event.state;
        selectedSlideIndex = event.state.activeSlideIndex;
        if (event.activeSchedule) {
          activeSchedule = event.activeSchedule;
          scheduleDirty = false;
        }
        if (event.activeTheme) {
          activeTheme = event.activeTheme;
          draftPreviewTheme = null;
        }
        break;
      case "PresentationUpdated":
        presentation = event.state;
        selectedSlideIndex = event.state.activeSlideIndex;
        break;
      case "ScheduleUpdated":
        activeSchedule = event.schedule;
        scheduleDirty = false;
        break;
      case "ThemeUpdated":
        activeTheme = event.theme;
        draftPreviewTheme = null;
        break;
      case "Error":
        showToast(`Error: ${event.message}`);
        break;
    }
  }

  async function dispatchCommand(command: RemoteCommand): Promise<void> {
    if (!canUseIpc) {
      showToast("Mode pratinjau browser bersifat read-only. Jalankan lewat aplikasi desktop Tauri.");
      return;
    }
    try {
      const next = await ipc.dispatchPresentationCommand(command);
      presentation = next;
      selectedSlideIndex = next.activeSlideIndex;
    } catch (err) {
      showToast(`Gagal kirim perintah: ${String(err)}`);
    }
  }

  function toggleDisplayMode(mode: DisplayMode): void {
    const target: DisplayMode = presentation.displayMode === mode ? "Live" : mode;
    void dispatchCommand({ type: "SetDisplayMode", mode: target });
  }

  async function refreshAllDesktopData(): Promise<void> {
    if (!canUseIpc) return;
    const results = await Promise.allSettled([
      ipc.getPresentationSnapshot(),
      ipc.listSongs(),
      ipc.listSchedules(),
      ipc.listThemes(),
      ipc.listMediaAssets(),
      ipc.listMonitors(),
      ipc.getRemoteConnectionInfo(),
      ipc.getHotkeySettings(),
    ]);

    if (results[0].status === "fulfilled") applyServerEvent(results[0].value);
    if (results[1].status === "fulfilled") songs = results[1].value;
    if (results[2].status === "fulfilled") schedules = results[2].value;
    if (results[3].status === "fulfilled" && results[3].value.length > 0) {
      themes = results[3].value;
    }
    if (results[4].status === "fulfilled") mediaAssets = results[4].value;
    if (results[5].status === "fulfilled") {
      monitors = results[5].value;
      const secondary = monitors.find((m) => !m.isPrimary);
      selectedMonitorIndex = secondary ? secondary.index : (monitors[0]?.index ?? 0);
    }
    if (results[6].status === "fulfilled") remoteInfo = results[6].value;
    if (results[7].status === "fulfilled") hotkeyStatus = results[7].value;
  }

  async function refreshRemoteInfo(): Promise<void> {
    if (!canUseIpc) return;
    qrLoading = true;
    try {
      remoteInfo = await ipc.getRemoteConnectionInfo();
    } catch (err) {
      showToast(`Gagal memuat QR/PIN: ${String(err)}`);
    } finally {
      qrLoading = false;
    }
  }

  async function handleRegeneratePin(): Promise<void> {
    if (!canUseIpc || qrRegenerating) return;
    qrRegenerating = true;
    try {
      await ipc.regenerateRemotePin();
      await refreshRemoteInfo();
      showToast("PIN baru dibuat & seluruh remote aktif telah diputuskan.");
    } catch (err) {
      showToast(`Gagal memperbarui PIN: ${String(err)}`);
    } finally {
      qrRegenerating = false;
    }
  }

  async function toggleProjectorWindow(): Promise<void> {
    if (!canUseIpc) {
      window.open("/projector", "_blank", "noopener");
      return;
    }
    try {
      if (projectorOpen) {
        await ipc.closeProjectorWindow();
        projectorOpen = false;
        showToast("Jendela Proyektor ditutup.");
      } else {
        await ipc.openProjectorWindow(selectedMonitorIndex);
        projectorOpen = true;
        showToast("Proyektor dibuka di monitor target.");
      }
    } catch (err) {
      showToast(`Gagal mengatur jendela proyektor: ${String(err)}`);
    }
  }

  async function handleToggleLowGpu(enabled: boolean): Promise<void> {
    if (!canUseIpc) {
      presentation = { ...presentation, lowGpuPreview: enabled };
      return;
    }
    try {
      presentation = await ipc.setLowGpuPreview(enabled);
      showToast(enabled ? "Mode Hemat GPU aktif (video preview dijeda)." : "Mode Hemat GPU dimatikan.");
    } catch (err) {
      showToast(`Gagal mengubah Mode Hemat GPU: ${String(err)}`);
    }
  }

  async function handleSaveHotkeys(config: HotkeyConfig): Promise<void> {
    if (!canUseIpc) return;
    hotkeyStatus = await ipc.updateHotkeySettings(config);
  }

  // Song Bank Actions
  function handleSongSearchChange(q: string): void {
    songSearchQuery = q;
    if (drawerTab !== "songs" && drawerTab !== "scripture") {
      drawerTab = "songs";
    }
    if (drawerTab !== "songs" || !canUseIpc) return;
    if (songSearchTimer) clearTimeout(songSearchTimer);
    songSearchTimer = setTimeout(async () => {
      try {
        songs = q.trim() ? await ipc.searchSongsFts(q.trim(), 100) : await ipc.listSongs();
      } catch (err) {
        showToast(`Gagal mencari lagu: ${String(err)}`);
      }
    }, 90);
  }

  async function handleEditSong(songId: string): Promise<void> {
    if (!canUseIpc) return;
    try {
      editingSong = await ipc.getSong(songId);
      songEditorOpen = true;
    } catch (err) {
      showToast(`Gagal memuat detail lagu: ${String(err)}`);
    }
  }

  async function handleSaveSong(input: SaveSongInput): Promise<void> {
    const saved = await ipc.saveSong(input);
    songs = songSearchQuery.trim()
      ? await ipc.searchSongsFts(songSearchQuery.trim(), 100)
      : await ipc.listSongs();
    showToast(`Lagu "${saved.title}" tersimpan.`);
  }

  async function handleDeleteSong(songId: string): Promise<void> {
    if (!canUseIpc) return;
    try {
      await ipc.deleteSong(songId);
      songs = songs.filter((s) => s.id !== songId);
      showToast("Lagu dihapus dari bank lagu.");
    } catch (err) {
      showToast(`Gagal menghapus lagu: ${String(err)}`);
    }
  }

  async function handleProjectSong(songId: string): Promise<void> {
    if (!canUseIpc) return;
    try {
      const detail = await ipc.getSong(songId);
      const item = songDetailToScheduleItem(detail, `adhoc-song-${detail.id}`);
      adHocItem = item;
      presentation = await ipc.presentAdHocItem(item, 0);
      selectedSlideIndex = 0;
    } catch (err) {
      showToast(`Gagal memproyeksikan lagu: ${String(err)}`);
    }
  }

  async function handleAddSongToSchedule(songId: string): Promise<void> {
    if (!canUseIpc) return;
    try {
      const detail = await ipc.getSong(songId);
      const item = songDetailToScheduleItem(detail);
      activeSchedule = {
        ...activeSchedule,
        items: [...activeSchedule.items, item],
      };
      scheduleDirty = true;
      await persistAndLoadSchedule();
      showToast(`"${detail.title}" ditambahkan ke jadwal.`);
    } catch (err) {
      showToast(`Gagal menambahkan lagu ke jadwal: ${String(err)}`);
    }
  }

  // Schedule Actions
  async function persistAndLoadSchedule(): Promise<void> {
    if (!canUseIpc) return;
    const saved = await ipc.saveSchedule({
      id: activeSchedule.id || null,
      name: activeSchedule.name.trim() || "Ibadah Minggu",
      serviceDate: activeSchedule.serviceDate ?? null,
      items: activeSchedule.items.map((item) => ({
        id: item.id,
        itemType: item.itemType,
        title: item.title,
        referenceId: item.referenceId ?? null,
        themeId: item.themeId ?? null,
        slides: item.slides,
      })),
    });
    activeSchedule = saved;
    scheduleDirty = false;
    schedules = await ipc.listSchedules();
    presentation = await ipc.loadSchedule(saved.id);
  }

  async function handleSelectSchedule(scheduleId: string): Promise<void> {
    if (!canUseIpc || !scheduleId) return;
    try {
      activeSchedule = await ipc.getSchedule(scheduleId);
      presentation = await ipc.loadSchedule(scheduleId);
      scheduleDirty = false;
    } catch (err) {
      showToast(`Gagal memuat jadwal: ${String(err)}`);
    }
  }

  function handleCreateNewSchedule(): void {
    activeSchedule = {
      id: "",
      name: `Ibadah ${new Date().toISOString().slice(0, 10)}`,
      serviceDate: new Date().toISOString().slice(0, 10),
      items: [],
    };
    scheduleDirty = true;
  }

  function handleReorderScheduleItems(fromIdx: number, toIdx: number): void {
    if (fromIdx === toIdx || toIdx < 0 || toIdx >= activeSchedule.items.length) return;
    const next = [...activeSchedule.items];
    const [moved] = next.splice(fromIdx, 1);
    next.splice(toIdx, 0, moved);
    activeSchedule = { ...activeSchedule, items: next };
    scheduleDirty = true;
    void persistAndLoadSchedule().catch((err) => showToast(`Gagal menyimpan urutan: ${String(err)}`));
  }

  function handleRemoveScheduleItem(itemId: string): void {
    activeSchedule = {
      ...activeSchedule,
      items: activeSchedule.items.filter((i) => i.id !== itemId),
    };
    scheduleDirty = true;
    void persistAndLoadSchedule().catch((err) => showToast(`Gagal menghapus item: ${String(err)}`));
  }

  function handleSaveAnnouncement(title: string, slideTexts: string[], existingId?: string): void {
    if (existingId) {
      const updated = createAnnouncementItem(title, slideTexts, existingId);
      activeSchedule = {
        ...activeSchedule,
        items: activeSchedule.items.map((i) => (i.id === existingId ? updated : i)),
      };
    } else {
      const created = createAnnouncementItem(title, slideTexts);
      activeSchedule = {
        ...activeSchedule,
        items: [...activeSchedule.items, created],
      };
    }
    scheduleDirty = true;
    void persistAndLoadSchedule()
      .then(() => showToast(`Pengumuman "${title}" disimpan ke jadwal.`))
      .catch((err) => showToast(`Gagal menyimpan pengumuman: ${String(err)}`));
  }

  // Bible Actions
  async function handleProjectBibleVerses(verses: BibleVerse[]): Promise<void> {
    if (!canUseIpc || verses.length === 0) return;
    try {
      const item = bibleVersesToScheduleItem(verses, `adhoc-bible-${Date.now()}`);
      adHocItem = item;
      presentation = await ipc.projectBibleVerses(verses, 0);
      selectedSlideIndex = 0;
    } catch (err) {
      showToast(`Gagal memproyeksikan ayat: ${String(err)}`);
    }
  }

  function handleAddBibleVersesToSchedule(verses: BibleVerse[]): void {
    if (verses.length === 0) return;
    const item = bibleVersesToScheduleItem(verses);
    activeSchedule = {
      ...activeSchedule,
      items: [...activeSchedule.items, item],
    };
    scheduleDirty = true;
    void persistAndLoadSchedule()
      .then(() => showToast(`Ayat "${item.title}" ditambahkan ke jadwal.`))
      .catch((err) => showToast(`Gagal menambahkan ayat: ${String(err)}`));
  }

  // Media & Theme Actions
  async function handleImportMedia(): Promise<MediaAsset | null> {
    if (!canUseIpc) return null;
    const { open: openDialog } = await import("@tauri-apps/plugin-dialog");
    const selected = await openDialog({
      multiple: false,
      filters: [
        { name: "Media (PNG, JPG, WebP, MP4, WebM)", extensions: ["png", "jpg", "jpeg", "webp", "mp4", "webm"] },
      ],
    });
    if (!selected || Array.isArray(selected)) return null;
    const asset = await ipc.importMediaAsset(selected);
    mediaAssets = await ipc.listMediaAssets();
    showToast(`Media "${asset.filename}" siap digunakan.`);
    return asset;
  }

  async function handleSelectTheme(themeId: string): Promise<void> {
    if (!canUseIpc) return;
    try {
      const updated = await ipc.setActiveTheme(themeId);
      activeTheme = updated;
      draftPreviewTheme = null;
      showToast(`Tema "${updated.name}" diterapkan.`);
    } catch (err) {
      showToast(`Gagal menerapkan tema: ${String(err)}`);
    }
  }

  async function handleSaveTheme(input: SaveThemeInput): Promise<void> {
    if (!canUseIpc) return;
    const saved = await ipc.saveTheme(input);
    const applied = await ipc.setActiveTheme(saved.id);
    activeTheme = applied;
    draftPreviewTheme = null;
    themes = await ipc.listThemes();
  }

  async function handleApplyMediaAsBackground(asset: MediaAsset): Promise<void> {
    await handleSaveTheme({
      id: activeTheme.id,
      name: activeTheme.name,
      isDefault: activeTheme.isDefault,
      logoMediaPath: activeTheme.logoMediaPath ?? null,
      obsLowerThirdStyle: activeTheme.obsLowerThirdStyle,
      projectorStyle: {
        ...activeTheme.projectorStyle,
        backgroundType: asset.mediaType === "video" ? "video" : "image",
        backgroundMedia: asset.filename,
      },
    });
    showToast(`Latar proyektor diperbarui ke "${asset.filename}".`);
  }

  async function handleApplyMediaAsLogo(asset: MediaAsset): Promise<void> {
    if (asset.mediaType !== "image") return;
    await handleSaveTheme({
      id: activeTheme.id,
      name: activeTheme.name,
      isDefault: activeTheme.isDefault,
      logoMediaPath: asset.filename,
      obsLowerThirdStyle: activeTheme.obsLowerThirdStyle,
      projectorStyle: activeTheme.projectorStyle,
    });
    showToast(`Logo ibadah diperbarui ke "${asset.filename}".`);
  }

  async function copyQuickUrl(kind: "obs" | "stage"): Promise<void> {
    const value = kind === "obs" ? obsUrl : stageUrl;
    try {
      await navigator.clipboard.writeText(value);
      copiedUrl = kind;
      setTimeout(() => {
        copiedUrl = null;
      }, 1800);
    } catch {
      showToast(`URL ${kind.toUpperCase()}: ${value}`);
    }
  }

  function handleWindowKeydown(event: KeyboardEvent): void {
    const target = event.target as HTMLElement | null;
    if (
      target &&
      (target.tagName === "INPUT" ||
        target.tagName === "TEXTAREA" ||
        target.tagName === "SELECT" ||
        target.isContentEditable)
    ) {
      return;
    }
    if (qrModalOpen || settingsModalOpen || songEditorOpen || importModalOpen || announcementModalOpen) {
      return;
    }

    if (event.key === "ArrowRight" || event.key === "PageDown") {
      event.preventDefault();
      void dispatchCommand({ type: "NextSlide" });
    } else if (event.key === "ArrowLeft" || event.key === "PageUp") {
      event.preventDefault();
      void dispatchCommand({ type: "PrevSlide" });
    } else if (event.key === "Escape") {
      event.preventDefault();
      void dispatchCommand({ type: "SetDisplayMode", mode: "ClearText" });
    }
  }

  onMount(() => {
    // Always subscribe to /ws/view so operator stays synced with Mobile Remote & global hotkeys!
    wsClient = new WorshipWsClient({
      url: resolveWsUrl("/ws/view"),
      onEvent: applyServerEvent,
      onStatusChange: (status) => {
        connectionStatus = status;
      },
    });
    wsClient.connect();

    if (canUseIpc) {
      void refreshAllDesktopData();
    }
  });

  onDestroy(() => {
    wsClient?.disconnect();
    if (toastTimer) clearTimeout(toastTimer);
    if (songSearchTimer) clearTimeout(songSearchTimer);
  });
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div
  data-testid="operator-view"
  class="flex h-dvh w-screen flex-col overflow-hidden bg-bg-base text-text-primary"
>
  <!-- Top Bar (h-11 per DESIGN.md 6.1) -->
  <header class="flex h-11 shrink-0 items-center justify-between gap-3 border-b border-border-subtle bg-bg-surface px-3">
    <!-- Left: Brand + Show | Edit | Stage Tabs -->
    <div class="flex items-center gap-3">
      <div class="flex items-center gap-2">
        <span class="flex h-6 w-6 items-center justify-center rounded bg-state-live/20 font-display text-[11px] font-extrabold text-state-live border border-state-live/40">
          R
        </span>
        <span class="hidden text-xs font-bold tracking-tight text-text-primary sm:inline">
          Rust Worship Presenter
        </span>
      </div>

      <nav aria-label="Mode Operator" class="flex items-center gap-1 rounded-md bg-bg-base p-0.5 text-xs">
        {#each ["show", "edit", "stage"] as mode (mode)}
          <button
            type="button"
            data-testid={`top-tab-${mode}`}
            onclick={() => (topTab = mode as TopModeTab)}
            class={`rounded px-2.5 py-1 font-semibold capitalize transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
              topTab === mode
                ? "bg-bg-elevated text-text-primary"
                : "text-text-secondary hover:text-text-primary"
            }`}
          >
            {mode}
          </button>
        {/each}
      </nav>
    </div>

    <!-- Right: Monitor Selector + Live Projector + Remote Count + QR & PIN + Hemat GPU + Settings -->
    <div class="flex items-center gap-2 text-xs">
      {#if monitors.length > 0}
        <select
          aria-label="Pilih monitor proyektor"
          value={selectedMonitorIndex}
          onchange={(e) => (selectedMonitorIndex = Number(e.currentTarget.value))}
          class="hidden max-w-[160px] truncate rounded border border-border-subtle bg-bg-elevated px-2 py-1 text-[11px] text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent xl:block"
        >
          {#each monitors as m (m.id)}
            <option value={m.index}>
              {m.name} ({m.width}x{m.height}){m.isPrimary ? " *" : ""}
            </option>
          {/each}
        </select>
      {/if}

      <button
        type="button"
        data-testid="btn-toggle-projector"
        onclick={toggleProjectorWindow}
        class={`rounded-md px-2.5 py-1 font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
          projectorOpen
            ? "bg-state-live text-bg-base hover:bg-emerald-400"
            : "border border-border-strong bg-bg-elevated text-text-primary hover:bg-bg-hover"
        }`}
      >
        {projectorOpen ? "● Proyektor Live" : "Live Projector"}
      </button>

      <button
        type="button"
        data-testid="btn-open-qr"
        onclick={() => {
          qrModalOpen = true;
          void refreshRemoteInfo();
        }}
        class="flex items-center gap-1.5 rounded-md border border-border-subtle bg-bg-elevated px-2.5 py-1 font-medium text-text-primary hover:bg-bg-hover focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        <span>QR &amp; PIN</span>
        {#if remoteInfo}
          <span
            data-testid="connected-remotes-badge"
            class="rounded-full bg-state-live/20 px-1.5 py-0.2 font-mono text-[10px] font-bold text-state-live tabular-nums"
          >
            {remoteInfo.connectedRemotes}
          </span>
        {/if}
      </button>

      <button
        type="button"
        data-testid="btn-low-gpu-toggle"
        onclick={() => void handleToggleLowGpu(!presentation.lowGpuPreview)}
        title="Mode Hemat GPU: menjeda preview video di Operator agar GPU fokus ke OBS"
        class={`hidden rounded-md border px-2.5 py-1 font-medium transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer md:inline-flex items-center gap-1 ${
          presentation.lowGpuPreview
            ? "border-state-clear bg-state-clear/20 text-amber-200"
            : "border-border-subtle bg-bg-elevated text-text-secondary hover:bg-bg-hover hover:text-text-primary"
        }`}
      >
        <span>Hemat GPU</span>
      </button>

      <ConnectionPill status={connectionStatus} compact={true} />

      <button
        type="button"
        data-testid="btn-open-settings"
        onclick={() => (settingsModalOpen = true)}
        aria-label="Pengaturan"
        title="Pengaturan (URL OBS/Stage, Global Hotkeys, Mode Hemat GPU)"
        class="rounded-md border border-border-subtle bg-bg-elevated px-2 py-1 text-text-secondary hover:bg-bg-hover hover:text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        ⚙
      </button>
    </div>
  </header>

  <!-- Main Workspace Area -->
  {#if topTab === "stage"}
    <!-- Stage Mode: Live Stage Display Preview + Quick Copy URL -->
    <div class="flex min-h-0 flex-1 flex-col">
      <div class="flex items-center justify-between border-b border-border-subtle bg-bg-surface/80 px-4 py-2 text-xs">
        <span class="text-text-secondary">
          Pratinjau langsung <strong class="text-text-primary">Stage Display (/stage)</strong> untuk pemusik &amp; WL
        </span>
        <button
          type="button"
          onclick={() => void copyQuickUrl("stage")}
          class="rounded bg-bg-elevated border border-border-strong px-3 py-1 font-mono text-xs text-state-accent hover:bg-bg-hover cursor-pointer"
        >
          {copiedUrl === "stage" ? "URL /stage Tersalin!" : `Salin ${stageUrl}`}
        </button>
      </div>
      <div class="min-h-0 flex-1 overflow-hidden">
        <StageDisplay embedded={true} />
      </div>
    </div>
  {:else if topTab === "edit"}
    <!-- Edit Mode: Dedicated Dual-Layout Theme & Song Management Workspace -->
    <div class="grid min-h-0 flex-1 grid-cols-1 gap-4 overflow-y-auto p-4 xl:grid-cols-[1fr_360px]">
      <div class="space-y-4">
        <ThemeEditor
          {themes}
          {activeTheme}
          {mediaAssets}
          {obsUrl}
          canImportMedia={canUseIpc}
          onSelectTheme={handleSelectTheme}
          onSaveTheme={handleSaveTheme}
          onImportMedia={handleImportMedia}
          onPreviewDraft={(draft) => (draftPreviewTheme = draft)}
        />
      </div>
      <div class="space-y-3 rounded-xl border border-border-subtle bg-bg-surface p-3 h-fit">
        <LivePreview {presentation} theme={previewTheme} />
        <p class="text-[11px] text-text-secondary">
          Perubahan di panel Tema langsung terlihat di pratinjau Proyektor dan OBS sebelum disimpan.
        </p>
      </div>
    </div>
  {:else}
    <!-- Show Mode: 3-Column Edge-to-Edge Workspace (DESIGN.md 6.1) -->
    <div class="flex min-h-0 flex-1 overflow-hidden">
      <!-- Column 1 (Left): Jadwal Ibadah -->
      <SchedulePanel
        {schedules}
        {activeSchedule}
        activeItemId={presentation.activeItemId}
        isDirty={scheduleDirty}
        canEdit={canUseIpc}
        onSelectSchedule={handleSelectSchedule}
        onCreateNewSchedule={handleCreateNewSchedule}
        onSaveSchedule={() =>
          void persistAndLoadSchedule()
            .then(() => showToast("Jadwal ibadah disimpan."))
            .catch((err) => showToast(`Gagal menyimpan jadwal: ${String(err)}`))}
        onUpdateScheduleMeta={(name, serviceDate) => {
          activeSchedule = { ...activeSchedule, name, serviceDate: serviceDate || null };
          scheduleDirty = true;
        }}
        onSelectItem={(item) => {
          adHocItem = null;
          void dispatchCommand({ type: "SelectScheduleItem", itemId: item.id, slideIndex: 0 });
        }}
        onReorderItems={handleReorderScheduleItems}
        onRemoveItem={handleRemoveScheduleItem}
        onAddAnnouncement={() => {
          editingAnnouncement = null;
          announcementModalOpen = true;
        }}
        onEditAnnouncement={(item) => {
          editingAnnouncement = item;
          announcementModalOpen = true;
        }}
      />

      <!-- Column 2 (Center): FreeShow-Style Dense Slide Grid -->
      <SlideGrid
        {activeItem}
        activeSlideIndex={presentation.activeSlideIndex}
        {selectedSlideIndex}
        displayMode={presentation.displayMode}
        columns={gridColumns}
        onColumnsChange={(cols) => (gridColumns = cols)}
        onSelectSlide={(idx) => {
          selectedSlideIndex = idx;
          if (adHocItem && activeItem?.id === adHocItem.id && canUseIpc) {
            void ipc.presentAdHocItem(adHocItem, idx).then((s) => (presentation = s));
          } else {
            void dispatchCommand({ type: "SelectSlideIndex", slideIndex: idx });
          }
        }}
        onUnlockLive={() => void dispatchCommand({ type: "SetDisplayMode", mode: "Live" })}
        onEditActiveItem={() => {
          if (!activeItem) return;
          if (activeItem.itemType === "announcement") {
            editingAnnouncement = activeItem;
            announcementModalOpen = true;
          } else if (activeItem.itemType === "song" && activeItem.referenceId) {
            void handleEditSong(activeItem.referenceId);
          }
        }}
      />

      <!-- Column 3 (Right): Live Preview + Emergency/Nav Controls + Section Groups -->
      <aside class="flex h-full w-80 shrink-0 flex-col border-l border-border-subtle bg-bg-surface lg:w-96">
        <div class="space-y-3 border-b border-border-subtle p-3">
          <LivePreview {presentation} theme={previewTheme} />

          <!-- Emergency & Navigation Bar (always visible, solid active fills, hotkey badges) -->
          <div class="space-y-2">
            <!-- Prominent Clear All -->
            <button
              type="button"
              data-testid="btn-clear-all"
              onclick={() => void dispatchCommand({ type: "SetDisplayMode", mode: "ClearText" })}
              class={`flex w-full items-center justify-between rounded-lg px-3 py-2 text-xs font-bold transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
                presentation.displayMode === "ClearText"
                  ? "bg-state-clear text-bg-base"
                  : "border border-state-clear/50 bg-state-clear/15 text-amber-200 hover:bg-state-clear/25"
              }`}
            >
              <span>CLEAR ALL (Sembunyikan Teks)</span>
              <kbd class="rounded bg-black/25 px-1.5 py-0.5 font-mono text-[10px]">
                {hotkeys.clearText}
              </kbd>
            </button>

            <!-- Per-Layer Emergency Controls: Clear Text | Black Screen | Logo -->
            <div class="grid grid-cols-3 gap-1.5">
              <button
                type="button"
                data-testid="operator-btn-clear"
                onclick={() => toggleDisplayMode("ClearText")}
                class={`flex flex-col items-center justify-center rounded-md py-2 text-[11px] font-bold transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
                  presentation.displayMode === "ClearText"
                    ? "bg-state-clear text-bg-base"
                    : "border border-border-subtle bg-bg-elevated text-text-secondary hover:bg-bg-hover hover:text-text-primary"
                }`}
              >
                <span>Clear Text</span>
                <span class="mt-0.5 font-mono text-[9px] opacity-75">{hotkeys.clearText}</span>
              </button>

              <button
                type="button"
                data-testid="operator-btn-black"
                onclick={() => toggleDisplayMode("BlackScreen")}
                class={`flex flex-col items-center justify-center rounded-md py-2 text-[11px] font-bold transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
                  presentation.displayMode === "BlackScreen"
                    ? "bg-state-black text-white"
                    : "border border-border-subtle bg-bg-elevated text-text-secondary hover:bg-bg-hover hover:text-text-primary"
                }`}
              >
                <span>Black Screen</span>
                <span class="mt-0.5 font-mono text-[9px] opacity-75">Kunci</span>
              </button>

              <button
                type="button"
                data-testid="operator-btn-logo"
                onclick={() => toggleDisplayMode("Logo")}
                class={`flex flex-col items-center justify-center rounded-md py-2 text-[11px] font-bold transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
                  presentation.displayMode === "Logo"
                    ? "bg-state-logo text-white"
                    : "border border-border-subtle bg-bg-elevated text-text-secondary hover:bg-bg-hover hover:text-text-primary"
                }`}
              >
                <span>Logo</span>
                <span class="mt-0.5 font-mono text-[9px] opacity-75">Kunci</span>
              </button>
            </div>

            <!-- Prev / Next Navigation -->
            <div class="grid grid-cols-2 gap-1.5">
              <button
                type="button"
                data-testid="operator-btn-prev"
                onclick={() => void dispatchCommand({ type: "PrevSlide" })}
                class="flex items-center justify-between rounded-md border border-border-strong bg-bg-elevated px-3 py-2 text-xs font-bold text-text-primary hover:bg-bg-hover focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
              >
                <span>◀ Prev</span>
                <kbd class="font-mono text-[9px] text-text-muted">{hotkeys.prevSlide}</kbd>
              </button>
              <button
                type="button"
                data-testid="operator-btn-next"
                onclick={() => void dispatchCommand({ type: "NextSlide" })}
                class="flex items-center justify-between rounded-md bg-state-live px-3 py-2 text-xs font-bold text-bg-base hover:bg-emerald-400 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
              >
                <span>Next ▶</span>
                <kbd class="rounded bg-black/20 px-1 font-mono text-[9px]">{hotkeys.nextSlide}</kbd>
              </button>
            </div>

            <!-- 1-Click Copy /obs & /stage URLs -->
            <div class="grid grid-cols-2 gap-1.5">
              <button
                type="button"
                data-testid="quick-copy-obs"
                onclick={() => void copyQuickUrl("obs")}
                class="rounded border border-border-subtle bg-bg-base px-2 py-1.5 font-mono text-[11px] text-text-secondary hover:bg-bg-hover hover:text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
              >
                {copiedUrl === "obs" ? "✓ /obs Tersalin" : "Salin URL /obs"}
              </button>
              <button
                type="button"
                data-testid="quick-copy-stage"
                onclick={() => void copyQuickUrl("stage")}
                class="rounded border border-border-subtle bg-bg-base px-2 py-1.5 font-mono text-[11px] text-text-secondary hover:bg-bg-hover hover:text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
              >
                {copiedUrl === "stage" ? "✓ /stage Tersalin" : "Salin URL /stage"}
              </button>
            </div>
          </div>
        </div>

        <!-- Panel Groups (Bottom Right): Quick-Jump to Song Sections -->
        <div class="flex min-h-0 flex-1 flex-col p-3">
          <div class="mb-2 flex items-center justify-between">
            <h3 class="text-xs font-bold uppercase tracking-wider text-text-secondary">
              Groups (Lompat Cepat)
            </h3>
            <span class="font-mono text-[10px] text-text-muted tabular-nums">
              {sectionJumpItems.length} bagian
            </span>
          </div>

          <div class="flex-1 overflow-y-auto">
            {#if sectionJumpItems.length === 0}
              <p class="text-xs text-text-muted">
                Bagian lagu (Verse, Chorus, Bridge, Ending) akan muncul di sini.
              </p>
            {:else}
              <div class="flex flex-wrap gap-1.5">
                {#each sectionJumpItems as { group, token } (group.key)}
                  <button
                    type="button"
                    data-testid="operator-group-btn"
                    onclick={() =>
                      void dispatchCommand({
                        type: "SelectSlideIndex",
                        slideIndex: group.firstSlideIndex,
                      })}
                    class="rounded-md border px-2.5 py-1.5 text-xs font-semibold transition-colors hover:brightness-115 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
                    style:color={token.hex}
                    style:background-color={token.badgeBg}
                    style:border-color={token.borderColor}
                  >
                    {group.label}
                    {#if group.slideCount > 1}
                      <span class="ml-1 opacity-70 tabular-nums">({group.slideCount})</span>
                    {/if}
                  </button>
                {/each}
              </div>
            {/if}
          </div>
        </div>
      </aside>
    </div>

    <!-- Collapsible Bottom Drawer -->
    <BottomDrawer
      activeTab={drawerTab}
      collapsed={drawerCollapsed}
      {canUseIpc}
      {songs}
      {songSearchQuery}
      {mediaAssets}
      {themes}
      {activeTheme}
      {obsUrl}
      onTabChange={(tab) => (drawerTab = tab)}
      onToggleCollapse={() => (drawerCollapsed = !drawerCollapsed)}
      onSongSearchChange={handleSongSearchChange}
      onNewSong={() => {
        editingSong = null;
        songEditorOpen = true;
      }}
      onEditSong={handleEditSong}
      onDeleteSong={handleDeleteSong}
      onAddSongToSchedule={handleAddSongToSchedule}
      onProjectSong={handleProjectSong}
      onOpenImport={(kind) => {
        importModalKind = kind;
        importModalOpen = true;
      }}
      onProjectBibleVerses={handleProjectBibleVerses}
      onAddBibleVersesToSchedule={handleAddBibleVersesToSchedule}
      onImportMedia={handleImportMedia}
      onApplyMediaAsBackground={handleApplyMediaAsBackground}
      onApplyMediaAsLogo={handleApplyMediaAsLogo}
      onSelectTheme={handleSelectTheme}
      onSaveTheme={handleSaveTheme}
      onPreviewDraftTheme={(draft) => (draftPreviewTheme = draft)}
    />
  {/if}

  <!-- Subtle Status Toast -->
  {#if toastMessage}
    <div
      role="status"
      class="fixed bottom-12 left-1/2 z-50 -translate-x-1/2 rounded-lg border border-border-strong bg-bg-elevated px-4 py-2 text-xs font-medium text-text-primary shadow-xl"
    >
      {toastMessage}
    </div>
  {/if}

  <!-- Modals -->
  <RemoteQrModal
    open={qrModalOpen}
    info={remoteInfo}
    loading={qrLoading}
    regenerating={qrRegenerating}
    onClose={() => (qrModalOpen = false)}
    onRefresh={() => void refreshRemoteInfo()}
    onRegeneratePin={handleRegeneratePin}
  />

  <SettingsModal
    open={settingsModalOpen}
    connectionInfo={remoteInfo}
    {hotkeyStatus}
    lowGpuPreview={presentation.lowGpuPreview}
    canEdit={canUseIpc}
    onClose={() => (settingsModalOpen = false)}
    onToggleLowGpu={handleToggleLowGpu}
    onSaveHotkeys={handleSaveHotkeys}
  />

  <SongEditorModal
    open={songEditorOpen}
    song={editingSong}
    {themes}
    onClose={() => (songEditorOpen = false)}
    onSave={handleSaveSong}
  />

  <ImportModal
    open={importModalOpen}
    initialKind={importModalKind}
    {canUseIpc}
    onClose={() => (importModalOpen = false)}
    onImported={async (kind, message) => {
      showToast(message);
      if (kind === "songs" && canUseIpc) {
        songs = await ipc.listSongs();
      }
    }}
  />

  <AnnouncementModal
    open={announcementModalOpen}
    item={editingAnnouncement}
    onClose={() => (announcementModalOpen = false)}
    onSave={handleSaveAnnouncement}
  />
</div>
