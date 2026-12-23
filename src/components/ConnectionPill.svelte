<script lang="ts">
  import type { ConnectionStatus } from "../lib/wsClient";

  interface Props {
    status: ConnectionStatus;
    compact?: boolean;
  }

  let { status, compact = false }: Props = $props();

  const meta = $derived.by(() => {
    switch (status) {
      case "connected":
        return {
          label: "Terhubung",
          dotClass: "bg-state-live",
          pillClass: "border-state-live/40 bg-state-live/10 text-state-live",
        };
      case "connecting":
      case "reconnecting":
        return {
          label: status === "connecting" ? "Menghubungkan..." : "Menyambung ulang...",
          dotClass: "bg-state-clear animate-pulse",
          pillClass: "border-state-clear/40 bg-state-clear/10 text-state-clear",
        };
      case "disconnected":
      default:
        return {
          label: "Terputus",
          dotClass: "bg-state-offline",
          pillClass: "border-state-offline/40 bg-state-offline/10 text-state-offline",
        };
    }
  });
</script>

<span
  data-testid="connection-pill"
  data-status={status}
  class={`inline-flex items-center gap-1.5 rounded-full border font-medium select-none ${meta.pillClass} ${
    compact ? "px-2 py-0.5 text-[11px]" : "px-2.5 py-1 text-xs"
  }`}
  title={`Status WebSocket: ${meta.label}`}
>
  <span class={`h-2 w-2 rounded-full shrink-0 ${meta.dotClass}`} aria-hidden="true"></span>
  {#if !compact}
    <span>{meta.label}</span>
  {:else}
    <span class="sr-only">{meta.label}</span>
  {/if}
</span>
