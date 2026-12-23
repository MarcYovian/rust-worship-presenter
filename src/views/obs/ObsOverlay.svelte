<script lang="ts">
  import { onMount } from "svelte";
  import LowerThirdRenderer from "../../components/LowerThirdRenderer.svelte";
  import { DEFAULT_PRESENTATION_STATE, DEFAULT_THEME } from "../../lib/defaults";
  import { applyRouteDocumentClasses } from "../../lib/router";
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
    applyRouteDocumentClasses("obs");
    const client = new WorshipWsClient({
      url: resolveWsUrl("/ws/view"),
      onEvent: handleEvent,
    });
    client.connect();
    return () => client.disconnect();
  });
</script>

<!-- ZERO control UI, ZERO scrollbars, ZERO connection pill: 100% transparent OBS canvas -->
<main
  data-testid="obs-overlay"
  class="fixed inset-0 h-dvh w-screen overflow-hidden bg-transparent pointer-events-none select-none"
>
  <LowerThirdRenderer
    text={presentation.currentSlideText}
    reference={presentation.currentSlideReference}
    displayMode={presentation.displayMode}
    style={activeTheme.obsLowerThirdStyle}
    previewMode={false}
  />
</main>
