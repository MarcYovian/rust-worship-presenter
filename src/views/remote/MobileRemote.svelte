<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import ConnectionPill from "../../components/ConnectionPill.svelte";
  import LockBanner from "../../components/LockBanner.svelte";
  import SlideRenderer from "../../components/SlideRenderer.svelte";
  import {
    DEFAULT_PRESENTATION_STATE,
    DEFAULT_THEME,
    extractSectionJumps,
  } from "../../lib/defaults";
  import { resolveServerOrigin, resolveWsUrl } from "../../lib/runtime";
  import { getSectionColor } from "../../lib/sectionColors";
  import type {
    DisplayMode,
    PresentationState,
    RemoteCommand,
    ScheduleDetail,
    ServerEvent,
    Theme,
  } from "../../lib/types";
  import { WorshipWsClient, type ConnectionStatus } from "../../lib/wsClient";

  const SESSION_STORAGE_KEY = "rwp_remote_token";

  let pinDigits = $state<[string, string, string, string]>(["", "", "", ""]);
  let pinInputEls: Array<HTMLInputElement | null> = [null, null, null, null];
  let authError = $state<string | null>(null);
  let revokedMessage = $state<string | null>(null);
  let isAuthenticating = $state(false);
  let sessionToken = $state<string | null>(null);

  let wsClient: WorshipWsClient | null = null;
  let connectionStatus = $state<ConnectionStatus>("disconnected");
  let presentation = $state<PresentationState>({ ...DEFAULT_PRESENTATION_STATE });
  let activeSchedule = $state<ScheduleDetail | null>(null);
  let activeTheme = $state<Theme>({ ...DEFAULT_THEME });

  const pinValue = $derived(pinDigits.join(""));

  const activeItem = $derived.by(() => {
    if (!activeSchedule) return null;
    if (presentation.activeItemId) {
      const found = activeSchedule.items.find((i) => i.id === presentation.activeItemId);
      if (found) return found;
    }
    return activeSchedule.items[0] ?? null;
  });

  const sectionJumpItems = $derived(
    extractSectionJumps(activeItem?.slides ?? []).map((group) => ({
      group,
      token: getSectionColor(group.sectionType, group.label, activeItem?.itemType),
    }))
  );

  const slideRows = $derived(
    (activeItem?.slides ?? []).map((slide, idx) => ({
      slide,
      idx,
      isLive: idx === presentation.activeSlideIndex,
      token: getSectionColor(slide.sectionType, slide.sectionLabel, activeItem?.itemType),
    }))
  );

  function saveToken(token: string | null): void {
    try {
      if (token) {
        sessionStorage.setItem(SESSION_STORAGE_KEY, token);
      } else {
        sessionStorage.removeItem(SESSION_STORAGE_KEY);
      }
    } catch {
      // Ignore storage access errors in restricted mobile browsers
    }
  }

  function loadStoredToken(): string | null {
    try {
      return sessionStorage.getItem(SESSION_STORAGE_KEY);
    } catch {
      return null;
    }
  }

  function handleServerEvent(event: ServerEvent): void {
    switch (event.type) {
      case "StateSnapshot":
        presentation = event.state;
        activeSchedule = event.activeSchedule;
        if (event.activeTheme) {
          activeTheme = event.activeTheme;
        }
        break;
      case "PresentationUpdated":
        presentation = event.state;
        break;
      case "ScheduleUpdated":
        activeSchedule = event.schedule;
        break;
      case "ThemeUpdated":
        activeTheme = event.theme;
        break;
      case "Error":
        authError = event.message;
        break;
    }
  }

  function connectRemoteWs(token: string): void {
    wsClient?.disconnect();
    const url = resolveWsUrl(`/ws/remote?token=${encodeURIComponent(token)}`);
    wsClient = new WorshipWsClient({
      url,
      onEvent: handleServerEvent,
      onStatusChange: (status) => {
        connectionStatus = status;
      },
      onAuthRevoked: (reason) => {
        wsClient = null;
        sessionToken = null;
        saveToken(null);
        pinDigits = ["", "", "", ""];
        revokedMessage = reason || "PIN sesi diperbarui oleh operator. Silakan masukkan PIN baru.";
        authError = null;
        void tick().then(() => {
          if (pinDigits.every((d) => d === "")) {
            pinInputEls[0]?.focus();
          }
        });
      },
    });
    wsClient.connect();
  }

  function sendCommand(command: RemoteCommand): void {
    wsClient?.sendCommand(command);
  }

  function toggleDisplayMode(mode: DisplayMode): void {
    const nextMode: DisplayMode = presentation.displayMode === mode ? "Live" : mode;
    sendCommand({ type: "SetDisplayMode", mode: nextMode });
  }

  function handleSelectScheduleItem(event: Event): void {
    const select = event.currentTarget as HTMLSelectElement;
    const itemId = select.value;
    if (!itemId) return;
    sendCommand({ type: "SelectScheduleItem", itemId, slideIndex: 0 });
  }

  function handlePinInput(index: number, event: Event): void {
    const input = event.currentTarget as HTMLInputElement;
    const digitsOnly = input.value.replace(/\D/g, "");
    authError = null;

    if (digitsOnly.length === 0) {
      const next: [string, string, string, string] = [...pinDigits];
      next[index] = "";
      pinDigits = next;
      input.value = "";
      return;
    }

    if (digitsOnly.length > 1) {
      const chars = digitsOnly.slice(0, 4).split("");
      const next: [string, string, string, string] = [...pinDigits];
      for (let i = 0; i < chars.length && index + i < 4; i++) {
        next[index + i] = chars[i];
      }
      pinDigits = next;
      input.value = next[index];
      const focusIdx = Math.min(3, index + chars.length);
      pinInputEls[focusIdx]?.focus();
      return;
    }

    const next: [string, string, string, string] = [...pinDigits];
    next[index] = digitsOnly;
    pinDigits = next;
    input.value = digitsOnly;
    if (index < 3) {
      pinInputEls[index + 1]?.focus();
    }
  }

  function handlePinKeydown(index: number, event: KeyboardEvent): void {
    if (event.key === "Backspace" && !pinDigits[index] && index > 0) {
      pinDigits[index - 1] = "";
      pinInputEls[index - 1]?.focus();
      event.preventDefault();
    } else if (event.key === "ArrowLeft" && index > 0) {
      pinInputEls[index - 1]?.focus();
      event.preventDefault();
    } else if (event.key === "ArrowRight" && index < 3) {
      pinInputEls[index + 1]?.focus();
      event.preventDefault();
    }
  }

  function handlePinPaste(event: ClipboardEvent): void {
    const pasted = event.clipboardData?.getData("text") ?? "";
    const digits = pasted.replace(/\D/g, "").slice(0, 4);
    if (!digits) return;
    event.preventDefault();
    pinDigits = [digits[0] ?? "", digits[1] ?? "", digits[2] ?? "", digits[3] ?? ""];
    authError = null;
    const targetIdx = Math.min(3, digits.length);
    pinInputEls[targetIdx]?.focus();
  }

  async function submitPin(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (pinValue.length !== 4 || isAuthenticating) return;

    isAuthenticating = true;
    authError = null;
    revokedMessage = null;

    try {
      const response = await fetch(`${resolveServerOrigin()}/api/remote/auth`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ pin: pinValue }),
      });

      if (response.ok) {
        const data = (await response.json()) as { token: string };
        pinDigits = ["", "", "", ""];
        sessionToken = data.token;
        saveToken(data.token);
        connectRemoteWs(data.token);
      } else if (response.status === 401) {
        authError = "PIN salah. Periksa 4 digit PIN di layar Operator.";
        pinDigits = ["", "", "", ""];
        void tick().then(() => {
          if (pinDigits.every((d) => d === "")) {
            pinInputEls[0]?.focus();
          }
        });
      } else if (response.status === 429) {
        authError = "Terlalu banyak percobaan gagal. Tunggu 60 detik sebelum mencoba lagi.";
      } else {
        authError = `Gagal masuk (HTTP ${response.status}).`;
      }
    } catch {
      authError = "Tidak dapat terhubung ke server lokal. Pastikan Wi-Fi sama dengan komputer Operator.";
    } finally {
      isAuthenticating = false;
    }
  }

  function logoutRemote(): void {
    wsClient?.disconnect();
    wsClient = null;
    sessionToken = null;
    saveToken(null);
    pinDigits = ["", "", "", ""];
    revokedMessage = null;
    authError = null;
  }

  onMount(() => {
    const existing = loadStoredToken();
    if (existing) {
      sessionToken = existing;
      connectRemoteWs(existing);
    } else {
      pinInputEls[0]?.focus();
    }
  });

  onDestroy(() => {
    wsClient?.disconnect();
  });
