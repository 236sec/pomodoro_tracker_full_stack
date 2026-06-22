'use client';

import { useQuery } from '@tanstack/react-query';
import { apiFetch } from '../../lib/api';

interface DayCount {
  date: string;
  count: number;
}

interface MonthlyStats {
  total: number;
  avg_per_day: number;
}

interface TopicBreakdown {
  topic: string;
  hours: number;
  sessions: number;
}

interface StatsResponse {
  total_sessions: number;
  total_hours: number;
  avg_per_day: number;
  weekly: DayCount[];
  monthly: MonthlyStats;
  topic_breakdown: TopicBreakdown[];
}

interface StreakResponse {
  current: number;
  longest: number;
}

function dayLabel(dateStr: string): string {
  const d = new Date(dateStr + 'T00:00:00');
  return ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'][d.getDay()];
}

export default function StatsPage() {
  const { data: stats, isLoading: statsLoading } = useQuery<StatsResponse>({
    queryKey: ['stats'],
    queryFn: () => apiFetch<StatsResponse>('/stats'),
  });

  const { data: streak, isLoading: streakLoading } = useQuery<StreakResponse>({
    queryKey: ['streak'],
    queryFn: () => apiFetch<StreakResponse>('/stats/streak'),
  });

  if (statsLoading || streakLoading) {
    return (
      <div className="py-8 text-center text-gray-500">Loading statistics...</div>
    );
  }

  if (!stats) {
    return (
      <div className="py-8 text-center text-gray-500">No data available.</div>
    );
  }

  const weeklyMax = Math.max(...stats.weekly.map((d) => d.count), 1);

  return (
    <div className="mx-auto max-w-2xl space-y-8 py-8">
      {/* Streak Card */}
      {streak && (
        <div className="rounded-xl border bg-white p-6 shadow-sm">
          <h2 className="mb-4 text-lg font-semibold text-gray-900">Streak</h2>
          <div className="flex items-center justify-around">
            <div className="text-center">
              <div className="text-5xl font-bold text-orange-500">
                {streak.current}
              </div>
              <div className="mt-1 text-sm text-gray-500">Current</div>
            </div>
            <div className="h-12 w-px bg-gray-200" />
            <div className="text-center">
              <div className="text-5xl font-bold text-gray-900">
                {streak.longest}
              </div>
              <div className="mt-1 text-sm text-gray-500">Longest</div>
            </div>
          </div>
        </div>
      )}

      {/* Summary Cards */}
      <div className="grid grid-cols-3 gap-4">
        <div className="rounded-xl border bg-white p-4 text-center shadow-sm">
          <div className="text-3xl font-bold text-blue-600">
            {stats.total_sessions}
          </div>
          <div className="mt-1 text-xs text-gray-500">Total Sessions</div>
        </div>
        <div className="rounded-xl border bg-white p-4 text-center shadow-sm">
          <div className="text-3xl font-bold text-green-600">
            {stats.total_hours}
          </div>
          <div className="mt-1 text-xs text-gray-500">Total Hours</div>
        </div>
        <div className="rounded-xl border bg-white p-4 text-center shadow-sm">
          <div className="text-3xl font-bold text-purple-600">
            {stats.avg_per_day}
          </div>
          <div className="mt-1 text-xs text-gray-500">Avg / Day</div>
        </div>
      </div>

      {/* Weekly Bar Chart */}
      <div className="rounded-xl border bg-white p-6 shadow-sm">
        <h2 className="mb-4 text-lg font-semibold text-gray-900">
          This Week
        </h2>
        <div className="flex items-end justify-between gap-1" style={{ height: '160px' }}>
          {stats.weekly.map((day) => (
            <div
              key={day.date}
              className="flex flex-1 flex-col items-center justify-end"
            >
              <div
                className="w-full max-w-[40px] rounded-t bg-blue-500 transition-all"
                style={{
                  height: `${(day.count / weeklyMax) * 140}px`,
                  minHeight: day.count > 0 ? '4px' : '0px',
                }}
              />
              <div className="mt-2 text-xs text-gray-500">
                {dayLabel(day.date)}
              </div>
              <div className="text-xs font-medium text-gray-700">
                {day.count}
              </div>
            </div>
          ))}
        </div>
        <div className="mt-4 text-center text-sm text-gray-500">
          Monthly: {stats.monthly.total} sessions ({stats.monthly.avg_per_day}/day)
        </div>
      </div>

      {/* Topic Breakdown */}
      <div className="rounded-xl border bg-white p-6 shadow-sm">
        <h2 className="mb-4 text-lg font-semibold text-gray-900">
          Topic Breakdown
        </h2>
        {stats.topic_breakdown.length === 0 ? (
          <p className="py-4 text-center text-sm text-gray-500">
            Complete some pomodoros to see topic stats.
          </p>
        ) : (
          <div className="space-y-3">
            {stats.topic_breakdown.map((tb) => (
              <div
                key={tb.topic}
                className="flex items-center justify-between rounded-lg border border-gray-100 bg-gray-50 p-3"
              >
                <div className="flex-1">
                  <div className="font-medium text-gray-900">{tb.topic}</div>
                  <div className="text-sm text-gray-500">
                    {tb.sessions} session{tb.sessions !== 1 ? 's' : ''}
                  </div>
                </div>
                <div className="text-right">
                  <div className="text-lg font-semibold text-gray-900">
                    {tb.hours}h
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
