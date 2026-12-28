<!-- 汎用ドロップダウン選択コンポーネント（BeerCSS 準拠） -->
<script lang="ts" generics="T">
  let {
    value = $bindable(),
    options,
    label,
    ariaLabel,
    disabled = false,
    full = false,
    onchange,
  }: {
    value: T;
    options: { value: T; label: string }[];
    label?: string;
    ariaLabel?: string;
    disabled?: boolean;
    full?: boolean;
    onchange?: (val: T) => void;
  } = $props();

  let containerEl = $state<HTMLDivElement | null>(null);
  let isOpen = $state<boolean>(false);
  let openUpward = $state<boolean>(false);

  let selectedLabel = $derived(
    options.find((opt) => opt.value === value)?.label ?? String(value ?? ""),
  );

  function updateDirection(): void {
    if (!containerEl) return;
    const rect = containerEl.getBoundingClientRect();
    const spaceBelow = window.innerHeight - rect.bottom;
    openUpward = spaceBelow < 240 && rect.top > spaceBelow;
  }

  function toggleOpen(): void {
    if (disabled) return;
    if (!isOpen) updateDirection();
    isOpen = !isOpen;
  }

  function selectItem(nextVal: T): void {
    isOpen = false;
    if (nextVal === value) return;
    value = nextVal;
    onchange?.(nextVal);
  }

  function handleWindowPointerDown(event: PointerEvent): void {
    if (!isOpen) return;
    const target = event.target;
    if (target instanceof Node && containerEl?.contains(target)) return;
    isOpen = false;
  }

  function handleWindowKeyDown(event: KeyboardEvent): void {
    if (event.key === "Escape" && isOpen) {
      event.preventDefault();
      event.stopPropagation();
      isOpen = false;
    }
  }
</script>

<svelte:window
  onpointerdown={handleWindowPointerDown}
  onkeydown={handleWindowKeyDown}
/>

<div
  bind:this={containerEl}
  class={["dropdown-container", full && "full-width"]}
>
  {#if label}
    <span class="dropdown-label">{label}</span>
  {/if}

  <button
    type="button"
    class="border small dropdown-button"
    aria-label={ariaLabel ?? label}
    aria-haspopup="listbox"
    aria-expanded={isOpen}
    {disabled}
    onclick={toggleOpen}
  >
    <span class="dropdown-sizer">
      <span class="dropdown-text">{selectedLabel}</span>
      {#each options as opt, i (`${String(opt.value)}-${i}`)}
        <span class="dropdown-ghost" aria-hidden="true">{opt.label}</span>
      {/each}
    </span>
    <i class={["dropdown-arrow", isOpen && "rotated"]}>arrow_drop_down</i>
  </button>

  {#if isOpen}
    <div
      class={[
        "dropdown-panel surface-container elevate",
        openUpward && "open-up",
      ]}
      role="listbox"
      aria-label={ariaLabel ?? label}
    >
      {#each options as opt, i (`${String(opt.value)}-${i}`)}
        <button
          type="button"
          class={["dropdown-option", opt.value === value && "selected"]}
          role="option"
          aria-selected={opt.value === value}
          onclick={() => selectItem(opt.value)}
        >
          <span class="max truncate">{opt.label}</span>
          {#if opt.value === value}
            <i class="tiny primary-text">check</i>
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .dropdown-arrow {
    flex-shrink: 0;
    transition: transform 0.15s ease;
  }

  .dropdown-arrow.rotated {
    transform: rotate(180deg);
  }

  .dropdown-button {
    display: inline-flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.45rem;
    width: 100%;
    min-width: 0;
    max-width: 100%;
    margin: 0;
    padding-inline: 0.85rem 0.55rem;
  }

  .dropdown-container {
    position: relative;
    display: inline-flex;
    flex-direction: column;
    min-width: 0;
    max-width: 100%;
  }

  .dropdown-container.full-width {
    display: flex;
    flex: 1 1 0%;
    width: 100%;
  }

  .dropdown-ghost {
    visibility: hidden;
    height: 0;
    pointer-events: none;
    user-select: none;
  }

  .dropdown-label {
    margin-bottom: 0.25rem;
    padding-left: 0.25rem;
    overflow: hidden;
    font-size: 0.75rem;
    text-overflow: ellipsis;
    white-space: nowrap;
    opacity: 0.82;
  }

  .dropdown-option {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.5rem;
    inline-size: 100%;
    block-size: auto;
    min-block-size: 2.2rem;
    margin: 0;
    padding: 0.45rem 0.75rem;
    overflow: hidden;
    font-size: 0.85rem;
    line-height: 1.3;
    text-align: left;
    text-transform: none;
    color: inherit;
    background: transparent;
    border: none;
    border-radius: 0.4rem;
    box-shadow: none;
    cursor: pointer;
  }

  .dropdown-option::after,
  .dropdown-option::before {
    content: none;
    display: none;
  }

  .dropdown-option:hover {
    background-color: rgba(128, 128, 128, 0.16);
  }

  .dropdown-option.selected {
    font-weight: 600;
    background-color: rgba(0, 100, 148, 0.18);
  }

  .dropdown-panel {
    position: absolute;
    inset-block-start: calc(100% + 0.3rem);
    inset-inline-start: 0;
    z-index: 150;
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    min-inline-size: 100%;
    max-inline-size: 100%;
    max-block-size: 16rem;
    padding: 0.35rem;
    overflow-y: auto;
    border: 1px solid rgba(128, 128, 128, 0.26);
    border-radius: 0.55rem;
  }

  .dropdown-panel.open-up {
    inset-block-start: auto;
    inset-block-end: calc(100% + 0.3rem);
  }

  .dropdown-sizer {
    display: inline-grid;
    flex: 1;
    min-width: 0;
    text-align: left;
  }

  .dropdown-text,
  .dropdown-ghost {
    grid-area: 1 / 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .truncate {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
