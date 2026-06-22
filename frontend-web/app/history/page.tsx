'use client';

import { useState, useEffect } from 'react';
import { apiFetch } from '../../lib/api';

interface SessionHistoryItem {
  id: string;
  topic: string;
  status: string;
  work_duration_seconds: number;
  started_at: string;
  work_ended_at: string | null;
}

interface SessionListResponse {
  sessions: SessionHistoryItem[];
  total: number;
  page: number;
  per_page: number;
}

function formatDate(iso: string): string {
  const d = new Date(iso);
  return d.toLocaleDateString('en-US', {
    month: 'short',
    day: 'numeric',
    year: d.getFullYear() !== new Date().getFullYear() ? 'numeric' : undefined,
  });
}

function formatDuration(seconds: number): string {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = seconds % 60;
  if (h > 0) return `${h}h ${m}m ${s}s`;
  if (m > 0) return `${m}m ${s}s`;
  return `${s}s`;
}

function StatusBadge({ status }: { status: string }) {
  const isCompleted = status === 'rest_completed' || status === 'work_completed';
  const isAbandoned = status === 'abandoned';
  return (
    <span
      className={`inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium ${
        isCompleted
          ? 'bg-green-100 text-green-700'
          : isAbandoned
          ? 'bg-red-100 text-red-700'
          : 'bg-yellow-100 text-yellow-700'
      }`}
    >
      {isCompleted ? '✓ Completed' : isAbandoned ? '✗ Abandoned' : '○ In progress'}
    </span>
  );
}

export default function HistoryPage() {
  const [data, setData] = useState<SessionListResponse | null>(null);
  const [page, setPage] = useState(1);
  const [loading, setLoading] = useState(false);
  const perPage = 20;

  const fetchPage = async (p: number) => {
    setLoading(true);
    try {
      const res = await apiFetch<SessionListResponse>(
        `/sessions?page=${p}&per_page=${perPage}`
      );
      setData(res);
      setPage(p);
    } catch {
      // Error state handled below
    }
    setLoading(false);
  };

  useEffect(() => {
    fetchPage(1);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const totalPages = data ? Math.ceil(data.total / perPage) : 0;

  return (
    <div className="mx-auto max-w-2xl space-y-6 py-8">
      <h2 className="text-2xl font-bold text-gray-900">Session History</h2>

      {data && data.sessions.length === 0 && (
        <div className="rounded-lg bg-gray-50 py-12 text-center">
          <p className="text-gray-500">No sessions yet</p>
          <p className="mt-1 text-sm text-gray-400">
            Start a pomodoro to see your history here
          </p>
        </div>
      )}

      {data && data.sessions.length > 0 && (
        <>
          <div className="overflow-hidden rounded-lg border border-gray-200">
            <table className="w-full">
              <thead>
                <tr className="border-b bg-gray-50">
                  <th className="px-4 py-3 text-left text-xs font-medium uppercase tracking-wider text-gray-500">
                    Topic
                  </th>
                  <th className="px-4 py-3 text-left text-xs font-medium uppercase tracking-wider text-gray-500">
                    Date
                  </th>
                  <th className="px-4 py-3 text-left text-xs font-medium uppercase tracking-wider text-gray-500">
                    Duration
                  </th>
                  <th className="px-4 py-3 text-left text-xs font-medium uppercase tracking-wider text-gray-500">
                    Status
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y divide-gray-100">
                {data.sessions.map((s) => (
                  <tr key={s.id} className="hover:bg-gray-50">
                    <td className="px-4 py-3 text-sm font-medium text-gray-900">
                      {s.topic}
                    </td>
                    <td className="px-4 py-3 text-sm text-gray-500">
                      {formatDate(s.started_at)}
                    </td>
                    <td className="px-4 py-3 text-sm text-gray-500">
                      {formatDuration(s.work_duration_seconds)}
                    </td>
                    <td className="px-4 py-3">
                      <StatusBadge status={s.status} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {/* Pagination */}
          <div className="flex items-center justify-between">
            <p className="text-sm text-gray-500">
              Page {page} of {totalPages} ({data.total} sessions)
            </p>
            <div className="flex gap-2">
              <button
                onClick={() => fetchPage(page - 1)}
                disabled={page <= 1 || loading}
                className="rounded border border-gray-300 px-3 py-1 text-sm text-gray-600 transition-colors hover:bg-gray-50 disabled:cursor-not-allowed disabled:opacity-50"
              >
                Previous
              </button>
              <button
                onClick={() => fetchPage(page + 1)}
                disabled={page >= totalPages || loading}
                className="rounded border border-gray-300 px-3 py-1 text-sm text-gray-600 transition-colors hover:bg-gray-50 disabled:cursor-not-allowed disabled:opacity-50"
              >
                Next
              </button>
            </div>
          </div>
        </>
      )}

      {loading && (
        <div className="text-center text-sm text-gray-400">Loading...</div>
      )}
    </div>
  );
}
