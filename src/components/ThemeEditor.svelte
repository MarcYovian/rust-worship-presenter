<script lang="ts">
  import { DEFAULT_OBS_STYLE, DEFAULT_PROJECTOR_STYLE } from "../lib/defaults";
  import type { MediaAsset, ObsLowerThirdStyle, ProjectorStyle, SaveThemeInput, Theme } from "../lib/types";
  import ObsSettingsPanel from "../views/operator/ObsSettingsPanel.svelte";

  interface Props {
    themes: Theme[];
    activeTheme: Theme;
    mediaAssets: MediaAsset[];
    obsUrl?: string;
    canImportMedia?: boolean;
    onSelectTheme: (themeId: string) => void;
    onSaveTheme: (input: SaveThemeInput) => Promise<void>;
    onImportMedia: () => Promise<MediaAsset | null>;
    onPreviewDraft?: (draft: Theme) => void;
  }

  let {
    themes,
    activeTheme,
    mediaAssets,
    obsUrl = "http://localhost:38450/obs",
    canImportMedia = true,
    onSelectTheme,
    onSaveTheme,
    onImportMedia,
    onPreviewDraft,
  }: Props = $props();

  let draftId = $state<string | null>(null);
  let draftName = $state("");
  let draftIsDefault = $state(false);
  let draftLogo = $state<string | null>(null);
  let draftProjector = $state<ProjectorStyle>({ ...DEFAULT_PROJECTOR_STYLE });
  let draftObs = $state<ObsLowerThirdStyle>({ ...DEFAULT_OBS_STYLE });
  let saving = $state(false);
  let uploading = $state(false);
  let statusMsg = $state<string | null>(null);

  const FONT_OPTIONS = [
    "Plus Jakarta Sans",
    "Inter",
    "Segoe UI",
    "Roboto",
    "Montserrat",
    "Noto Sans",
  ];

  $effect(() => {
    draftId = activeTheme.id;
    draftName = activeTheme.name;
    draftIsDefault = activeTheme.isDefault;
    draftLogo = activeTheme.logoMediaPath ?? null;
    draftProjector = { ...activeTheme.projectorStyle };
    draftObs = { ...activeTheme.obsLowerThirdStyle };
  });

  const imageAssets = $derived(mediaAssets.filter((m) => m.mediaType === "image"));
  const videoAssets = $derived(mediaAssets.filter((m) => m.mediaType === "video"));
  const activeBgAssetList = $derived(
    draftProjector.backgroundType === "video" ? videoAssets : imageAssets
  );

  function emitDraft(): void {
    onPreviewDraft?.({
      id: draftId ?? "draft",
      name: draftName || "Tema Baru",
      isDefault: draftIsDefault,
      projectorStyle: { ...draftProjector },
      obsLowerThirdStyle: { ...draftObs },
      logoMediaPath: draftLogo,
    });
  }

  function patchProjector(partial: Partial<ProjectorStyle>): void {
    draftProjector = { ...draftProjector, ...partial };
    emitDraft();
  }

  function handleObsChange(updated: ObsLowerThirdStyle): void {
    draftObs = updated;
    emitDraft();
  }

  function createNewTheme(): void {
    draftId = null;
    draftName = `Tema Ibadah ${themes.length + 1}`;
    draftIsDefault = false;
    draftLogo = null;
    draftProjector = { ...DEFAULT_PROJECTOR_STYLE };
    draftObs = { ...DEFAULT_OBS_STYLE };
    statusMsg = "Mode tema baru. Klik Simpan Tema untuk menyimpan.";
    emitDraft();
  }

  async function handleSave(): Promise<void> {
    if (!draftName.trim() || saving) return;
    saving = true;
    statusMsg = null;
    try {
      await onSaveTheme({
        id: draftId,
        name: draftName.trim(),
        isDefault: draftIsDefault,
        projectorStyle: { ...draftProjector },
        obsLowerThirdStyle: { ...draftObs },
        logoMediaPath: draftLogo,
      });
      statusMsg = "Tema disimpan & disiarkan ke Proyektor + OBS.";
    } catch (err) {
      statusMsg = `Gagal menyimpan tema: ${String(err)}`;
    } finally {
      saving = false;
    }
  }

  async function uploadForTarget(target: "background" | "logo"): Promise<void> {
    if (uploading || !canImportMedia) return;
    uploading = true;
    statusMsg = null;
    try {
      const asset = await onImportMedia();
      if (!asset) return;
      if (target === "logo") {
        if (asset.mediaType !== "image") {
          statusMsg = "Logo harus berupa file gambar (PNG/JPG/WebP).";
          return;
        }
        draftLogo = asset.filename;
      } else {
        draftProjector = {
          ...draftProjector,
          backgroundType: asset.mediaType === "video" ? "video" : "image",
          backgroundMedia: asset.filename,
        };
      }
      emitDraft();
      statusMsg = `Media "${asset.filename}" berhasil diimpor.`;
    } catch (err) {
      statusMsg = `Gagal impor media: ${String(err)}`;
    } finally {
      uploading = false;
    }
  }
