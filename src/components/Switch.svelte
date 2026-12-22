<script lang="ts">
  interface Props {
    label: string;
    on: boolean;
    onchange: (on: boolean) => unknown;
    hint?: string;
    error?: string | null;
  }
  const { label, on, onchange, hint, error }: Props = $props();
</script>

<label class="line">
  <span>
    {label}
    {#if hint}<span class="hint">{hint}</span>{/if}
    {#if error}<span class="hint error" role="alert">{error}</span>{/if}
  </span>
  <input type="checkbox" role="switch" checked={on} onchange={(event) => void onchange(event.currentTarget.checked)} />
</label>

<style>
  .hint { display: block; }
  .error { color: var(--danger); }
  input {
    appearance: none;
    flex: none;
    width: 36px;
    height: 21px;
    margin: 0;
    border-radius: 11px;
    background: var(--raised);
    box-shadow: inset 0 0 0 1px var(--muted);
  }
  input::before {
    content: '';
    display: block;
    width: 13px;
    height: 13px;
    margin: 4px;
    border-radius: 50%;
    background: var(--muted);
  }
  input:checked { background: var(--accent); box-shadow: none; }
  input:checked::before { background: var(--on-accent); transform: translateX(15px); }
  @media (prefers-reduced-motion: no-preference) {
    input { transition: background-color 0.15s; }
    input::before { transition: transform 0.15s ease-out; }
  }
</style>
