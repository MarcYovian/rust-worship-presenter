<script lang="ts">
  import type { SaveSongInput, SectionType, SongDetail, Theme } from "../../lib/types";

  interface DraftSection {
    uid: string;
    id: string | null;
    sectionType: SectionType;
    label: string;
    slidesText: string;
  }

  interface Props {
    open: boolean;
    song: SongDetail | null;
    themes: Theme[];
    onClose: () => void;
    onSave: (input: SaveSongInput) => Promise<void>;
  }

  let { open, song, themes, onClose, onSave }: Props = $props();

  let title = $state("");
  let author = $state("");
  let copyright = $state("");
  let defaultThemeId = $state("");
  let sections = $state<DraftSection[]>([]);
  let saving = $state(false);
  let errorMsg = $state<string | null>(null);

  const SECTION_TYPES: Array<{ value: SectionType; label: string }> = [
    { value: "verse", label: "Verse" },
    { value: "pre_chorus", label: "Pre-Chorus" },
    { value: "chorus", label: "Chorus" },
    { value: "bridge", label: "Bridge" },
    { value: "ending", label: "Ending" },
    { value: "other", label: "Lainnya" },
  ];

  $effect(() => {
    if (!open) return;
    errorMsg = null;
    if (song) {
      title = song.title;
      author = song.author ?? "";
      copyright = song.copyright ?? "";
      defaultThemeId = song.defaultThemeId ?? "";
      sections = song.sections
        .slice()
        .sort((a, b) => a.sortOrder - b.sortOrder)
        .map((sec, idx) => ({
          uid: `${sec.id}-${idx}`,
          id: sec.id,
          sectionType: sec.sectionType,
          label: sec.label,
          slidesText: sec.slides.join("\n\n"),
        }));
    } else {
      title = "";
      author = "";
      copyright = "";
      defaultThemeId = "";
      sections = [
        {
          uid: `sec-${Date.now()}-1`,
          id: null,
          sectionType: "verse",
          label: "Verse 1",
          slidesText: "",
        },
        {
          uid: `sec-${Date.now()}-2`,
          id: null,
          sectionType: "chorus",
          label: "Chorus",
          slidesText: "",
        },
      ];
    }
  });

  function addSection(type: SectionType): void {
    const count = sections.filter((s) => s.sectionType === type).length + 1;
    const baseLabel = SECTION_TYPES.find((t) => t.value === type)?.label ?? "Bagian";
    sections = [
      ...sections,
      {
        uid: `sec-${Date.now()}-${Math.random()}`,
        id: null,
        sectionType: type,
        label: type === "verse" ? `${baseLabel} ${count}` : baseLabel,
        slidesText: "",
      },
    ];
  }

  function removeSection(uid: string): void {
    sections = sections.filter((s) => s.uid !== uid);
  }

  function moveSection(index: number, delta: number): void {
    const target = index + delta;
    if (target < 0 || target >= sections.length) return;
    const next = [...sections];
    const [moved] = next.splice(index, 1);
    next.splice(target, 0, moved);
    sections = next;
  }

  async function handleSubmit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!title.trim()) {
      errorMsg = "Judul lagu wajib diisi.";
      return;
    }

    const mappedSections = sections
      .map((sec, idx) => {
        const slides = sec.slidesText
          .replace(/\r\n?/g, "\n")
          .split(/\n\s*\n/)
          .map((s) => s.trim())
          .filter((s) => s.length > 0);
        return {
          id: sec.id,
          sectionType: sec.sectionType,
          label: sec.label.trim() || `Bagian ${idx + 1}`,
          sortOrder: idx,
          slides,
        };
      })
      .filter((sec) => sec.slides.length > 0);

    if (mappedSections.length === 0) {
      errorMsg = "Tambahkan minimal satu bagian lagu berisi lirik.";
      return;
    }

    saving = true;
    errorMsg = null;
    try {
      await onSave({
        id: song?.id ?? null,
        title: title.trim(),
        author: author.trim() || null,
        copyright: copyright.trim() || null,
        defaultThemeId: defaultThemeId || null,
        sections: mappedSections,
      });
      onClose();
    } catch (err) {
      errorMsg = `Gagal menyimpan lagu: ${String(err)}`;
    } finally {
      saving = false;
    }
  }
</script>

