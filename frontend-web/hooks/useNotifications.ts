'use client';

import { useEffect, useRef, useCallback } from 'react';

type Phase = 'idle' | 'focusing' | 'work_complete' | 'resting' | 'rest_complete';

let notificationPermission: NotificationPermission | null = null;

function playBell(pattern: 'work' | 'rest') {
  try {
    const ctx = new AudioContext();

    if (pattern === 'work') {
      // Ascending two-tone chime for work complete
      [660, 880].forEach((freq, i) => {
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.type = 'sine';
        osc.frequency.value = freq;
        gain.gain.setValueAtTime(0.3, ctx.currentTime + i * 0.15);
        gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + i * 0.15 + 0.25);
        osc.start(ctx.currentTime + i * 0.15);
        osc.stop(ctx.currentTime + i * 0.15 + 0.25);
      });
    } else {
      // Single tone for rest complete
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.type = 'sine';
      osc.frequency.value = 520;
      gain.gain.setValueAtTime(0.3, ctx.currentTime);
      gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.3);
      osc.start();
      osc.stop(ctx.currentTime + 0.3);
    }

    // Clean up context after sounds finish
    setTimeout(() => ctx.close(), 600);
  } catch {
    // Web Audio API not available — silent fallback
  }
}

function sendNotification(title: string, body: string) {
  try {
    if (notificationPermission === 'granted') {
      new Notification(title, { body, icon: '/favicon.ico' });
    }
  } catch {
    // Notifications not supported — silent fallback
  }
}

async function requestPermission() {
  if (notificationPermission !== null) return;
  try {
    notificationPermission = await Notification.requestPermission();
  } catch {
    notificationPermission = 'denied';
  }
}

export function useNotifications(phase: Phase) {
  const prevPhase = useRef<Phase>(phase);

  const notify = useCallback((type: 'work' | 'rest') => {
    playBell(type);
    if (type === 'work') {
      sendNotification('Pomodoro Tracker', 'Work complete! Time for a 5-minute rest.');
    } else {
      sendNotification('Pomodoro Tracker', 'Rest complete! Ready for another pomodoro?');
    }
  }, []);

  useEffect(() => {
    const prev = prevPhase.current;
    prevPhase.current = phase;

    // Only fire on actual transitions (not on mount)
    if (prev === 'focusing' && phase === 'work_complete') {
      notify('work');
    } else if (prev === 'resting' && phase === 'rest_complete') {
      notify('rest');
    }
  }, [phase, notify]);

  return { requestPermission };
}
