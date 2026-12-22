<script lang="ts">
  import { app, view } from './lib/app.svelte';
  import LockScreen from './components/LockScreen.svelte';
  import MenuPanel from './components/MenuPanel.svelte';
  import Preferences from './components/Preferences.svelte';

  const VIEWS = { menu: MenuPanel, lock: LockScreen, preferences: Preferences };
  const View = VIEWS[view];
</script>

{#if app.state}
  <View state={app.state} />
{:else if app.error}
  <p class="error" role="alert">{app.error}</p>
{/if}

<style>
  .error { color: var(--danger); padding: 16px; }
</style>
