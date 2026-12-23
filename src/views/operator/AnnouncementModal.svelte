<script lang="ts">
  import type { ScheduleItemSummary } from "../../lib/types";

  interface Props {
    open: boolean;
    item: ScheduleItemSummary | null;
    onClose: () => void;
    onSave: (title: string, slideTexts: string[], existingId?: string) => void;
  }

  let { open, item, onClose, onSave }: Props = $props();

  let title = $state("");
  let slidesText = $state("");

  $effect(() => {
    if (!open) return;
    if (item) {
      title = item.title;
      slidesText = item.slides.map((s) => s.text).join("\n\n");
    } else {
      title = "Pengumuman Ibadah";
      slidesText = "";
    }
  });

  function handleSubmit(event: SubmitEvent): void {
    event.preventDefault();
    const parts = slidesText
      .replace(/\r\n?/g, "\n")
      .split(/\n\s*\n/)
      .map((s) => s.trim())
      .filter((s) => s.length > 0);
    if (!title.trim() || parts.length === 0) return;
    onSave(title.trim(), parts, item?.id);
    onClose();
  }
</script>

{#if open}
  <div
    data-testid="announcement-modal"
    role="dialog"
    aria-modal="true"
    aria-labelledby="announcement-modal-title"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
  >
    <div class="w-full max-w-lg rounded-xl border border-border-strong bg-bg-surface shadow-2xl">
      <div class="flex items-center justify-between border-b border-border-subtle px-5 py-3.5">
        <h2 id="announcement-modal-title" class="text-base font-bold text-text-primary">
          {item ? "Edit Pengumuman" : "Tambah Pengumuman ke Jadwal"}
        </h2>
        <button
          type="button"
          onclick={onClose}
          aria-label="Tutup modal pengumuman"
          class="rounded p-1 text-text-secondary hover:bg-bg-hover cursor-pointer"
        >
          ✕
        </button>
      </div>

      <form onsubmit={handleSubmit} class="space-y-4 p-5 text-xs">
        <label class="flex flex-col gap-1">
          <span class="font-medium text-text-secondary">Judul Pengumuman</span>
          <input
            type="text"
            required
            bind:value={title}
            placeholder="Contoh: Warta Jemaat Minggu Ini"
            class="rounded-md border border-border-subtle bg-bg-elevated px-3 py-2 text-sm text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
          />
        </label>

        <label class="flex flex-col gap-1">
          <span class="font-medium text-text-secondary">
            Isi Slide (pisahkan beberapa slide dengan baris kosong)
          </span>
          <textarea
            rows="6"
            required
            bind:value={slidesText}
            placeholder="Ibadah Doa Malam&#10;Rabu, 19.00 WIB di Ruang Utama&#10;&#10;Latihan Tim Musik&#10;Sabtu, 16.00 WIB"
            class="rounded-md border border-border-subtle bg-bg-elevated p-3 text-xs text-text-primary placeholder:text-text-muted focus-visible:outline-2 focus-visible:outline-state-accent"
          ></textarea>
        </label>

        <div class="flex justify-end gap-2">
          <button
            type="button"
            onclick={onClose}
            class="rounded-md border border-border-subtle bg-bg-elevated px-3 py-1.5 text-text-secondary hover:bg-bg-hover cursor-pointer"
          >
            Batal
          </button>
          <button
            type="submit"
            class="rounded-md bg-state-live px-4 py-1.5 font-bold text-bg-base hover:bg-emerald-400 cursor-pointer"
          >
            Simpan Pengumuman
          </button>
        </div>
      </form>
    </div>
  </div>
{/if}
