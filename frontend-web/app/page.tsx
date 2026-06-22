'use client';

import { useState, useEffect } from 'react';
import { useTimer } from '../hooks/useTimer';
import { TopicAutocomplete } from '../hooks/useTopics';
import { apiFetch } from '../lib/api';

interface CalendarDay {
  date: string;
  count: number;
}

interface Settings {
  daily_goal: number | null;
}
import { useNotifications } from '../hooks/useNotifications';

export default function DashboardPage() {
  const {
    phase,
    secondsLeft,
    topic,
    setTopic,
    error,
    formatTime,
    start,
    completeWork,
    startRest,
    completeRest,
    abandon,
    resetState,
  } = useTimer();

  const { requestPermission } = useNotifications(phase);

  const canStart = topic.trim().length > 0 && phase === 'idle';
  const [todayCount, setTodayCount] = useState<number | null>(null);
  const [dailyGoal, setDailyGoal] = useState<number | null>(null);

  useEffect(() => {
    const now = new Date();
    const year = now.getFullYear();
    const month = now.getMonth() + 1;
    const todayStr = now.toISOString().slice(0, 10);

    apiFetch<CalendarDay[]>(`/calendar?year=${year}&month=${month}`)
      .then((days) => {
        const today = days.find((d) => d.date === todayStr);
        setTodayCount(today?.count ?? 0);
      })
      .catch(() => {});

    apiFetch<Settings>('/settings')
      .then((s) => setDailyGoal(s.daily_goal))
      .catch(() => {});
  }, [phase]);

  const handleStart = async () => {
    await requestPermission();
    start();
  };

  return (
    <div className="mx-auto max-w-2xl space-y-8 py-8">
      {/* Topic Input */}
      {phase === 'idle' && (
        <div className="space-y-4">
          <label className="block text-sm font-medium text-gray-700">
            What are you learning?
          </label>
          <TopicAutocomplete
            value={topic}
            onChange={(v) => {
              setTopic(v);
              // Enter in the autocomplete can trigger start
            }}
            placeholder="e.g. Rust async, React hooks, Linear algebra..."
            className="w-full rounded-lg border border-gray-300 px-4 py-3 text-lg shadow-sm focus:border-blue-500 focus:outline-none focus:ring-2 focus:ring-blue-200"
            autoFocus
          />
        </div>
      )}

      {/* Timer Display */}
      {(phase === 'focusing' || phase === 'resting') && (
        <div className="flex flex-col items-center space-y-6">
          <div className="text-sm font-medium uppercase tracking-wide text-gray-500">
            {phase === 'focusing' ? 'Focus' : 'Rest'} &middot; {topic}
          </div>
          <div className="text-8xl font-mono font-bold tabular-nums text-gray-900">
            {formatTime(secondsLeft)}
          </div>
        </div>
      )}

      {/* Work Complete */}
      {phase === 'work_complete' && (
        <div className="flex flex-col items-center space-y-6">
          <div className="text-2xl font-semibold text-green-600">
            Work complete!
          </div>
          <div className="text-gray-500">Topic: {topic}</div>
        </div>
      )}

      {/* Rest Complete */}
      {phase === 'rest_complete' && (
        <div className="flex flex-col items-center space-y-6">
          <div className="text-2xl font-semibold text-blue-600">
            Rest complete!
          </div>
          <div className="text-gray-500">Ready for another pomodoro?</div>
        </div>
      )}

      {/* Buttons */}
      <div className="flex flex-col items-center gap-3">
        {phase === 'idle' && (
          <button
            onClick={handleStart}
            disabled={!canStart}
            className="rounded-lg bg-blue-600 px-8 py-3 text-lg font-semibold text-white shadow-sm transition-colors hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-50"
          >
            Start Pomodoro
          </button>
        )}

        {phase === 'work_complete' && (
          <button
            onClick={async () => {
              await completeWork();
              await startRest();
            }}
            className="rounded-lg bg-green-600 px-8 py-3 text-lg font-semibold text-white shadow-sm transition-colors hover:bg-green-700"
          >
            Start Rest (5:00)
          </button>
        )}

        {phase === 'rest_complete' && (
          <button
            onClick={async () => {
              await completeRest();
              resetState();
            }}
            className="rounded-lg bg-blue-600 px-8 py-3 text-lg font-semibold text-white shadow-sm transition-colors hover:bg-blue-700"
          >
            New Pomodoro
          </button>
        )}

        {(phase === 'focusing' || phase === 'resting' || phase === 'work_complete') && (
          <button
            onClick={abandon}
            className="rounded-lg border border-red-300 px-6 py-2 text-sm font-medium text-red-600 transition-colors hover:bg-red-50"
          >
            Abandon
          </button>
        )}
      </div>

      {/* Error */}
      {error && (
        <div className="rounded-lg bg-red-50 p-4 text-center text-sm text-red-700">
          {error}
        </div>
      )}
    </div>
  );
}
