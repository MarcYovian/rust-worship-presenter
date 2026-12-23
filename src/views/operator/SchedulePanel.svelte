<script lang="ts">
  import type { ScheduleDetail, ScheduleItemSummary, ScheduleListItem } from "../../lib/types";

  interface Props {
    schedules: ScheduleListItem[];
    activeSchedule: ScheduleDetail;
    activeItemId: string | null;
    isDirty: boolean;
    canEdit: boolean;
    onSelectSchedule: (scheduleId: string) => void;
    onCreateNewSchedule: () => void;
    onSaveSchedule: () => void;
    onUpdateScheduleMeta: (name: string, serviceDate: string) => void;
    onSelectItem: (item: ScheduleItemSummary) => void;
    onReorderItems: (fromIndex: number, toIndex: number) => void;
    onRemoveItem: (itemId: string) => void;
    onAddAnnouncement: () => void;
    onEditAnnouncement: (item: ScheduleItemSummary) => void;
  }

  let {
    schedules,
    activeSchedule,
    activeItemId,
    isDirty,
    canEdit,
    onSelectSchedule,
    onCreateNewSchedule,
    onSaveSchedule,
    onUpdateScheduleMeta,
    onSelectItem,
    onReorderItems,
    onRemoveItem,
    onAddAnnouncement,
    onEditAnnouncement,
  }: Props = $props();

  let dragIndex = $state<number | null>(null);
  let dragOverIndex = $state<number | null>(null);

  function itemBadge(type: ScheduleItemSummary["itemType"]): { label: string; cls: string } {
    switch (type) {
      case "song":
        return { label: "Lagu", cls: "bg-[#60A5FA]/15 text-[#60A5FA]" };
      case "bible":
        return { label: "Alkitab", cls: "bg-[#FBBF24]/15 text-[#FBBF24]" };
      case "announcement":
        return { label: "Info", cls: "bg-[#C084FC]/15 text-[#C084FC]" };
    }
  }

  const scheduleRows = $derived(
    activeSchedule.items.map((item, idx) => ({
      item,
      idx,
      isActive: item.id === activeItemId,
      badge: itemBadge(item.itemType),
    }))
  );

  function handleDragStart(index: number, event: DragEvent): void {
    dragIndex = index;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData("text/plain", String(index));
    }
  }

  function handleDragOver(index: number, event: DragEvent): void {
    event.preventDefault();
    dragOverIndex = index;
  }

  function handleDrop(targetIndex: number, event: DragEvent): void {
    event.preventDefault();
    if (dragIndex !== null && dragIndex !== targetIndex) {
      onReorderItems(dragIndex, targetIndex);
    }
    dragIndex = null;
    dragOverIndex = null;
  }

  function handleDragEnd(): void {
    dragIndex = null;
    dragOverIndex = null;
  }
</script>

<aside
  data-testid="schedule-panel"
  class="flex h-full w-64 shrink-0 flex-col border-r border-border-subtle bg-bg-surface lg:w-72"
