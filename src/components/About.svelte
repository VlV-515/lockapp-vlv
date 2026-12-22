<script lang="ts">
  import { ArrowUpRight, CircleUser, Code, Scale } from '@lucide/svelte';
  import icon from '../../Support/AppIcon.svg';
  import { actions, t } from '../lib/app.svelte';
  import type { State } from '../lib/types';

  const { state }: { state: State } = $props();
  const LINKS = [
    { link: 'project', text: 'projectRepository', icon: Code },
    { link: 'profile', text: 'githubProfile', icon: CircleUser },
    { link: 'license', text: 'mitLicense', icon: Scale },
  ] as const;
</script>

<div class="intro">
  <img src={icon} alt="" width="104" height="104" draggable="false" />
  <h2>Lockapp vlv</h2>
  <p class="muted">{t('version')} {state.version}</p>
  <p class="muted">{t('aboutSummary')}</p>
</div>

<div class="card">
  {#each LINKS as { link, text, icon: Icon } (link)}
    <button class="line" onclick={() => void actions.open(link)}><Icon size={16} /><span>{t(text)}</span><ArrowUpRight size={15} /></button>
  {/each}
</div>

<p class="legal muted">{t('copyright')}</p>

<style>
  .intro { text-align: center; padding: 26px 0 28px; }
  .intro h2 { font-size: 22px; font-weight: 650; letter-spacing: -0.01em; margin: 10px 0 2px; }
  .line { width: 100%; justify-content: flex-start; gap: 12px; text-align: left; }
  .line:first-child { border-radius: 11px 11px 0 0; }
  .line:last-child { border-radius: 0 0 11px 11px; }
  .line:hover { background: var(--raised); }
  .line span { flex: 1; }
  .line :global(svg) { color: var(--muted); }
  .legal { margin-top: 26px; font-size: 12px; text-align: center; }
</style>
