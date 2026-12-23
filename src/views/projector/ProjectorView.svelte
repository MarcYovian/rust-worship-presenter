<script lang="ts">
  import { onMount } from "svelte";
  import SlideRenderer from "../../components/SlideRenderer.svelte";
  import { DEFAULT_PRESENTATION_STATE, DEFAULT_THEME } from "../../lib/defaults";
  import { resolveWsUrl } from "../../lib/runtime";
  import type { PresentationState, ServerEvent, Theme } from "../../lib/types";
  import { WorshipWsClient } from "../../lib/wsClient";

  let presentation = $state<PresentationState>({ ...DEFAULT_PRESENTATION_STATE });
  let activeTheme = $state<Theme>({ ...DEFAULT_THEME });

  function handleEvent(event: ServerEvent): void {
    switch (event.type) {
      case "StateSnapshot":
        presentation = event.state;
        if (event.activeTheme) {
          activeTheme = event.activeTheme;
        }
        break;
      case "PresentationUpdated":
        presentation = event.state;
        break;
      case "ThemeUpdated":
        activeTheme = event.theme;
        break;
    }
  }

  onMount(() => {
    const client = new WorshipWsClient({
      url: resolveWsUrl("/ws/view"),
      onEvent: handleEvent,
    });
    client.connect();
    return () => client.disconnect();
  });
</script>

<main
  data-testid="projector-view"
  class="h-dvh w-screen overflow-hidden cursor-none select-none bg-black"
>
  <SlideRenderer
    text={presentation.currentSlideText}
    reference={presentation.currentSlideReference}
    displayMode={presentation.displayMode}
    theme={activeTheme}
    lowGpuPreview={false}
    previewMode={false}
  />
</main>