</script>

<main
  data-testid="mobile-remote"
  class="mx-auto flex min-h-dvh w-full max-w-md flex-col bg-bg-base text-text-primary"
>
  {#if !sessionToken}
    <!-- PIN Login Screen -->
    <div
      data-testid="remote-login-screen"
      class="flex flex-1 flex-col justify-center px-6 py-10"
    >
      <div class="rounded-xl border border-border-subtle bg-bg-surface p-6">
        <div class="mb-6 text-center">
          <div class="mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-xl bg-state-live/15 font-display text-lg font-bold text-state-live border border-state-live/30">
            RWP
          </div>
          <h1 class="text-xl font-bold tracking-tight text-text-primary">Mobile Remote</h1>
          <p class="mt-1 text-sm text-text-secondary">
            Masukkan PIN 4 digit dari layar Operator desktop
          </p>
        </div>

        {#if revokedMessage}
          <div
            data-testid="remote-revoked-banner"
            role="alert"
            class="mb-4 rounded-lg border border-state-clear/40 bg-state-clear/10 px-3.5 py-2.5 text-sm text-amber-200"
          >
            {revokedMessage}
          </div>
        {/if}

        {#if authError}
          <div
            data-testid="remote-auth-error"
            role="alert"
            class="mb-4 rounded-lg border border-state-black/50 bg-state-black/15 px-3.5 py-2.5 text-sm text-red-200"
          >
            {authError}
          </div>
        {/if}

        <form onsubmit={submitPin} class="space-y-5">
          <div class="grid grid-cols-4 gap-3" onpaste={handlePinPaste}>
            {#each [0, 1, 2, 3] as idx (idx)}
              <input
                bind:this={pinInputEls[idx]}
                data-testid={`pin-digit-${idx}`}
                type="text"
                inputmode="numeric"
                pattern="[0-9]*"
                maxlength="4"
                autocomplete="one-time-code"
                aria-label={`Digit PIN ${idx + 1}`}
                value={pinDigits[idx]}
                oninput={(e) => handlePinInput(idx, e)}
                onkeydown={(e) => handlePinKeydown(idx, e)}
                class="h-16 w-full rounded-lg border border-border-strong bg-bg-elevated text-center font-mono text-2xl font-bold text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
              />
            {/each}
          </div>

          <button
            type="submit"
            data-testid="pin-submit"
            disabled={pinValue.length !== 4 || isAuthenticating}
            class="min-h-[48px] w-full rounded-lg bg-state-live px-4 py-3 text-base font-semibold text-bg-base transition-colors hover:bg-emerald-400 disabled:cursor-not-allowed disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
          >
            {isAuthenticating ? "Memverifikasi..." : "Hubungkan Remote"}
          </button>
        </form>
      </div>
    </div>
  {:else}
    <!-- Authenticated Mobile Remote Control Surface -->
    <header class="sticky top-0 z-20 border-b border-border-subtle bg-bg-surface">
      <div class="flex items-center justify-between gap-2 px-3 py-2">
        <!-- Schedule item selector -->
        <div class="flex min-w-0 flex-1 items-center gap-2">
          <ConnectionPill status={connectionStatus} compact={true} />
          {#if activeSchedule && activeSchedule.items.length > 0}
            <select
              data-testid="remote-item-select"
              aria-label="Pilih item jadwal"
              value={presentation.activeItemId ?? activeItem?.id ?? ""}
              onchange={handleSelectScheduleItem}
              class="min-w-0 flex-1 truncate rounded-md border border-border-subtle bg-bg-elevated px-2.5 py-2 text-sm font-semibold text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent"
            >
              {#each activeSchedule.items as item (item.id)}
                <option value={item.id}>{item.title}</option>
              {/each}
            </select>
          {:else}
            <span class="truncate text-sm font-semibold text-text-primary">
              {presentation.activeItemTitle || "Belum ada jadwal"}
            </span>
          {/if}
        </div>

        <!-- Emergency buttons top-right: Logo | Black | Clear (min-h-[40px] per DESIGN.md 6.5) -->
        <div class="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            data-testid="remote-btn-logo"
            onclick={() => toggleDisplayMode("Logo")}
            class={`min-h-[40px] rounded-md px-2.5 text-xs font-bold transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
              presentation.displayMode === "Logo"
                ? "bg-state-logo text-white"
                : "border border-border-subtle bg-bg-elevated text-text-secondary hover:bg-bg-hover"
            }`}
          >
            Logo
          </button>
          <button
            type="button"
            data-testid="remote-btn-black"
            onclick={() => toggleDisplayMode("BlackScreen")}
            class={`min-h-[40px] rounded-md px-2.5 text-xs font-bold transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
              presentation.displayMode === "BlackScreen"
                ? "bg-state-black text-white"
                : "border border-border-subtle bg-bg-elevated text-text-secondary hover:bg-bg-hover"
            }`}
          >
            Black
          </button>
          <button
            type="button"
            data-testid="remote-btn-clear"
            onclick={() => toggleDisplayMode("ClearText")}
            class={`min-h-[40px] rounded-md px-2.5 text-xs font-bold transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
              presentation.displayMode === "ClearText"
                ? "bg-state-clear text-bg-base"
                : "border border-border-subtle bg-bg-elevated text-text-secondary hover:bg-bg-hover"
            }`}
          >
            Clear
          </button>
        </div>
      </div>

      <!-- Lock Banner directly below top utility bar -->
      <LockBanner
        displayMode={presentation.displayMode}
        compact={true}
        onUnlock={() => sendCommand({ type: "SetDisplayMode", mode: "Live" })}
      />
    </header>

    <!-- Lightweight 16:9 Live Visual Preview (CSS + text, NO video stream) -->
    <section class="border-b border-border-subtle bg-bg-base p-3">
      <div
        data-testid="remote-live-preview"
        class="relative aspect-video w-full overflow-hidden rounded-lg border border-border-strong bg-black"
      >
        <SlideRenderer
          text={presentation.currentSlideText}
          reference={presentation.currentSlideReference}
          displayMode={presentation.displayMode}
          theme={activeTheme}
          lightweight={true}
          previewMode={true}
        />
        <span
          class={`absolute top-2 right-2 z-40 rounded px-1.5 py-0.5 font-mono text-[10px] font-bold uppercase ${
            presentation.displayMode === "Live"
              ? "bg-state-live text-bg-base"
              : presentation.displayMode === "ClearText"
                ? "bg-state-clear text-bg-base"
                : presentation.displayMode === "BlackScreen"
                  ? "bg-state-black text-white"
                  : "bg-state-logo text-white"
          }`}
        >
          {presentation.displayMode === "Live" ? "LIVE" : presentation.displayMode}
        </span>
      </div>
    </section>

    <!-- Navigation Strip: PREV | Slide X of Y | NEXT -->
    <section class="grid grid-cols-[1fr_auto_1fr] items-center gap-2 border-b border-border-subtle bg-bg-surface px-3 py-2.5">
      <button
        type="button"
        data-testid="remote-btn-prev"
        disabled={presentation.totalSlides === 0 || presentation.activeSlideIndex <= 0}
        onclick={() => sendCommand({ type: "PrevSlide" })}
        class="min-h-[56px] rounded-lg border border-border-strong bg-bg-elevated px-3 text-sm font-bold text-text-primary transition-colors active:scale-[0.98] hover:bg-bg-hover disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        ◀ PREV
      </button>

      <div class="px-2 text-center">
        <div data-testid="remote-slide-counter" class="text-sm font-bold text-text-primary tabular-nums">
          {#if presentation.totalSlides > 0}
            Slide {presentation.activeSlideIndex + 1} of {presentation.totalSlides}
          {:else}
            0 / 0
          {/if}
        </div>
        <div class="mt-0.5 max-w-[120px] truncate text-xs text-text-secondary">
          {presentation.activeSectionLabel || "-"}
        </div>
      </div>

      <button
        type="button"
        data-testid="remote-btn-next"
        disabled={
          presentation.totalSlides === 0 ||
          presentation.activeSlideIndex >= presentation.totalSlides - 1
        }
        onclick={() => sendCommand({ type: "NextSlide" })}
        class="min-h-[56px] rounded-lg bg-state-live px-3 text-sm font-bold text-bg-base transition-colors active:scale-[0.98] hover:bg-emerald-400 disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        NEXT ▶
      </button>
    </section>

    <!-- Section Jump Chips -->
    {#if sectionJumpItems.length > 0}
      <section class="flex items-center gap-1.5 overflow-x-auto border-b border-border-subtle bg-bg-base px-3 py-2">
        {#each sectionJumpItems as { group, token } (group.key)}
          <button
            type="button"
            data-testid="remote-section-chip"
            data-section-label={group.label}
            onclick={() =>
              sendCommand({ type: "SelectSlideIndex", slideIndex: group.firstSlideIndex })}
            class="shrink-0 rounded-full border px-3 py-1.5 text-xs font-semibold transition-colors hover:brightness-110 focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
            style:color={token.hex}
            style:background-color={token.badgeBg}
            style:border-color={token.borderColor}
          >
            {group.label}
          </button>
        {/each}
      </section>
    {/if}

    <!-- Dense Slide List with Mini 16:9 Thumbnails -->
    <section class="flex-1 divide-y divide-border-subtle overflow-y-auto">
      {#if slideRows.length > 0}
        {#each slideRows as { slide, idx, isLive, token } (slide.index)}
          <button
            type="button"
            data-testid="remote-slide-item"
            data-slide-index={idx}
            data-active={isLive ? "true" : "false"}
            onclick={() => sendCommand({ type: "SelectSlideIndex", slideIndex: idx })}
            class={`flex w-full items-center gap-3 px-3 py-2.5 text-left transition-colors focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer ${
              isLive
                ? "bg-state-live/15 border-l-4 border-l-state-live"
                : "bg-bg-base hover:bg-bg-surface border-l-4 border-l-transparent"
            }`}
          >
            <!-- Mini 16:9 thumbnail -->
            <div class="relative flex aspect-video w-20 shrink-0 flex-col justify-between overflow-hidden rounded border border-border-subtle bg-bg-elevated p-1.5">
              <div class="line-clamp-2 text-[8px] leading-tight text-text-primary">
                {slide.text}
              </div>
              <div
                class="h-1 w-full rounded-full"
                style:background-color={token.hex}
              ></div>
            </div>

            <!-- Lyric text & metadata -->
            <div class="min-w-0 flex-1">
              <div class="mb-0.5 flex items-center gap-1.5">
                <span class="font-mono text-[11px] font-semibold text-text-muted tabular-nums">
                  {idx + 1}
                </span>
                <span
                  class="rounded px-1.5 py-0.5 text-[10px] font-bold uppercase"
                  style:color={token.hex}
                  style:background-color={token.badgeBg}
                >
                  {slide.sectionLabel}
                </span>
                {#if isLive}
                  <span class="ml-auto rounded bg-state-live px-1.5 py-0.5 font-mono text-[10px] font-bold text-bg-base">
                    LIVE
                  </span>
                {/if}
              </div>
              <p class="line-clamp-2 whitespace-pre-line text-sm text-text-primary">
                {slide.text}
              </p>
            </div>
          </button>
        {/each}
      {:else}
        <div class="px-4 py-10 text-center text-sm text-text-secondary">
          Jadwal ibadah kosong. Tambahkan lagu atau ayat dari jendela Operator.
        </div>
      {/if}
    </section>

    <footer class="border-t border-border-subtle bg-bg-surface px-3 py-2 flex items-center justify-between text-xs text-text-muted">
      <span>Rust Worship Presenter Remote</span>
      <button
        type="button"
        onclick={logoutRemote}
        class="rounded px-2 py-1 text-text-secondary hover:bg-bg-hover hover:text-text-primary focus-visible:outline-2 focus-visible:outline-state-accent cursor-pointer"
      >
        Keluar PIN
      </button>
    </footer>
  {/if}
</main>