>
  <!-- Schedule Selector & Actions -->
  <div class="space-y-2 border-b border-border-subtle p-3">
    <div class="flex items-center justify-between gap-1.5">
      <h2 class="text-xs font-bold uppercase tracking-wider text-text-secondary">
        Jadwal Ibadah
      </h2>
      <div class="flex items-center gap-1">
        <button
          type="button"
          disabled={!canEdit}
          onclick={onCreateNewSchedule}
          title="Buat jadwal ibadah baru"
          class="rounded border border-border-subtle bg-bg-elevated px-2 py-0.5 text-[11px] font-medium text-text-secondary hover:bg-bg-hover hover:text-text-primary disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
        >
          + Baru
        </button>
        <button
          type="button"
          data-testid="btn-save-schedule"
          disabled={!canEdit}
          onclick={onSaveSchedule}
          class={`rounded px-2 py-0.5 text-[11px] font-semibold transition-colors disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
            isDirty
              ? "bg-state-live text-bg-base hover:bg-emerald-400"
              : "border border-border-subtle bg-bg-elevated text-text-secondary hover:bg-bg-hover"
          }`}
        >
          {isDirty ? "Simpan*" : "Simpan"}
        </button>
      </div>
    </div>

    {#if schedules.length > 0}
      <select
        aria-label="Muat jadwal tersimpan"
        value={activeSchedule.id}
        onchange={(e) => onSelectSchedule(e.currentTarget.value)}
        class="w-full rounded-md border border-border-subtle bg-bg-elevated px-2.5 py-1.5 text-xs font-medium text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
      >
        {#each schedules as sched (sched.id)}
          <option value={sched.id}>
            {sched.name} ({sched.itemCount})
          </option>
        {/each}
      </select>
    {/if}

    <div class="grid grid-cols-[1fr_auto] gap-1.5">
      <input
        type="text"
        aria-label="Nama jadwal"
        placeholder="Nama sesi ibadah..."
        disabled={!canEdit}
        value={activeSchedule.name}
        oninput={(e) =>
          onUpdateScheduleMeta(e.currentTarget.value, activeSchedule.serviceDate ?? "")}
        class="min-w-0 rounded border border-border-subtle bg-bg-base px-2 py-1 text-xs text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
      />
      <button
        type="button"
        data-testid="btn-add-announcement"
        disabled={!canEdit}
        onclick={onAddAnnouncement}
        class="shrink-0 rounded border border-border-strong bg-bg-elevated px-2 py-1 text-[11px] font-semibold text-text-primary hover:bg-bg-hover disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        + Pengumuman
      </button>
    </div>
  </div>

  <!-- Schedule Items List (Drag-and-Drop) -->
  <div class="flex-1 overflow-y-auto p-2 space-y-1">
    {#if activeSchedule.items.length === 0}
      <div class="rounded-lg border border-dashed border-border-subtle px-3 py-8 text-center text-xs text-text-muted">
        Jadwal masih kosong. Tambahkan lagu, ayat Alkitab dari laci bawah, atau klik
        <span class="font-semibold text-text-secondary">+ Pengumuman</span>.
      </div>
    {:else}
      {#each scheduleRows as { item, idx, isActive, badge } (item.id)}
        <div
          role="listitem"
          draggable={canEdit}
          ondragstart={(e) => handleDragStart(idx, e)}
          ondragover={(e) => handleDragOver(idx, e)}
          ondrop={(e) => handleDrop(idx, e)}
          ondragend={handleDragEnd}
          data-testid="schedule-item-row"
          data-active={isActive ? "true" : "false"}
          class={`group flex items-center gap-1.5 rounded-lg border px-2 py-2 transition-colors ${
            isActive
              ? "border-state-live bg-state-live/12"
              : dragOverIndex === idx
                ? "border-state-accent bg-bg-hover"
                : "border-transparent bg-bg-elevated/60 hover:bg-bg-hover"
          }`}
        >
          <span
            class="cursor-grab text-xs text-text-muted select-none px-0.5"
            title="Seret untuk mengurutkan ulang"
            aria-hidden="true"
          >
            ⋮⋮
          </span>

          <button
            type="button"
            onclick={() => onSelectItem(item)}
            class="min-w-0 flex-1 text-left focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
          >
            <div class="flex items-center gap-1.5">
              <span class={`shrink-0 rounded px-1.5 py-0.5 text-[10px] font-bold ${badge.cls}`}>
                {badge.label}
              </span>
              <span class="truncate text-xs font-semibold text-text-primary">
                {item.title}
              </span>
            </div>
            <div class="mt-0.5 flex items-center gap-2 text-[11px] text-text-muted tabular-nums">
              <span>{item.slides.length} slide</span>
              {#if isActive}
                <span class="font-mono text-[10px] font-bold text-state-live">ACTIVE</span>
              {/if}
            </div>
          </button>

          {#if canEdit}
            <div class="flex shrink-0 items-center gap-0.5 opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100">
              {#if item.itemType === "announcement"}
                <button
                  type="button"
                  onclick={() => onEditAnnouncement(item)}
                  title="Edit pengumuman"
                  class="rounded p-1 text-[11px] text-text-secondary hover:bg-bg-base hover:text-text-primary cursor-pointer"
                >
                  ✎
                </button>
              {/if}
              <button
                type="button"
                disabled={idx === 0}
                onclick={() => onReorderItems(idx, idx - 1)}
                title="Pindah ke atas"
                class="rounded p-1 text-[10px] text-text-secondary hover:bg-bg-base disabled:opacity-25 cursor-pointer"
              >
                ▲
              </button>
              <button
                type="button"
                disabled={idx === activeSchedule.items.length - 1}
                onclick={() => onReorderItems(idx, idx + 1)}
                title="Pindah ke bawah"
                class="rounded p-1 text-[10px] text-text-secondary hover:bg-bg-base disabled:opacity-25 cursor-pointer"
              >
                ▼
              </button>
              <button
                type="button"
                onclick={() => onRemoveItem(item.id)}
                title="Hapus dari jadwal"
                class="rounded p-1 text-[11px] text-text-muted hover:bg-state-black/20 hover:text-red-300 cursor-pointer"
              >
                ✕
              </button>
            </div>
          {/if}
        </div>
      {/each}
    {/if}
  </div>
</aside>
