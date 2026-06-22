'use client';

import { useState, useRef, useCallback, useEffect } from 'react';
import { apiFetch } from '../lib/api';

// Default durations in seconds (fallback if settings not loaded)
const DEFAULT_WORK_SECONDS = 25 * 60; // 1500
const DEFAULT_REST_SECONDS = 5 * 60;  // 300

type Phase = 'idle' | 'focusing' | 'work_complete' | 'resting' | 'rest_complete';

interface Session {
  id: string;
  topic: string;
  status: string;
  work_duration_seconds: number;
  rest_duration_seconds: number;
}

export function useTimer() {
  const [phase, setPhase] = useState<Phase>('idle');
  const [secondsLeft, setSecondsLeft] = useState(DEFAULT_WORK_SECONDS);
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [topic, setTopic] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [workDuration, setWorkDuration] = useState(DEFAULT_WORK_SECONDS);
  const [restDuration, setRestDuration] = useState(DEFAULT_REST_SECONDS);
  const intervalRef = useRef<ReturnType<typeof setInterval> | null>(null);

  // Fetch settings on mount
  useEffect(() => {
    apiFetch<{ work_duration_seconds: number; rest_duration_seconds: number }>('/settings')
      .then((s) => {
        setWorkDuration(s.work_duration_seconds);
        setRestDuration(s.rest_duration_seconds);
        setSecondsLeft(s.work_duration_seconds);
      })
      .catch(() => {});
  }, []);

  const clearTimer = useCallback(() => {
    if (intervalRef.current) {
      clearInterval(intervalRef.current);
      intervalRef.current = null;
    }
  }, []);

  const startCountdown = useCallback((duration: number, onComplete: () => void) => {
    setSecondsLeft(duration);
    clearTimer();

    intervalRef.current = setInterval(() => {
      setSecondsLeft((prev) => {
        if (prev <= 1) {
          clearTimer();
          onComplete();
          return 0;
        }
        return prev - 1;
      });
    }, 1000);
  }, [clearTimer]);

  // Cleanup on unmount
  useEffect(() => {
    return () => clearTimer();
  }, [clearTimer]);

  const start = useCallback(async () => {
    if (!topic.trim()) return;
    setError(null);

    try {
      const session = await apiFetch<Session>('/sessions', {
        method: 'POST',
        body: JSON.stringify({ topic: topic.trim() }),
      });

      setSessionId(session.id);
      setPhase('focusing');

      startCountdown(session.work_duration_seconds, () => {
        setPhase('work_complete');
      });
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to start session');
    }
  }, [topic, startCountdown]);

  const completeWork = useCallback(async () => {
    if (!sessionId) return;
    setError(null);

    try {
      await apiFetch(`/sessions/${sessionId}`, {
        method: 'PATCH',
        body: JSON.stringify({ action: 'complete_work' }),
      });
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to complete work');
    }
  }, [sessionId]);

  const startRest = useCallback(async () => {
    if (!sessionId) return;
    setError(null);

    try {
      const session = await apiFetch<Session>(`/sessions/${sessionId}`, {
        method: 'PATCH',
        body: JSON.stringify({ action: 'start_rest' }),
      });

      setPhase('resting');
      startCountdown(session.rest_duration_seconds, () => {
        setPhase('rest_complete');
      });
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to start rest');
    }
  }, [sessionId, startCountdown]);

  const completeRest = useCallback(async () => {
    if (!sessionId) return;
    setError(null);

    try {
      await apiFetch(`/sessions/${sessionId}`, {
        method: 'PATCH',
        body: JSON.stringify({ action: 'complete_rest' }),
      });
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to complete rest');
    }
  }, [sessionId]);

  const abandon = useCallback(async () => {
    if (!sessionId) return;
    setError(null);
    clearTimer();

    try {
      await apiFetch(`/sessions/${sessionId}`, {
        method: 'PATCH',
        body: JSON.stringify({ action: 'abandon' }),
      });
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to abandon session');
    }

    resetState();
  }, [sessionId, clearTimer]);

  const resetState = useCallback(() => {
    setPhase('idle');
    setSecondsLeft(workDuration);
    setSessionId(null);
    setTopic('');
    setError(null);
    clearTimer();
  }, [clearTimer, workDuration]);

  const formatTime = (seconds: number): string => {
    const m = Math.floor(seconds / 60);
    const s = seconds % 60;
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  };

  return {
    phase,
    secondsLeft,
    topic,
    setTopic,
    sessionId,
    error,
    formatTime,
    start,
    completeWork,
    startRest,
    completeRest,
    abandon,
    resetState,
  };
}
