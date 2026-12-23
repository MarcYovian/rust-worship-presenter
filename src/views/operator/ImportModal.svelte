<script lang="ts">
  import * as ipc from "../../lib/ipc";

  interface Props {
    open: boolean;
    initialKind?: "songs" | "bible";
    canUseIpc: boolean;
    onClose: () => void;
    onImported: (kind: "songs" | "bible", message: string) => void;
  }

  let { open, initialKind = "songs", canUseIpc, onClose, onImported }: Props = $props();

  let kind = $state<"songs" | "bible">("songs");
  let format = $state<"txt" | "json">("txt");
  let rawContent = $state("");
  let busy = $state(false);
  let statusMsg = $state<string | null>(null);
  let errorMsg = $state<string | null>(null);

  $effect(() => {
    if (open) {
      kind = initialKind;
      format = initialKind === "bible" ? "json" : "txt";
      statusMsg = null;
      errorMsg = null;
    }
  });

  async function handlePickFile(): Promise<void> {
    if (!canUseIpc || busy) return;
    busy = true;
    errorMsg = null;
    statusMsg = null;
    try {
      const { open: openDialog } = await import("@tauri-apps/plugin-dialog");
      const selected = await openDialog({
        multiple: false,
        filters: [
          {
            name: kind === "songs" ? "File Lagu (.txt, .json)" : "File Alkitab (.json, .txt)",
            extensions: ["txt", "json"],
          },
        ],
      });
      if (!selected || Array.isArray(selected)) {
        busy = false;
        return;
      }

      if (kind === "songs") {
        const res = await ipc.importSongsFile(selected);
        const msg = `Berhasil mengimpor ${res.importedCount} lagu.`;
        statusMsg = msg;
        onImported("songs", msg);
      } else {
        const res = await ipc.importBibleFile(selected);
        const msg = `Berhasil mengimpor ${res.importedCount} ayat Alkitab (${res.translation}).`;
        statusMsg = msg;
        onImported("bible", msg);
      }
    } catch (err) {
      errorMsg = `Gagal impor file: ${String(err)}`;
    } finally {
      busy = false;
    }
  }

  async function handlePasteImport(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!canUseIpc || busy || !rawContent.trim()) return;
    busy = true;
    errorMsg = null;
    statusMsg = null;
    try {
      if (kind === "songs") {
        const res = await ipc.importSongsContent(rawContent, format);
        const msg = `Berhasil mengimpor ${res.importedCount} lagu dari teks ${format.toUpperCase()}.`;
        statusMsg = msg;
        rawContent = "";
        onImported("songs", msg);
      } else {
        const res = await ipc.importBibleContent(rawContent, format);
        const msg = `Berhasil mengimpor ${res.importedCount} ayat Alkitab (${res.translation}).`;
        statusMsg = msg;
        rawContent = "";
        onImported("bible", msg);
      }
    } catch (err) {
      errorMsg = `Gagal memproses teks impor: ${String(err)}`;
    } finally {
      busy = false;
    }
  }
</script>

{#if open}
  <div
    data-testid="import-modal"
    role="dialog"
    aria-modal="true"
    aria-labelledby="import-modal-title"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
  >
    <div class="w-full max-w-xl rounded-xl border border-border-strong bg-bg-surface shadow-2xl">
      <div class="flex items-center justify-between border-b border-border-subtle px-5 py-3.5">
        <h2 id="import-modal-title" class="text-base font-bold text-text-primary">
          Impor Offline TXT / JSON
        </h2>
        <button
          type="button"
          onclick={onClose}
          aria-label="Tutup modal impor"
          class="rounded p-1 text-text-secondary hover:bg-bg-hover hover:text-text-primary cursor-pointer"
        >
          ✕
        </button>
      </div>

      <div class="space-y-4 p-5 text-xs">
        <div class="grid grid-cols-2 gap-2">
          <button
            type="button"
            onclick={() => {
              kind = "songs";
              format = "txt";
            }}
            class={`rounded-md border px-3 py-2 font-semibold cursor-pointer ${
              kind === "songs"
                ? "border-state-accent bg-state-accent/20 text-text-primary"
                : "border-border-subtle bg-bg-elevated text-text-secondary"
            }`}
          >
            Bank Lagu (.txt / .json)
          </button>
          <button
            type="button"
            onclick={() => {
              kind = "bible";
              format = "json";
            }}
            class={`rounded-md border px-3 py-2 font-semibold cursor-pointer ${
              kind === "bible"
                ? "border-state-accent bg-state-accent/20 text-text-primary"
                : "border-border-subtle bg-bg-elevated text-text-secondary"
            }`}
          >
            Alkitab Indonesia TB (.json / .txt)
          </button>
        </div>

        {#if statusMsg}
          <div class="rounded border border-state-live/40 bg-state-live/15 px-3 py-2 text-emerald-200">
            {statusMsg}
          </div>
        {/if}

        {#if errorMsg}
          <div class="rounded border border-state-black/50 bg-state-black/15 px-3 py-2 text-red-200">
            {errorMsg}
          </div>
        {/if}

        <div class="flex items-center justify-between rounded-lg border border-border-subtle bg-bg-base p-3">
          <div>
            <div class="font-semibold text-text-primary">Impor dari Berkas Lokal</div>
            <div class="text-[11px] text-text-secondary">
              Pilih berkas `.txt` atau `.json` (contoh tersedia di folder `samples/`)
            </div>
          </div>
          <button
            type="button"
            disabled={!canUseIpc || busy}
            onclick={handlePickFile}
            class="rounded-md bg-state-accent px-3.5 py-2 font-semibold text-white hover:bg-blue-500 disabled:opacity-40 cursor-pointer"
          >
            Pilih File...
          </button>
        </div>

        <form onsubmit={handlePasteImport} class="space-y-2.5">
          <div class="flex items-center justify-between">
            <span class="font-semibold text-text-secondary">Atau Tempel Konten Langsung:</span>
            <select
              bind:value={format}
              class="rounded border border-border-subtle bg-bg-elevated px-2 py-1 text-text-primary"
            >
              <option value="txt">Format TXT</option>
              <option value="json">Format JSON</option>
            </select>
          </div>

          <textarea
            rows="7"
            bind:value={rawContent}
            placeholder={kind === "songs"
              ? "Besar Setia-Mu\n\n[Verse 1]\nBesar setia-Mu, ya Tuhan Bapaku\nTiada bayang perubahan pada-Mu"
              : '{"translation":"TB","verses":[{"bookNumber":43,"bookName":"Yohanes","bookAliases":"Yoh","chapter":3,"verse":16,"text":"Karena begitu besar kasih Allah..."}]}'}
            class="w-full rounded-lg border border-border-subtle bg-bg-elevated p-3 font-mono text-[11px] text-text-primary placeholder:text-text-muted focus-visible:outline-2 focus-visible:outline-state-accent"
          ></textarea>

          <div class="flex justify-end gap-2">
            <button
              type="button"
              onclick={onClose}
              class="rounded-md border border-border-subtle bg-bg-elevated px-3 py-1.5 text-text-secondary hover:bg-bg-hover cursor-pointer"
            >
              Tutup
            </button>
            <button
              type="submit"
              disabled={!canUseIpc || busy || !rawContent.trim()}
              class="rounded-md bg-state-live px-4 py-1.5 font-bold text-bg-base hover:bg-emerald-400 disabled:opacity-40 cursor-pointer"
            >
              {busy ? "Memproses..." : "Impor Sekarang"}
            </button>
          </div>
        </form>
      </div>
    </div>
  </div>
{/if}
