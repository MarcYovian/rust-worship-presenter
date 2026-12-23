<script lang="ts">
  import { onMount } from "svelte";
  import {
    applyRouteDocumentClasses,
    detectTauriWindowLabel,
    resolveCurrentBrowserRoute,
    resolveRoute,
    type RouteView,
  } from "./lib/router";
  import ObsOverlay from "./views/obs/ObsOverlay.svelte";
  import OperatorView from "./views/operator/OperatorView.svelte";
  import ProjectorView from "./views/projector/ProjectorView.svelte";
  import MobileRemote from "./views/remote/MobileRemote.svelte";
  import StageDisplay from "./views/stage/StageDisplay.svelte";

  interface Props {
    initialRoute?: RouteView;
  }

  let { initialRoute }: Props = $props();

  let currentView = $state<RouteView>(resolveCurrentBrowserRoute());

  $effect(() => {
    if (initialRoute) {
      currentView = initialRoute;
      applyRouteDocumentClasses(initialRoute);
    }
  });

  onMount(() => {
    applyRouteDocumentClasses(currentView);

    // Double-check Tauri window label asynchronously in case metadata wasn't injected synchronously.
    void detectTauriWindowLabel().then((label) => {
      if (!label) return;
      const resolved = resolveRoute(window.location.pathname, label);
      if (resolved !== currentView) {
        currentView = resolved;
        applyRouteDocumentClasses(resolved);
      }
    });

    const onPopState = () => {
      const next = resolveCurrentBrowserRoute();
      currentView = next;
      applyRouteDocumentClasses(next);
    };

    window.addEventListener("popstate", onPopState);
    return () => window.removeEventListener("popstate", onPopState);
  });
</script>

{#if currentView === "obs"}
  <ObsOverlay />
{:else if currentView === "stage"}
  <StageDisplay />
{:else if currentView === "remote"}
  <MobileRemote />
{:else if currentView === "projector"}
  <ProjectorView />
{:else}
  <OperatorView />
{/if}
