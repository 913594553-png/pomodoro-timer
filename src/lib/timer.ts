import { writable, derived } from 'svelte/store';

export type TimerMode = 'work' | 'shortBreak' | 'longBreak';
export type TimerStatus = 'idle' | 'running' | 'paused';

export const DURATION_WORK = 25 * 60;
export const DURATION_SHORT_BREAK = 5 * 60;
export const DURATION_LONG_BREAK = 15 * 60;
export const SESSIONS_BEFORE_LONG_BREAK = 4;

export const timeRemaining = writable(DURATION_WORK);
export const timerStatus = writable<TimerStatus>('idle');
export const currentMode = writable<TimerMode>('work');
export const completedSessions = writable(0);

export const formattedTime = derived(timeRemaining, ($time) => {
  const minutes = Math.floor($time / 60);
  const seconds = $time % 60;
  return `${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`;
});

export const modeLabel = derived(currentMode, ($mode) => {
  switch ($mode) {
    case 'work':
      return '专注';
    case 'shortBreak':
      return '短休息';
    case 'longBreak':
      return '长休息';
  }
});

export function getDurationForMode(mode: TimerMode): number {
  switch (mode) {
    case 'work':
      return DURATION_WORK;
    case 'shortBreak':
      return DURATION_SHORT_BREAK;
    case 'longBreak':
      return DURATION_LONG_BREAK;
  }
}

export function getNextMode(current: TimerMode, sessions: number): TimerMode {
  if (current === 'work') {
    return sessions > 0 && sessions % SESSIONS_BEFORE_LONG_BREAK === 0
      ? 'longBreak'
      : 'shortBreak';
  }
  return 'work';
}