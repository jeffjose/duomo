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
  let visible = $state(true);

  const ITEM_HEIGHT = 40;
  const INPUT_HEIGHT = 48;
  const PADDING = 8;
  const MAX_RESULTS = 7;

  async function search(q: string) {
    results = await invoke<AppEntry[]>("search_apps", { query: q });
    await resizeWindow(results.length);
  }

  async function resizeWindow(count: number) {
    const resultCount = Math.min(count, MAX_RESULTS);
    const height =
      INPUT_HEIGHT + (resultCount > 0 ? resultCount * ITEM_HEIGHT + PADDING : 0);
    await appWindow.setSize(new LogicalSize(640, height));
    await appWindow.center();
  }

  async function launch(exec: string) {
    await invoke("launch_app", { exec });
    await dismiss();
  }

  async function show() {
    query = "";
    results = [];
    await appWindow.setSize(new LogicalSize(640, INPUT_HEIGHT));
    await appWindow.center();
    await appWindow.show();
    await appWindow.setFocus();
    requestAnimationFrame(() => {
      visible = true;
    });
  }

  async function dismiss() {
    visible = false;
    setTimeout(async () => {
      query = "";
      results = [];
      await appWindow.setSize(new LogicalSize(640, INPUT_HEIGHT));
      await appWindow.hide();
    }, 120);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      dismiss();
    }
  }

  $effect(() => {
    search(query);
  });

  $effect(() => {
    const unlistenFocus = appWindow.onFocusChanged(({ payload: focused }) => {
      if (focused && !visible) {
        show();
      }
    });

    return () => {
      unlistenFocus.then((f) => f());
    };
  });
</script>

<div class="dark">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="launcher" class:visible onkeydown={handleKeydown}>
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
</div>

<style>
  .launcher {
    background: oklch(0.141 0.005 285.823 / 0.95);
    border: 1px solid oklch(1 0 0 / 0.1);
    border-radius: 12px;
    overflow: hidden;
    backdrop-filter: blur(20px);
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
