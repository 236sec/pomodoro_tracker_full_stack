'use client';

import { useState, useEffect } from 'react';
import { apiFetch } from '../../lib/api';

interface Settings {
  work_duration_seconds: number;
  rest_duration_seconds: number;
  daily_goal: number | null;
}

export default function SettingsPage() {
  const [workMinutes, setWorkMinutes] = useState(25);
  const [restMinutes, setRestMinutes] = useState(5);
  const [dailyGoal, setDailyGoal] = useState('');
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState<{ type: 'success' | 'error'; text: string } | null>(null);
  const [loaded, setLoaded] = useState(false);

  useEffect(() => {
    apiFetch<Settings>('/settings')
      .then((s) => {
        setWorkMinutes(Math.round(s.work_duration_seconds / 60));
        setRestMinutes(Math.round(s.rest_duration_seconds / 60));
        setDailyGoal(s.daily_goal?.toString() || '');
        setLoaded(true);
      })
      .catch(() => setLoaded(true));
  }, []);

  const handleSave = async () => {
    setSaving(true);
    setMessage(null);

    try {
      await apiFetch('/settings', {
        method: 'PATCH',
        body: JSON.stringify({
          work_duration_seconds: workMinutes * 60,
          rest_duration_seconds: restMinutes * 60,
          daily_goal: dailyGoal ? parseInt(dailyGoal, 10) : null,
        }),
      });
      setMessage({ type: 'success', text: 'Settings saved!' });
    } catch (e) {
      setMessage({ type: 'error', text: e instanceof Error ? e.message : 'Failed to save' });
    } finally {
      setSaving(false);
    }
  };

  if (!loaded) {
    return (
      <div className="flex justify-center py-12">
        <p className="text-gray-500">Loading settings...</p>
      </div>
    );
  }

  return (
    <div className="mx-auto max-w-lg space-y-8 py-8">
      <h2 className="text-2xl font-bold text-gray-900">Settings</h2>

      <div className="space-y-6 rounded-lg bg-white p-6 shadow-sm">
        {/* Work Duration */}
        <div>
          <label className="block text-sm font-medium text-gray-700">
            Work duration (minutes)
          </label>
          <input
            type="number"
            min={1}
            max={120}
            value={workMinutes}
            onChange={(e) => setWorkMinutes(Math.max(1, parseInt(e.target.value) || 1))}
            className="mt-1 w-full rounded-lg border border-gray-300 px-3 py-2 shadow-sm focus:border-blue-500 focus:outline-none focus:ring-2 focus:ring-blue-200"
          />
        </div>

        {/* Rest Duration */}
        <div>
          <label className="block text-sm font-medium text-gray-700">
            Rest duration (minutes)
          </label>
          <input
            type="number"
            min={1}
            max={60}
            value={restMinutes}
            onChange={(e) => setRestMinutes(Math.max(1, parseInt(e.target.value) || 1))}
            className="mt-1 w-full rounded-lg border border-gray-300 px-3 py-2 shadow-sm focus:border-blue-500 focus:outline-none focus:ring-2 focus:ring-blue-200"
          />
        </div>

        {/* Daily Goal */}
        <div>
          <label className="block text-sm font-medium text-gray-700">
            Daily goal (pomodoros per day)
          </label>
          <input
            type="number"
            min={1}
            max={50}
            value={dailyGoal}
            onChange={(e) => setDailyGoal(e.target.value)}
            placeholder="e.g. 8"
            className="mt-1 w-full rounded-lg border border-gray-300 px-3 py-2 shadow-sm focus:border-blue-500 focus:outline-none focus:ring-2 focus:ring-blue-200"
          />
        </div>

        {message && (
          <div
            className={`rounded-lg p-3 text-sm ${
              message.type === 'success'
                ? 'bg-green-50 text-green-700'
                : 'bg-red-50 text-red-700'
            }`}
          >
            {message.text}
          </div>
        )}

        <button
          onClick={handleSave}
          disabled={saving}
          className="w-full rounded-lg bg-blue-600 px-4 py-2 font-semibold text-white shadow-sm transition-colors hover:bg-blue-700 disabled:opacity-50"
        >
          {saving ? 'Saving...' : 'Save Settings'}
        </button>
      </div>
    </div>
  );
}
