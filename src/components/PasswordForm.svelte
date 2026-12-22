<script lang="ts">
  import { ArrowRight } from '@lucide/svelte';
  import { actions, t, view } from '../lib/app.svelte';
  import { complaint, type TextKey } from '../lib/logic';
  import Mark from './Mark.svelte';

  interface Props {
    title: string;
    hint: string;
    submit: string;
    size: number;
    /** A message from outside, shown until the next try. */
    notice?: string;
  }
  const { title, hint, submit, size, notice = '' }: Props = $props();

  let password = $state('');
  let problem = $state<TextKey | null>(null);
  let shaking = $state(false);
  let waiting = $state(false);
  let field = $state<HTMLInputElement>()!;

  $effect(() => field.focus());

  async function onsubmit(event: SubmitEvent) {
    event.preventDefault();
    if (waiting) return;
    waiting = true;
    shaking = false;
    const typed = password;
    password = '';
    problem = complaint(await actions.unlock(typed));
    waiting = false;
    shaking = problem !== null;
    field.focus();
  }
</script>

<!-- The page has one thing to type in, so any click gives it the keyboard. -->
<svelte:window onfocus={() => field.focus()} onclick={() => field.focus()} />

<form class={{ large: view === 'lock' }} {onsubmit}>
  <Mark {size} {shaking} />
  <h1>{title}</h1>
  <p class="muted">{hint}</p>
  <div class={['entry', { wrong: problem }]}>
    <input
      type="password"
      aria-label={t('password')}
      placeholder={t('password')}
      autocomplete="off"
      aria-invalid={problem !== null}
      aria-describedby="message"
      bind:value={password}
      bind:this={field}
    />
    <button aria-label={submit} title={submit}><ArrowRight size={16} strokeWidth={2.5} /></button>
  </div>
  <p id="message" class="message" role="alert">{problem ? t(problem) : notice}</p>
</form>

<style>
  form { display: flex; flex-direction: column; align-items: center; text-align: center; }
  h1 { margin-top: 22px; font-size: 16px; font-weight: 650; letter-spacing: -0.01em; }
  p { max-width: 270px; margin-top: 4px; }
  .entry { display: flex; align-items: center; width: 240px; height: 38px; margin-top: 20px; padding: 0 5px 0 14px; border: 1px solid var(--line); border-radius: 19px; background: var(--panel); }
  .entry:focus-within { border-color: var(--accent); box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 22%, transparent); }
  .entry.wrong { border-color: var(--danger); }
  input { flex: 1; border: 0; outline: 0; background: none; -webkit-user-select: text; user-select: text; }
  input::placeholder { color: var(--muted); opacity: 1; }
  button { display: grid; place-items: center; flex: none; width: 28px; height: 28px; border-radius: 50%; background: var(--accent); color: var(--on-accent); }
  button:hover { filter: brightness(1.07); }
  .message { min-height: 38px; margin-top: 12px; color: var(--danger); font-weight: 500; }

  .large h1 { margin-top: 34px; font-size: 24px; }
  .large p { max-width: 420px; font-size: 14px; }
  .large .entry { width: 300px; height: 46px; margin-top: 28px; padding: 0 7px 0 18px; border-radius: 23px; font-size: 15px; }
  .large button { width: 32px; height: 32px; }
</style>
