'use client';

import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { apiFetch } from '../../lib/api';

interface CalendarDay {
  date: string;
  count: number;
  topics: string[];
}

interface CalendarResponse {
  days: CalendarDay[];
}

function getDaysInMonth(year: number, month: number): number {
  return new Date(year, month, 0).getDate();
}

function getFirstDayOfWeek(year: number, month: number): number {
  // 0 = Sunday, 1 = Monday, ..., 6 = Saturday
  return new Date(year, month - 1, 1).getDay();
}

function formatMonthYear(year: number, month: number): string {
  const date = new Date(year, month - 1, 1);
  return date.toLocaleDateString('en-US', { month: 'long', year: 'numeric' });
}

const DAY_NAMES = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];

export default function CalendarPage() {
  const now = new Date();
  const [year, setYear] = useState(now.getFullYear());
  const [month, setMonth] = useState(now.getMonth() + 1);
  const [selectedDay, setSelectedDay] = useState<CalendarDay | null>(null);

  const { data, isLoading, error } = useQuery<CalendarResponse>({
    queryKey: ['calendar', year, month],
    queryFn: () => apiFetch<CalendarResponse>(`/calendar?year=${year}&month=${month}`),
  });

  const todayStr = now.toISOString().split('T')[0];

  const daysInMonth = getDaysInMonth(year, month);
  const firstDayOfWeek = getFirstDayOfWeek(year, month);
  const prevMonthDays = getDaysInMonth(year, month - 1 || 12);

  // Build a map of date -> CalendarDay for O(1) lookup
  const dayMap = new Map<string, CalendarDay>();
  data?.days?.forEach((d) => dayMap.set(d.date, d));

  function goToPrevMonth() {
    if (month === 1) {
      setYear(year - 1);
      setMonth(12);
    } else {
      setMonth(month - 1);
    }
    setSelectedDay(null);
  }

  function goToNextMonth() {
    if (month === 12) {
      setYear(year + 1);
      setMonth(1);
    } else {
      setMonth(month + 1);
    }
    setSelectedDay(null);
  }

  // Generate calendar grid cells
  const cells: Array<{
    date: string;
    day: number;
    isCurrentMonth: boolean;
    isToday: boolean;
    count: number;
    topics: string[];
  }> = [];

  // Previous month days
  for (let i = firstDayOfWeek - 1; i >= 0; i--) {
    const day = prevMonthDays - i;
    const m = month === 1 ? 12 : month - 1;
    const y = month === 1 ? year - 1 : year;
    const dateStr = `${y}-${String(m).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
    cells.push({ date: dateStr, day, isCurrentMonth: false, isToday: false, count: 0, topics: [] });
  }

  // Current month days
  for (let day = 1; day <= daysInMonth; day++) {
    const dateStr = `${year}-${String(month).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
    const info = dayMap.get(dateStr);
    cells.push({
      date: dateStr,
      day,
      isCurrentMonth: true,
      isToday: dateStr === todayStr,
      count: info?.count ?? 0,
      topics: info?.topics ?? [],
    });
  }

  // Next month days
  const remainingCells = 42 - cells.length; // 6 rows × 7 cols
  for (let day = 1; day <= remainingCells; day++) {
    const m = month === 12 ? 1 : month + 1;
    const y = month === 12 ? year + 1 : year;
    const dateStr = `${y}-${String(m).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
    cells.push({ date: dateStr, day, isCurrentMonth: false, isToday: false, count: 0, topics: [] });
  }

  return (
    <div className="mx-auto max-w-2xl space-y-6 py-8">
      {/* Month Navigation */}
      <div className="flex items-center justify-between">
        <button
          onClick={goToPrevMonth}
          className="rounded-lg border border-gray-300 px-4 py-2 text-sm font-medium text-gray-700 hover:bg-gray-50 transition-colors"
        >
          ← Prev
        </button>
        <h2 className="text-xl font-semibold text-gray-900">
          {formatMonthYear(year, month)}
        </h2>
        <button
          onClick={goToNextMonth}
          className="rounded-lg border border-gray-300 px-4 py-2 text-sm font-medium text-gray-700 hover:bg-gray-50 transition-colors"
        >
          Next →
        </button>
      </div>

      {/* Calendar Grid */}
      {isLoading ? (
        <div className="text-center text-gray-500 py-12">Loading...</div>
      ) : error ? (
        <div className="rounded-lg bg-red-50 p-4 text-center text-sm text-red-700">
          Failed to load calendar
        </div>
      ) : (
        <>
          {/* Day headers */}
          <div className="grid grid-cols-7 gap-px rounded-lg border border-gray-200 bg-gray-200">
            {DAY_NAMES.map((name) => (
              <div
                key={name}
                className="bg-gray-50 p-2 text-center text-xs font-semibold uppercase text-gray-500"
              >
                {name}
              </div>
            ))}

            {/* Day cells */}
            {cells.map((cell) => (
              <button
                key={cell.date}
                onClick={() => {
                  if (cell.count > 0) {
                    const info = dayMap.get(cell.date);
                    setSelectedDay(info ?? null);
                  }
                }}
                className={`relative flex flex-col items-center bg-white p-2 transition-colors ${
                  cell.isToday ? 'ring-2 ring-blue-500 ring-inset' : ''
                } ${cell.count > 0 ? 'cursor-pointer hover:bg-blue-50' : 'cursor-default'}`}
              >
                <span
                  className={`text-sm ${
                    cell.isCurrentMonth ? 'text-gray-900 font-medium' : 'text-gray-300'
                  }`}
                >
                  {cell.day}
                </span>
                {cell.count > 0 && (
                  <span className="mt-1 text-xs font-bold text-blue-600">
                    {cell.count}
                  </span>
                )}
              </button>
            ))}
          </div>
        </>
      )}

      {/* Day Detail Popover */}
      {selectedDay && (
        <div className="fixed inset-0 z-10 flex items-center justify-center bg-black/30" onClick={() => setSelectedDay(null)}>
          <div
            className="w-80 rounded-lg bg-white p-6 shadow-xl"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between mb-4">
              <h3 className="text-lg font-semibold text-gray-900">
                {selectedDay.date}
              </h3>
              <button
                onClick={() => setSelectedDay(null)}
                className="text-gray-400 hover:text-gray-600 text-xl leading-none"
              >
                ×
              </button>
            </div>
            <p className="text-sm text-gray-600 mb-4">
              {selectedDay.count} pomodoro{selectedDay.count !== 1 ? 's' : ''} completed
            </p>
            {selectedDay.topics.length > 0 && (
              <div>
                <h4 className="text-xs font-semibold uppercase text-gray-500 mb-2">Topics</h4>
                <ul className="space-y-1">
                  {selectedDay.topics.map((topic) => (
                    <li key={topic} className="text-sm text-gray-700">
                      • {topic}
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
