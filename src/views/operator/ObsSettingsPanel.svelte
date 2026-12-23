<script lang="ts">
  import type { ObsLowerThirdStyle } from "../../lib/types";

  interface Props {
    style: ObsLowerThirdStyle;
    obsUrl?: string;
    onChange: (updated: ObsLowerThirdStyle) => void;
    onSave?: () => void;
    saving?: boolean;
  }

  let { style, obsUrl = "http://localhost:38450/obs", onChange, onSave, saving = false }: Props = $props();

  let copied = $state(false);

  const FONT_OPTIONS = [
    "Plus Jakarta Sans",
    "Inter",
    "Segoe UI",
    "Roboto",
    "Montserrat",
    "Noto Sans",
  ];

  function patch(partial: Partial<ObsLowerThirdStyle>): void {
    onChange({ ...style, ...partial });
  }

  async function copyObsUrl(): Promise<void> {
    try {
      await navigator.clipboard.writeText(obsUrl);
      copied = true;
      setTimeout(() => {
        copied = false;
      }, 1800);
    } catch {
      // Fallback ignored in headless environments without clipboard permission
    }
  }
</script>

<div data-testid="obs-settings-panel" class="space-y-3 rounded-lg border border-border-subtle bg-bg-surface p-3">
  <div class="flex items-center justify-between gap-2">
    <div>
      <h3 class="text-xs font-bold uppercase tracking-wider text-text-primary">
        OBS Lower-Third (Independen)
      </h3>
      <p class="text-[11px] text-text-secondary">
        Gaya teks siaran transparan tanpa mengubah tata letak Proyektor
      </p>
    </div>
    {#if onSave}
      <button
        type="button"
        data-testid="obs-save-style"
        disabled={saving}
        onclick={onSave}
        class="rounded-md bg-state-live px-2.5 py-1 text-xs font-semibold text-bg-base hover:bg-emerald-400 disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        {saving ? "Menyimpan..." : "Simpan OBS"}
      </button>
    {/if}
  </div>

  <!-- Copy OBS Browser Source URL -->
  <div class="flex items-center gap-2 rounded-md border border-border-subtle bg-bg-base px-2.5 py-1.5">
    <span class="shrink-0 text-[11px] font-medium text-text-secondary">URL OBS:</span>
    <code class="min-w-0 flex-1 truncate font-mono text-xs text-state-accent">{obsUrl}</code>
    <button
      type="button"
      data-testid="obs-panel-copy-url"
      onclick={copyObsUrl}
      class="shrink-0 rounded bg-bg-elevated px-2 py-1 text-[11px] font-medium text-text-primary hover:bg-bg-hover focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
    >
      {copied ? "Tersalin!" : "Salin URL"}
    </button>
  </div>

  <div class="grid grid-cols-2 gap-2.5 text-xs">
    <label class="flex flex-col gap-1">
      <span class="text-text-secondary">Font</span>
      <select
        value={style.fontFamily}
        onchange={(e) => patch({ fontFamily: e.currentTarget.value })}
        class="rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
      >
        {#each FONT_OPTIONS as font (font)}
          <option value={font}>{font}</option>
        {/each}
      </select>
    </label>

    <label class="flex flex-col gap-1">
      <span class="text-text-secondary">Warna Teks</span>
      <div class="flex items-center gap-1.5">
        <input
          type="color"
          value={style.textColor}
          oninput={(e) => patch({ textColor: e.currentTarget.value })}
          class="h-8 w-10 cursor-pointer rounded border border-border-subtle bg-bg-elevated p-0.5"
        />
        <input
          type="text"
          value={style.textColor}
          oninput={(e) => patch({ textColor: e.currentTarget.value })}
          class="w-full rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 font-mono text-xs text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
        />
      </div>
    </label>

    <label class="flex flex-col gap-1">
      <span class="flex justify-between text-text-secondary">
        <span>Ukuran Font</span>
        <span class="font-mono tabular-nums text-text-primary">{style.fontSizePx}px</span>
      </span>
      <input
        type="range"
        min="24"
        max="72"
        step="2"
        value={style.fontSizePx}
        oninput={(e) => patch({ fontSizePx: Number(e.currentTarget.value) })}
        class="accent-state-accent"
      />
    </label>

    <label class="flex flex-col gap-1">
      <span class="flex justify-between text-text-secondary">
        <span>Margin Bawah</span>
        <span class="font-mono tabular-nums text-text-primary">{style.bottomMarginPx}px</span>
      </span>
      <input
        type="range"
        min="0"
        max="160"
        step="4"
        value={style.bottomMarginPx}
        oninput={(e) => patch({ bottomMarginPx: Number(e.currentTarget.value) })}
        class="accent-state-accent"
      />
    </label>

    <label class="flex flex-col gap-1">
      <span class="text-text-secondary">Maks. Baris (Lower-Third)</span>
      <select
        value={style.maxLines}
        onchange={(e) => patch({ maxLines: Number(e.currentTarget.value) })}
        class="rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
      >
        <option value={1}>1 Baris</option>
        <option value={2}>2 Baris (Default)</option>
        <option value={3}>3 Baris</option>
        <option value={4}>4 Baris</option>
      </select>
    </label>

    <label class="flex flex-col gap-1">
      <span class="text-text-secondary">Mode Backdrop</span>
      <select
        value={style.backdropMode}
        onchange={(e) =>
          patch({ backdropMode: e.currentTarget.value as ObsLowerThirdStyle["backdropMode"] })}
        class="rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
      >
        <option value="none">Tanpa Kotak (Outline Tegas)</option>
        <option value="gradient">Gradien Bawah Halus</option>
        <option value="box">Kotak Translucent Lembut</option>
      </select>
    </label>
  </div>

  <label class="flex items-center justify-between gap-2 rounded border border-border-subtle bg-bg-elevated/60 px-2.5 py-2 text-xs cursor-pointer">
    <div>
      <div class="font-medium text-text-primary">Auto-Fit Teks Panjang</div>
      <div class="text-[11px] text-text-secondary">
        Mengecilkan font bertahap hingga min. 24px agar wajah kamera tidak tertutup
      </div>
    </div>
    <input
      type="checkbox"
      checked={style.autoFitLongText}
      onchange={(e) => patch({ autoFitLongText: e.currentTarget.checked })}
      class="h-4 w-4 accent-state-live"
    />
  </label>

  {#if style.backdropMode === "box"}
    <div class="grid grid-cols-2 gap-2.5 text-xs">
      <label class="flex flex-col gap-1">
        <span class="text-text-secondary">Warna Backdrop (CSS)</span>
        <input
          type="text"
          value={style.backdropColor}
          oninput={(e) => patch({ backdropColor: e.currentTarget.value })}
          class="rounded border border-border-subtle bg-bg-elevated px-2 py-1.5 font-mono text-xs text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
        />
      </label>
      <label class="flex flex-col gap-1">
        <span class="flex justify-between text-text-secondary">
          <span>Radius Sudut</span>
          <span class="font-mono tabular-nums text-text-primary">{style.backdropRadiusPx}px</span>
        </span>
        <input
          type="range"
          min="0"
          max="32"
          step="2"
          value={style.backdropRadiusPx}
          oninput={(e) => patch({ backdropRadiusPx: Number(e.currentTarget.value) })}
          class="accent-state-accent"
        />
      </label>
    </div>
  {/if}
</div>
