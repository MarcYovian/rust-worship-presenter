<script lang="ts">
  import type { RemoteConnectionInfo } from "../../lib/types";

  interface Props {
    open: boolean;
    info: RemoteConnectionInfo | null;
    loading?: boolean;
    regenerating?: boolean;
    onClose: () => void;
    onRefresh: () => void;
    onRegeneratePin: () => Promise<void>;
  }

  let {
    open,
    info,
    loading = false,
    regenerating = false,
    onClose,
    onRefresh,
    onRegeneratePin,
  }: Props = $props();

  let copied = $state(false);

  const qrDataUrl = $derived(
    info?.qrSvg ? `data:image/svg+xml;charset=utf-8,${encodeURIComponent(info.qrSvg)}` : null
  );

  async function copyLanUrl(): Promise<void> {
    if (!info?.lanUrl) return;
    try {
      await navigator.clipboard.writeText(info.lanUrl);
      copied = true;
      setTimeout(() => {
        copied = false;
      }, 1800);
    } catch {
      // Ignore clipboard failures in restricted environments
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
    data-testid="remote-qr-modal"
    role="dialog"
    aria-modal="true"
    aria-labelledby="remote-qr-title"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
  >
    <div class="w-full max-w-md rounded-xl border border-border-strong bg-bg-surface shadow-2xl">
      <div class="flex items-center justify-between border-b border-border-subtle px-5 py-3.5">
        <div>
          <h2 id="remote-qr-title" class="text-base font-bold text-text-primary">
            Mobile Remote (QR &amp; PIN)
          </h2>
          <p class="text-xs text-text-secondary">
            Scan QR dari HP di jaringan Wi-Fi yang sama tanpa instalasi aplikasi
          </p>
        </div>
        <button
          type="button"
          onclick={onClose}
          aria-label="Tutup modal QR"
          class="rounded-md p-1.5 text-text-secondary hover:bg-bg-hover hover:text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
        >
          ✕
        </button>
      </div>

      <div class="space-y-4 p-5">
        {#if loading && !info}
          <div class="py-10 text-center text-sm text-text-secondary">Memuat info jaringan lokal...</div>
        {:else if info}
          <!-- QR Code Display (rendered safely via data:image/svg+xml) -->
          <div class="flex flex-col items-center">
            <div class="rounded-xl border border-border-strong bg-[#121722] p-3">
              {#if qrDataUrl}
                <img
                  src={qrDataUrl}
                  alt="QR Code alamat Mobile Remote"
                  class="h-44 w-44 rounded"
                />
              {:else}
                <div class="flex h-44 w-44 items-center justify-center text-xs text-text-muted">
                  QR tidak tersedia
                </div>
              {/if}
            </div>

            <!-- 4-digit PIN display -->
            <div class="mt-4 w-full rounded-lg border border-border-subtle bg-bg-elevated p-3 text-center">
              <div class="text-[11px] font-semibold uppercase tracking-wider text-text-secondary">
                PIN Sesi Aktif
              </div>
              <div
                data-testid="remote-pin-display"
                class="mt-1 font-mono text-3xl font-bold tracking-[0.35em] text-state-live tabular-nums"
              >
                {info.pin}
              </div>
              <div class="mt-1 text-[11px] text-text-muted tabular-nums">
                Remote terhubung: <strong class="text-text-primary">{info.connectedRemotes}</strong>
              </div>
            </div>
          </div>

          <!-- LAN URL Copy -->
          <div class="flex items-center gap-2 rounded-lg border border-border-subtle bg-bg-base px-3 py-2">
            <code class="min-w-0 flex-1 truncate font-mono text-xs text-state-accent">
              {info.lanUrl}
            </code>
            <button
              type="button"
              onclick={copyLanUrl}
              class="shrink-0 rounded bg-bg-elevated px-2.5 py-1 text-xs font-medium text-text-primary hover:bg-bg-hover focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
            >
              {copied ? "Tersalin!" : "Salin URL"}
            </button>
          </div>

          <!-- Regenerate PIN & Refresh Actions -->
          <div class="flex items-center justify-between gap-2 pt-1">
            <button
              type="button"
              onclick={onRefresh}
              class="rounded-md border border-border-subtle bg-bg-elevated px-3 py-2 text-xs font-medium text-text-secondary hover:bg-bg-hover hover:text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
            >
              Segarkan Status
            </button>

            <button
              type="button"
              data-testid="btn-regenerate-pin"
              disabled={regenerating}
              onclick={onRegeneratePin}
              class="rounded-md bg-state-clear px-3.5 py-2 text-xs font-bold text-bg-base hover:bg-amber-400 disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
            >
              {regenerating ? "Memperbarui..." : "Regenerate PIN (Putuskan Semua Remote)"}
            </button>
          </div>
        {:else}
          <div class="rounded-lg border border-border-subtle bg-bg-base p-4 text-center text-xs text-text-secondary">
            Info QR &amp; PIN tersedia saat aplikasi berjalan di desktop Tauri.
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}