{#if open}
  <div
    data-testid="song-editor-modal"
    role="dialog"
    aria-modal="true"
    aria-labelledby="song-editor-title"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
  >
    <div class="flex max-h-[88vh] w-full max-w-2xl flex-col rounded-xl border border-border-strong bg-bg-surface shadow-2xl">
      <div class="flex items-center justify-between border-b border-border-subtle px-5 py-3.5">
        <h2 id="song-editor-title" class="text-base font-bold text-text-primary">
          {song ? "Edit Lagu" : "Tambah Lagu Baru"}
        </h2>
        <button
          type="button"
          onclick={onClose}
          aria-label="Tutup editor lagu"
          class="rounded p-1 text-text-secondary hover:bg-bg-hover hover:text-text-primary cursor-pointer"
        >
          ✕
        </button>
      </div>

      <form onsubmit={handleSubmit} class="flex min-h-0 flex-1 flex-col">
        <div class="flex-1 space-y-4 overflow-y-auto p-5 text-xs">
          {#if errorMsg}
            <div class="rounded border border-state-black/50 bg-state-black/15 px-3 py-2 text-red-200">
              {errorMsg}
            </div>
          {/if}

          <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <label class="flex flex-col gap-1 sm:col-span-2">
              <span class="font-medium text-text-secondary">Judul Lagu *</span>
              <input
                type="text"
                required
                bind:value={title}
                placeholder="Contoh: Besar Setia-Mu"
                class="rounded-md border border-border-subtle bg-bg-elevated px-3 py-2 text-sm text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
              />
            </label>

            <label class="flex flex-col gap-1">
              <span class="font-medium text-text-secondary">Penulis / Pencipta</span>
              <input
                type="text"
                bind:value={author}
                placeholder="Opsional"
                class="rounded-md border border-border-subtle bg-bg-elevated px-3 py-1.5 text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
              />
            </label>

            <label class="flex flex-col gap-1">
              <span class="font-medium text-text-secondary">Tema Bawaan</span>
              <select
                bind:value={defaultThemeId}
                class="rounded-md border border-border-subtle bg-bg-elevated px-2.5 py-1.5 text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
              >
                <option value="">Mengikuti tema aktif</option>
                {#each themes as t (t.id)}
                  <option value={t.id}>{t.name}</option>
                {/each}
              </select>
            </label>
          </div>

          <div class="space-y-2">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <span class="font-bold uppercase tracking-wider text-text-secondary">
                Bagian Lagu (pisahkan antar slide dengan 1 baris kosong)
              </span>
              <div class="flex flex-wrap gap-1">
                {#each SECTION_TYPES as st (st.value)}
                  <button
                    type="button"
                    onclick={() => addSection(st.value)}
                    class="rounded border border-border-subtle bg-bg-elevated px-2 py-1 text-[11px] text-text-secondary hover:bg-bg-hover hover:text-text-primary cursor-pointer"
                  >
                    + {st.label}
                  </button>
                {/each}
              </div>
            </div>

            {#each sections as sec, idx (sec.uid)}
              <div class="space-y-2 rounded-lg border border-border-subtle bg-bg-base p-3">
                <div class="flex items-center gap-2">
                  <select
                    bind:value={sec.sectionType}
                    class="rounded border border-border-subtle bg-bg-elevated px-2 py-1 text-text-primary"
                  >
                    {#each SECTION_TYPES as st (st.value)}
                      <option value={st.value}>{st.label}</option>
                    {/each}
                  </select>
                  <input
                    type="text"
                    bind:value={sec.label}
                    placeholder="Label bagian (mis. Verse 1)"
                    class="flex-1 rounded border border-border-subtle bg-bg-elevated px-2.5 py-1 text-text-primary"
                  />
                  <button
                    type="button"
                    disabled={idx === 0}
                    onclick={() => moveSection(idx, -1)}
                    class="rounded border border-border-subtle bg-bg-elevated px-2 py-1 text-text-secondary disabled:opacity-30 cursor-pointer"
                  >
                    ▲
                  </button>
                  <button
                    type="button"
                    disabled={idx === sections.length - 1}
                    onclick={() => moveSection(idx, 1)}
                    class="rounded border border-border-subtle bg-bg-elevated px-2 py-1 text-text-secondary disabled:opacity-30 cursor-pointer"
                  >
                    ▼
                  </button>
                  <button
                    type="button"
                    onclick={() => removeSection(sec.uid)}
                    class="rounded border border-border-subtle bg-bg-elevated px-2 py-1 text-red-300 hover:bg-state-black/20 cursor-pointer"
                  >
                    Hapus
                  </button>
                </div>

                <textarea
                  rows="4"
                  bind:value={sec.slidesText}
                  placeholder="Baris 1 lirik&#10;Baris 2 lirik&#10;&#10;Slide kedua pada bagian ini..."
                  class="w-full rounded border border-border-subtle bg-bg-elevated p-2.5 font-sans text-xs text-text-primary placeholder:text-text-muted focus-visible:outline-2 focus-visible:outline-state-accent"
                ></textarea>
              </div>
            {/each}
          </div>
        </div>

        <div class="flex items-center justify-end gap-2 border-t border-border-subtle px-5 py-3">
          <button
            type="button"
            onclick={onClose}
            class="rounded-md border border-border-subtle bg-bg-elevated px-3.5 py-1.5 text-xs font-medium text-text-secondary hover:bg-bg-hover cursor-pointer"
          >
            Batal
          </button>
          <button
            type="submit"
            disabled={saving}
            class="rounded-md bg-state-live px-4 py-1.5 text-xs font-bold text-bg-base hover:bg-emerald-400 disabled:opacity-50 cursor-pointer"
          >
            {saving ? "Menyimpan..." : "Simpan Lagu"}
          </button>
        </div>
      </form>
    </div>
  </div>
{/if}