</script>

<div data-testid="theme-editor" class="space-y-3">
  <!-- Top Theme Selection & Save Bar -->
  <div class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border-subtle bg-bg-surface px-3 py-2">
    <div class="flex flex-wrap items-center gap-2">
      <select
        aria-label="Pilih tema tersimpan"
        value={activeTheme.id}
        onchange={(e) => onSelectTheme(e.currentTarget.value)}
        class="rounded border border-border-subtle bg-bg-elevated px-2.5 py-1.5 text-xs font-medium text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
      >
        {#each themes as t (t.id)}
          <option value={t.id}>{t.name}{t.isDefault ? " (Default)" : ""}</option>
        {/each}
      </select>

      <input
        type="text"
        aria-label="Nama tema"
        placeholder="Nama tema..."
        bind:value={draftName}
        oninput={emitDraft}
        class="w-44 rounded border border-border-subtle bg-bg-elevated px-2.5 py-1.5 text-xs text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
      />

      <button
        type="button"
        onclick={createNewTheme}
        class="rounded border border-border-subtle bg-bg-elevated px-2.5 py-1.5 text-xs font-medium text-text-secondary hover:bg-bg-hover hover:text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        + Tema Baru
      </button>
    </div>

    <div class="flex items-center gap-2">
      {#if statusMsg}
        <span class="text-[11px] text-state-live">{statusMsg}</span>
      {/if}
      <button
        type="button"
        data-testid="theme-save-btn"
        disabled={saving || !draftName.trim()}
        onclick={handleSave}
        class="rounded-md bg-state-accent px-3 py-1.5 text-xs font-semibold text-white hover:bg-blue-500 disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        {saving ? "Menyimpan..." : "Simpan & Terapkan Tema"}
      </button>
    </div>
  </div>

  <!-- Dual-Layout Grid: Projector (Left) + OBS Lower-Third (Right) -->
  <div class="grid grid-cols-1 gap-3 lg:grid-cols-2">
    <!-- Projector Style Panel -->
    <div class="space-y-3 rounded-lg border border-border-subtle bg-bg-surface p-3">
      <div>
        <h3 class="text-xs font-bold uppercase tracking-wider text-text-primary">
          Proyektor (Layar Penuh Jemaat)
        </h3>
        <p class="text-[11px] text-text-secondary">
          Latar gambar/video looping, logo gereja, dan tipografi safe-area
        </p>
      </div>

      <!-- Background Type -->
      <div class="grid grid-cols-3 gap-1.5 text-xs">
        {#each ["solid", "image", "video"] as bgType (bgType)}
          <button
            type="button"
            onclick={() =>
              patchProjector({ backgroundType: bgType as ProjectorStyle["backgroundType"] })}
            class={`rounded-md border px-2 py-1.5 font-medium capitalize transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
              draftProjector.backgroundType === bgType
                ? "border-state-accent bg-state-accent/20 text-text-primary"
                : "border-border-subtle bg-bg-elevated text-text-secondary hover:bg-bg-hover"
            }`}
          >
            {bgType === "solid" ? "Warna Solid" : bgType === "image" ? "Gambar" : "Video Loop"}
          </button>
        {/each}
      </div>

      <!-- Background Color / Media Picker -->
      {#if draftProjector.backgroundType === "solid"}
        <label class="flex items-center gap-2 text-xs">
          <span class="text-text-secondary">Warna Latar:</span>
          <input
            type="color"
            value={draftProjector.backgroundColor}
            oninput={(e) => patchProjector({ backgroundColor: e.currentTarget.value })}
            class="h-8 w-10 cursor-pointer rounded border border-border-subtle bg-bg-elevated p-0.5"
          />
          <input
            type="text"
            value={draftProjector.backgroundColor}
            oninput={(e) => patchProjector({ backgroundColor: e.currentTarget.value })}
            class="w-28 rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 font-mono text-xs text-text-primary"
          />
        </label>
      {:else}
        <div class="flex items-center gap-2 text-xs">
          <select
            aria-label="Pilih media latar proyektor"
            value={draftProjector.backgroundMedia ?? ""}
            onchange={(e) => patchProjector({ backgroundMedia: e.currentTarget.value || null })}
            class="min-w-0 flex-1 rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 text-text-primary"
          >
            <option value="">-- Pilih file lokal ({activeBgAssetList.length}) --</option>
            {#each activeBgAssetList as asset (asset.filename)}
              <option value={asset.filename}>{asset.filename}</option>
            {/each}
          </select>
          <button
            type="button"
            disabled={!canImportMedia || uploading}
            onclick={() => uploadForTarget("background")}
            class="shrink-0 rounded bg-bg-elevated border border-border-strong px-2.5 py-1.5 font-medium text-text-primary hover:bg-bg-hover disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
          >
            {uploading ? "..." : "Unggah Media"}
          </button>
        </div>
      {/if}

      <!-- Logo Media Picker -->
      <div class="flex items-center gap-2 text-xs">
        <span class="shrink-0 text-text-secondary">Logo:</span>
        <select
          aria-label="Pilih gambar logo"
          value={draftLogo ?? ""}
          onchange={(e) => {
            draftLogo = e.currentTarget.value || null;
            emitDraft();
          }}
          class="min-w-0 flex-1 rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 text-text-primary"
        >
          <option value="">-- Default RWP Emblem --</option>
          {#each imageAssets as asset (asset.filename)}
            <option value={asset.filename}>{asset.filename}</option>
          {/each}
        </select>
        <button
          type="button"
          disabled={!canImportMedia || uploading}
          onclick={() => uploadForTarget("logo")}
          class="shrink-0 rounded bg-bg-elevated border border-border-strong px-2.5 py-1.5 font-medium text-text-primary hover:bg-bg-hover disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
        >
          Unggah Logo
        </button>
      </div>

      <!-- Typography Controls -->
      <div class="grid grid-cols-2 gap-2.5 text-xs">
        <label class="flex flex-col gap-1">
          <span class="text-text-secondary">Font Proyektor</span>
          <select
            value={draftProjector.fontFamily}
            onchange={(e) => patchProjector({ fontFamily: e.currentTarget.value })}
            class="rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 text-text-primary"
          >
            {#each FONT_OPTIONS as font (font)}
              <option value={font}>{font}</option>
            {/each}
          </select>
        </label>

        <label class="flex flex-col gap-1">
          <span class="text-text-secondary">Perataan Teks</span>
          <select
            value={draftProjector.textAlign}
            onchange={(e) =>
              patchProjector({ textAlign: e.currentTarget.value as ProjectorStyle["textAlign"] })}
            class="rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 text-text-primary"
          >
            <option value="left">Rata Kiri</option>
            <option value="center">Rata Tengah</option>
            <option value="right">Rata Kanan</option>
          </select>
        </label>

        <label class="flex flex-col gap-1">
          <span class="flex justify-between text-text-secondary">
            <span>Ukuran Font</span>
            <span class="font-mono tabular-nums text-text-primary">{draftProjector.fontSizePx}px</span>
          </span>
          <input
            type="range"
            min="32"
            max="112"
            step="2"
            value={draftProjector.fontSizePx}
            oninput={(e) => patchProjector({ fontSizePx: Number(e.currentTarget.value) })}
            class="accent-state-accent"
          />
        </label>

        <label class="flex flex-col gap-1">
          <span class="flex justify-between text-text-secondary">
            <span>Safe-Area Padding</span>
            <span class="font-mono tabular-nums text-text-primary">{draftProjector.paddingPercent}%</span>
          </span>
          <input
            type="range"
            min="4"
            max="16"
            step="1"
            value={draftProjector.paddingPercent}
            oninput={(e) => patchProjector({ paddingPercent: Number(e.currentTarget.value) })}
            class="accent-state-accent"
          />
        </label>

        <label class="flex flex-col gap-1">
          <span class="text-text-secondary">Warna Teks</span>
          <div class="flex items-center gap-1.5">
            <input
              type="color"
              value={draftProjector.textColor}
              oninput={(e) => patchProjector({ textColor: e.currentTarget.value })}
              class="h-8 w-10 cursor-pointer rounded border border-border-subtle bg-bg-elevated p-0.5"
            />
            <input
              type="text"
              value={draftProjector.textColor}
              oninput={(e) => patchProjector({ textColor: e.currentTarget.value })}
              class="w-full rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 font-mono text-xs text-text-primary"
            />
          </div>
        </label>

        <label class="flex flex-col gap-1">
          <span class="text-text-secondary">Bayangan Teks</span>
          <input
            type="text"
            value={draftProjector.textShadow}
            oninput={(e) => patchProjector({ textShadow: e.currentTarget.value })}
            class="rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 font-mono text-[11px] text-text-primary"
          />
        </label>
      </div>
    </div>

    <!-- OBS Lower-Third Panel -->
    <ObsSettingsPanel
      style={draftObs}
      {obsUrl}
      onChange={handleObsChange}
      onSave={handleSave}
      {saving}
    />
  </div>
</div>
