<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { LogicalSize } from "@tauri-apps/api/dpi";
  import * as Command from "$lib/components/ui/command/index.js";

  interface AppEntry {
    id: string;
    name: string;
    exec: string;
    icon: string;
    description: string;
  }

  const appWindow = getCurrentWindow();

  let query = $state("");
  let results: AppEntry[] = $state([]);
  let visible = $state(false);
  let ready = $state(false);

  const ITEM_HEIGHT = 40;
  const INPUT_HEIGHT = 48;
  const PADDING = 8;
  const MAX_RESULTS = 7;

  // Don't react to anything until mounted
  $effect(() => {
    ready = true;
    console.log("[fe] ready");
  });

  async function doSearch(q: string) {
    if (!ready) return;
    console.log("[fe] search:", JSON.stringify(q));
    results = await invoke<AppEntry[]>("search_apps", { query: q });
    console.log("[fe] results:", results.length);
    const resultCount = Math.min(results.length, MAX_RESULTS);
    const height = INPUT_HEIGHT + (resultCount > 0 ? resultCount * ITEM_HEIGHT + PADDING : 0);
    await appWindow.setSize(new LogicalSize(640, height));
    await appWindow.center();
  }

  async function launch(exec: string) {
    console.log("[fe] launch:", exec);
    await invoke("launch_app", { exec });
    query = "";
    results = [];
    visible = false;
    await invoke("hide_window");
  }

  function handleKeydown(e: KeyboardEvent) {
    console.log("[fe] key:", e.key);
    if (e.key === "Escape") {
      e.preventDefault();
      query = "";
      results = [];
      visible = false;
      invoke("hide_window");
    }
  }

  // Search reactively
  $effect(() => {
    doSearch(query);
  });

  // When window gets focus from hotkey, animate in
  $effect(() => {
    if (!ready) return;
    const unlisten = appWindow.onFocusChanged(({ payload: focused }) => {
      console.log("[fe] focus:", focused);
      if (focused) {
        query = "";
        visible = true;
      }
    });
    return () => { unlisten.then(f => f()); };
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="dark launcher" class:visible onkeydown={handleKeydown}>
  <Command.Root
    class="rounded-lg border-none bg-transparent"
    shouldFilter={false}
  >
    <Command.Input
      placeholder="Search apps..."
      bind:value={query}
      autofocus
      class="h-12 text-base"
    />
    {#if results.length > 0}
      <Command.List class="max-h-[280px]">
        {#each results as entry (entry.id)}
          <Command.Item
            value={entry.id}
            onSelect={() => launch(entry.exec)}
            class="flex items-center gap-3 px-3 py-2"
          >
            <div class="flex flex-col gap-0.5 min-w-0">
              <span class="text-sm font-medium truncate">{entry.name}</span>
              {#if entry.description}
                <span class="text-xs text-muted-foreground truncate"
                  >{entry.description}</span
                >
              {/if}
            </div>
          </Command.Item>
        {/each}
      </Command.List>
    {/if}
  </Command.Root>
</div>

<style>
  .launcher {
    background: var(--background);
    border: 1px solid var(--border);
    border-radius: 12px;
    overflow: hidden;
    opacity: 0;
    transform: scale(0.96) translateY(8px);
    transition:
      opacity 0.15s ease-out,
      transform 0.15s ease-out;
  }

  .launcher.visible {
    opacity: 1;
    transform: scale(1) translateY(0);
  }
</style>
