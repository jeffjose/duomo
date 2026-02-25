<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { LogicalSize } from "@tauri-apps/api/dpi";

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
  let selectedIndex = $state(0);
  let inputEl: HTMLInputElement | undefined = $state();

  const ITEM_HEIGHT = 48;
  const INPUT_HEIGHT = 72;
  const MAX_RESULTS = 7;

  async function search(q: string) {
    results = await invoke<AppEntry[]>("search_apps", { query: q });
    selectedIndex = 0;
    await resizeWindow(results.length);
  }

  async function resizeWindow(count: number) {
    const height = INPUT_HEIGHT + Math.min(count, MAX_RESULTS) * ITEM_HEIGHT;
    await appWindow.setSize(new LogicalSize(650, height));
    await appWindow.center();
  }

  async function launch(entry: AppEntry) {
    await invoke("launch_app", { exec: entry.exec });
    await dismiss();
  }

  async function dismiss() {
    query = "";
    results = [];
    selectedIndex = 0;
    await appWindow.setSize(new LogicalSize(650, INPUT_HEIGHT));
    await appWindow.hide();
  }

  function handleKeydown(e: KeyboardEvent) {
    switch (e.key) {
      case "ArrowDown":
        e.preventDefault();
        if (results.length > 0) {
          selectedIndex = (selectedIndex + 1) % results.length;
        }
        break;
      case "ArrowUp":
        e.preventDefault();
        if (results.length > 0) {
          selectedIndex = (selectedIndex - 1 + results.length) % results.length;
        }
        break;
      case "Enter":
        e.preventDefault();
        if (results[selectedIndex]) {
          launch(results[selectedIndex]);
        }
        break;
      case "Escape":
        e.preventDefault();
        dismiss();
        break;
    }
  }

  // Search when query changes
  $effect(() => {
    search(query);
  });

  // Listen for window focus changes
  $effect(() => {
    const unlisten = appWindow.onFocusChanged(({ payload: focused }) => {
      if (!focused) {
        dismiss();
      }
    });

    // Refocus input when window becomes visible
    const unlistenVisibility = appWindow.listen("tauri://focus", () => {
      query = "";
      inputEl?.focus();
    });

    return () => {
      unlisten.then((f) => f());
      unlistenVisibility.then((f) => f());
    };
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="launcher" onkeydown={handleKeydown}>
  <div class="search-bar">
    <svg
      class="search-icon"
      xmlns="http://www.w3.org/2000/svg"
      width="20"
      height="20"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <circle cx="11" cy="11" r="8" />
      <path d="m21 21-4.3-4.3" />
    </svg>
    <!-- svelte-ignore a11y_autofocus -->
    <input
      bind:this={inputEl}
      bind:value={query}
      type="text"
      placeholder="Search apps..."
      autofocus
      spellcheck="false"
    />
  </div>

  {#if results.length > 0}
    <div class="results">
      {#each results as entry, i}
        <button
          class="result-item"
          class:selected={i === selectedIndex}
          onclick={() => launch(entry)}
          onmouseenter={() => (selectedIndex = i)}
        >
          <div class="result-info">
            <span class="result-name">{entry.name}</span>
            {#if entry.description}
              <span class="result-desc">{entry.description}</span>
            {/if}
          </div>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .launcher {
    background: oklch(0.145 0 0 / 0.92);
    border: 1px solid oklch(0.269 0 0);
    border-radius: 12px;
    overflow: hidden;
    backdrop-filter: blur(20px);
  }

  .search-bar {
    display: flex;
    align-items: center;
    padding: 0 20px;
    height: 72px;
    gap: 12px;
  }

  .search-icon {
    color: oklch(0.556 0 0);
    flex-shrink: 0;
  }

  input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: oklch(0.985 0 0);
    font-size: 18px;
    font-family: inherit;
    caret-color: oklch(0.708 0 0);
  }

  input::placeholder {
    color: oklch(0.556 0 0);
  }

  .results {
    border-top: 1px solid oklch(0.269 0 0);
    padding: 4px 0;
  }

  .result-item {
    display: flex;
    align-items: center;
    width: 100%;
    height: 48px;
    padding: 0 20px;
    border: none;
    background: transparent;
    cursor: pointer;
    text-align: left;
    font-family: inherit;
    transition: background 0.1s;
  }

  .result-item:hover,
  .result-item.selected {
    background: oklch(0.269 0 0 / 0.5);
  }

  .result-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .result-name {
    color: oklch(0.985 0 0);
    font-size: 14px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .result-desc {
    color: oklch(0.556 0 0);
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
