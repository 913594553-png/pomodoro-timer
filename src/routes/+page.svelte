<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import {
    timeRemaining,
    timerStatus,
    currentMode,
    completedSessions,
    formattedTime,
    modeLabel,
    getDurationForMode,
    getNextMode,
    type TimerMode
  } from '$lib/timer';

  let unlistenTick: (() => void) | null = null;
  let unlistenComplete: (() => void) | null = null;
  let unlistenModeChanged: (() => void) | null = null;
  let unlistenSessionCompleted: (() => void) | null = null;

  let sessions = 0;

  onMount(async () => {
    unlistenTick = await listen<number>('tick', (event) => {
      timeRemaining.set(event.payload);
    });

    unlistenComplete = await listen<string>('timer-complete', async (event) => {
      const mode = event.payload;
      let title = '';
      let body = '';

      if (mode === 'work') {
        title = '专注完成!';
        body = '休息一下吧';
      } else if (mode === 'shortBreak') {
        title = '短休息结束';
        body = '继续专注!';
      } else if (mode === 'longBreak') {
        title = '长休息结束';
        body = '开始新的番茄钟!';
      }

      timerStatus.set('idle');
      await invoke('show_notification', { title, body });
    });

    unlistenModeChanged = await listen<string>('mode-changed', (event) => {
      currentMode.set(event.payload as TimerMode);
    });

    unlistenSessionCompleted = await listen<number>('session-completed', (event) => {
      sessions = event.payload;
      completedSessions.set(sessions);
    });
  });

  onDestroy(() => {
    unlistenTick?.();
    unlistenComplete?.();
    unlistenModeChanged?.();
    unlistenSessionCompleted?.();
  });

  async function startTimer() {
    await invoke('start_timer');
    timerStatus.set('running');
  }

  async function pauseTimer() {
    await invoke('pause_timer');
    timerStatus.set('paused');
  }

  async function resetTimer() {
    await invoke('reset_timer');
    timerStatus.set('idle');
  }

  async function skipMode() {
    const next = getNextMode($currentMode, sessions);
    await invoke('skip_to_mode', { mode: next });
    timerStatus.set('idle');
  }

  function toggleTimer() {
    if ($timerStatus === 'running') {
      pauseTimer();
    } else {
      startTimer();
    }
  }
</script>

<main class="container">
  <div class="mode-indicator">{$modeLabel}</div>

  <div class="timer-circle" class:running={$timerStatus === 'running'}>
    <div class="timer-display">{$formattedTime}</div>
    <div class="timer-label">{$currentMode === 'work' ? '专注时间' : '休息时间'}</div>
  </div>

  <div class="controls">
    <button class="btn-reset" onclick={resetTimer} title="重置">⟲</button>
    <button class="btn-main" onclick={toggleTimer}>
      {$timerStatus === 'running' ? '⏸' : '▶'}
    </button>
    <button class="btn-skip" onclick={skipMode} title="跳过">⏭</button>
  </div>

  <div class="session-info">
    <span class="session-label">番茄</span>
    <span class="session-count">{sessions}</span>
  </div>

  <div class="mode-buttons">
    <button
      class="mode-btn"
      class:active={$currentMode === 'work'}
      onclick={() => invoke('skip_to_mode', { mode: 'work' })}
    >
      专注
    </button>
    <button
      class="mode-btn"
      class:active={$currentMode === 'shortBreak'}
      onclick={() => invoke('skip_to_mode', { mode: 'shortBreak' })}
    >
      短休息
    </button>
    <button
      class="mode-btn"
      class:active={$currentMode === 'longBreak'}
      onclick={() => invoke('skip_to_mode', { mode: 'longBreak' })}
    >
      长休息
    </button>
  </div>
</main>

<style>
  :global(*) {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
  }

  :global(body) {
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    background: #f5f5f7;
    min-height: 100vh;
  }

  .container {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 100vh;
    padding: 20px;
    gap: 24px;
  }

  .mode-indicator {
    font-size: 14px;
    color: #86868b;
    text-transform: uppercase;
    letter-spacing: 2px;
  }

  .timer-circle {
    width: 280px;
    height: 280px;
    border-radius: 50%;
    background: white;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    box-shadow: 0 4px 24px rgba(0, 0, 0, 0.08);
    transition: all 0.3s ease;
  }

  .timer-circle.running {
    box-shadow: 0 4px 32px rgba(255, 69, 58, 0.2);
  }

  .timer-display {
    font-size: 64px;
    font-weight: 200;
    color: #1d1d1f;
    letter-spacing: -2px;
  }

  .timer-label {
    font-size: 12px;
    color: #86868b;
    margin-top: 4px;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 20px;
  }

  .btn-main {
    width: 64px;
    height: 64px;
    border-radius: 50%;
    border: none;
    background: #ff3b30;
    color: white;
    font-size: 24px;
    cursor: pointer;
    transition: all 0.2s ease;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .btn-main:hover {
    transform: scale(1.05);
    background: #ff453a;
  }

  .btn-main:active {
    transform: scale(0.98);
  }

  .btn-reset, .btn-skip {
    width: 44px;
    height: 44px;
    border-radius: 50%;
    border: none;
    background: #e5e5ea;
    color: #86868b;
    font-size: 18px;
    cursor: pointer;
    transition: all 0.2s ease;
  }

  .btn-reset:hover, .btn-skip:hover {
    background: #d1d1d6;
    color: #1d1d1f;
  }

  .session-info {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }

  .session-label {
    font-size: 12px;
    color: #86868b;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .session-count {
    font-size: 32px;
    font-weight: 300;
    color: #1d1d1f;
  }

  .mode-buttons {
    display: flex;
    gap: 8px;
    background: #e5e5ea;
    padding: 4px;
    border-radius: 12px;
  }

  .mode-btn {
    padding: 8px 16px;
    border: none;
    background: transparent;
    color: #86868b;
    font-size: 13px;
    cursor: pointer;
    border-radius: 8px;
    transition: all 0.2s ease;
  }

  .mode-btn.active {
    background: white;
    color: #1d1d1f;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
  }

  .mode-btn:hover:not(.active) {
    color: #1d1d1f;
  }
</style>