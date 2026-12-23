<script lang="ts">
  import { DEFAULT_HOTKEY_CONFIG } from "../../lib/defaults";
  import type { HotkeyConfig, HotkeySettingsStatus, RemoteConnectionInfo } from "../../lib/types";

  interface Props {
    open: boolean;
    connectionInfo: RemoteConnectionInfo | null;
    hotkeyStatus: HotkeySettingsStatus | null;
    lowGpuPreview: boolean;
    canEdit: boolean;
    onClose: () => void;
    onToggleLowGpu: (enabled: boolean) => Promise<void>;
    onSaveHotkeys: (config: HotkeyConfig) => Promise<void>;
  }

  let {
    open,
    connectionInfo,
    hotkeyStatus,
    lowGpuPreview,
    canEdit,
    onClose,
    onToggleLowGpu,
    onSaveHotkeys,
  }: Props = $props();

  let nextSlide = $state(DEFAULT_HOTKEY_CONFIG.nextSlide);
  let prevSlide = $state(DEFAULT_HOTKEY_CONFIG.prevSlide);
  let clearText = $state(DEFAULT_HOTKEY_CONFIG.clearText);
  let saving = $state(false);
  let saveMessage = $state<string | null>(null);
  let copiedTarget = $state<"obs" | "stage" | "remote" | null>(null);

  $effect(() => {
    if (hotkeyStatus?.config) {
      nextSlide = hotkeyStatus.config.nextSlide;
      prevSlide = hotkeyStatus.config.prevSlide;
      clearText = hotkeyStatus.config.clearText;
    }
  });

  const obsUrl = $derived(connectionInfo?.obsUrl ?? "http://localhost:38450/obs");
  const stageUrl = $derived(connectionInfo?.stageUrl ?? "http://localhost:38450/stage");
  const remoteUrl = $derived(connectionInfo?.lanUrl ?? "http://localhost:38450/remote");

  async function copyText(target: "obs" | "stage" | "remote", value: string): Promise<void> {
    try {
      await navigator.clipboard.writeText(value);
      copiedTarget = target;
      setTimeout(() => {
        copiedTarget = null;
      }, 1800);
    } catch {
      // Ignore clipboard failures in restricted environments
    }
  }

  async function handleSaveHotkeys(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!canEdit || saving) return;
    saving = true;
    saveMessage = null;
    try {
      await onSaveHotkeys({
        nextSlide: nextSlide.trim() || DEFAULT_HOTKEY_CONFIG.nextSlide,
        prevSlide: prevSlide.trim() || DEFAULT_HOTKEY_CONFIG.prevSlide,
        clearText: clearText.trim() || DEFAULT_HOTKEY_CONFIG.clearText,
      });
      saveMessage = "Pintasan keyboard global diperbarui.";
    } catch (err) {
      saveMessage = `Gagal menyimpan pintasan: ${String(err)}`;
    } finally {
      saving = false;
    }
  }

  function handleKeydown(event: KeyboardEvent): void {
    if (open && event.key === "Escape") {
      onClose();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <div
    data-testid="settings-modal"
    role="dialog"
    aria-modal="true"
    aria-labelledby="settings-modal-title"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
  >
    <div class="w-full max-w-xl rounded-xl border border-border-strong bg-bg-surface shadow-2xl">
      <div class="flex items-center justify-between border-b border-border-subtle px-5 py-3.5">
        <div>
          <h2 id="settings-modal-title" class="text-base font-bold text-text-primary">
            Pengaturan &amp; Integrasi 1 PC
          </h2>
          <p class="text-xs text-text-secondary">
            URL output lokal (OBS / Stage), Mode Hemat GPU, dan Pintasan Keyboard Global
          </p>
        </div>
        <button
          type="button"
          onclick={onClose}
          aria-label="Tutup pengaturan"
          class="rounded-md p-1.5 text-text-secondary hover:bg-bg-hover hover:text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
        >
          ✕
        </button>
      </div>

      <div class="max-h-[78vh] space-y-5 overflow-y-auto p-5 text-xs">
        <!-- Local Broadcast URLs -->
        <section class="space-y-2">
          <h3 class="font-bold uppercase tracking-wider text-text-secondary">
            URL Browser Source &amp; Jaringan Lokal
          </h3>

          <div class="space-y-2">
            <div class="flex items-center gap-2 rounded-lg border border-border-subtle bg-bg-base px-3 py-2">
              <span class="w-24 shrink-0 font-semibold text-text-secondary">OBS Overlay</span>
              <code class="min-w-0 flex-1 truncate font-mono text-state-accent">{obsUrl}</code>
              <button
                type="button"
                data-testid="copy-obs-url"
                onclick={() => copyText("obs", obsUrl)}
                class="shrink-0 rounded bg-bg-elevated px-2.5 py-1 font-medium text-text-primary hover:bg-bg-hover cursor-pointer"
              >
                {copiedTarget === "obs" ? "Tersalin!" : "Salin /obs"}
              </button>
            </div>

            <div class="flex items-center gap-2 rounded-lg border border-border-subtle bg-bg-base px-3 py-2">
              <span class="w-24 shrink-0 font-semibold text-text-secondary">Stage Display</span>
              <code class="min-w-0 flex-1 truncate font-mono text-state-accent">{stageUrl}</code>
              <button
                type="button"
                data-testid="copy-stage-url"
                onclick={() => copyText("stage", stageUrl)}
                class="shrink-0 rounded bg-bg-elevated px-2.5 py-1 font-medium text-text-primary hover:bg-bg-hover cursor-pointer"
              >
                {copiedTarget === "stage" ? "Tersalin!" : "Salin /stage"}
              </button>
            </div>

            <div class="flex items-center gap-2 rounded-lg border border-border-subtle bg-bg-base px-3 py-2">
              <span class="w-24 shrink-0 font-semibold text-text-secondary">Mobile Remote</span>
              <code class="min-w-0 flex-1 truncate font-mono text-state-accent">{remoteUrl}</code>
              <button
                type="button"
                onclick={() => copyText("remote", remoteUrl)}
                class="shrink-0 rounded bg-bg-elevated px-2.5 py-1 font-medium text-text-primary hover:bg-bg-hover cursor-pointer"
              >
                {copiedTarget === "remote" ? "Tersalin!" : "Salin /remote"}
              </button>
            </div>
          </div>
        </section>

        <!-- Low GPU Preview Toggle (FR-013) -->
        <section class="space-y-2">
          <h3 class="font-bold uppercase tracking-wider text-text-secondary">
            Mode Hemat Grafis (Coexistence OBS 1 PC)
          </h3>
          <label class="flex items-center justify-between gap-3 rounded-lg border border-border-subtle bg-bg-elevated/70 p-3 cursor-pointer">
            <div>
              <div class="font-semibold text-text-primary">Aktifkan Mode Hemat GPU (Jeda Video Preview)</div>
              <p class="mt-0.5 text-[11px] text-text-secondary">
                Menjeda pratinjau video latar belakang di jendela Operator sementara jendela Proyektor tetap memutar video secara mulus.
              </p>
            </div>
            <input
              type="checkbox"
              data-testid="settings-low-gpu-toggle"
              checked={lowGpuPreview}
              disabled={!canEdit}
              onchange={(e) => void onToggleLowGpu(e.currentTarget.checked)}
              class="h-4 w-4 accent-state-live"
            />
          </label>
        </section>

        <!-- Global Hotkeys (FR-012) -->
        <section class="space-y-2.5">
          <div class="flex items-center justify-between">
            <h3 class="font-bold uppercase tracking-wider text-text-secondary">
              Pintasan Keyboard Global (Tetap Aktif Saat Fokus di OBS)
            </h3>
            {#if hotkeyStatus}
              <span class="rounded bg-bg-elevated px-2 py-0.5 font-mono text-[10px] text-text-secondary">
                Sesi: {hotkeyStatus.platformSession}
              </span>
            {/if}
          </div>

          {#if hotkeyStatus?.warning}
            <div
              data-testid="hotkey-platform-warning"
              class="rounded-lg border border-state-clear/40 bg-state-clear/10 px-3 py-2 text-[11px] text-amber-200"
            >
              {hotkeyStatus.warning}
            </div>
          {/if}

          <form onsubmit={handleSaveHotkeys} class="space-y-2.5">
            <div class="grid grid-cols-3 gap-2.5">
              <label class="flex flex-col gap-1">
                <span class="text-text-secondary">Slide Berikutnya</span>
                <input
                  type="text"
                  bind:value={nextSlide}
                  disabled={!canEdit}
                  class="rounded border border-border-subtle bg-bg-elevated px-2.5 py-1.5 font-mono text-xs text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
                />
              </label>

              <label class="flex flex-col gap-1">
                <span class="text-text-secondary">Slide Sebelumnya</span>
                <input
                  type="text"
                  bind:value={prevSlide}
                  disabled={!canEdit}
                  class="rounded border border-border-subtle bg-bg-elevated px-2.5 py-1.5 font-mono text-xs text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
                />
              </label>

              <label class="flex flex-col gap-1">
                <span class="text-text-secondary">Clear Text</span>
                <input
                  type="text"
                  bind:value={clearText}
                  disabled={!canEdit}
                  class="rounded border border-border-subtle bg-bg-elevated px-2.5 py-1.5 font-mono text-xs text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
                />
              </label>
            </div>

            <div class="flex items-center justify-between pt-1">
              <span class="text-[11px] text-state-live">{saveMessage ?? ""}</span>
              <button
                type="submit"
                disabled={!canEdit || saving}
                class="rounded-md bg-state-accent px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-blue-500 disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
              >
                {saving ? "Menyimpan..." : "Simpan Pintasan Global"}
              </button>
            </div>
          </form>
        </section>
      </div>
    </div>
  </div>
{/if}
