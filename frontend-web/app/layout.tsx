'use client';

import { useAuthStore } from '../lib/auth-store';
import { useRouter, usePathname } from 'next/navigation';
import { useEffect } from 'react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import Link from 'next/link';

const queryClient = new QueryClient();

export default function ProtectedLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  const { isAuthenticated, isLoading, initialize } = useAuthStore();
  const router = useRouter();
  const pathname = usePathname();

  useEffect(() => {
    initialize();
  }, [initialize]);

  useEffect(() => {
    if (!isLoading && !isAuthenticated && pathname !== '/login') {
      router.push('/login');
    }
  }, [isLoading, isAuthenticated, pathname, router]);

  if (isLoading) {
    return (
      <div className="flex min-h-screen items-center justify-center">
        <p>Loading...</p>
      </div>
    );
  }

  // Allow login page to render without auth
  if (pathname === '/login') {
    return <>{children}</>;
  }

  if (!isAuthenticated) {
    return null;
  }

  return (
    <QueryClientProvider client={queryClient}>
    <div className="min-h-screen bg-gray-50">
      <nav className="border-b bg-white px-4 py-3 shadow-sm">
        <div className="mx-auto flex max-w-4xl items-center justify-between">
          <div className="flex items-center gap-6">
            <h1 className="text-xl font-bold text-gray-900">Pomodoro Tracker</h1>
            <div className="flex gap-4">
              <Link href="/" className={`text-sm font-medium ${pathname === '/' ? 'text-blue-600' : 'text-gray-500 hover:text-gray-700'}`}>
                Timer
              </Link>
              <Link href="/history" className={`text-sm font-medium ${pathname === '/history' ? 'text-blue-600' : 'text-gray-500 hover:text-gray-700'}`}>
                History
              </Link>
              <Link href="/calendar" className={`text-sm font-medium ${pathname === '/calendar' ? 'text-blue-600' : 'text-gray-500 hover:text-gray-700'}`}>
                Calendar
              </Link>
              <Link href="/stats" className={`text-sm font-medium ${pathname === '/stats' ? 'text-blue-600' : 'text-gray-500 hover:text-gray-700'}`}>
                Stats
              </Link>
            </div>
          </div>
          <UserMenu />
        </div>
      </nav>
      <main className="mx-auto max-w-4xl p-4">{children}</main>
    </div>
    </QueryClientProvider>
  );
}

function UserMenu() {
  const { user, logout } = useAuthStore();
  const router = useRouter();

  const handleLogout = () => {
    logout();
    router.push('/login');
  };

  return (
    <div className="flex items-center gap-3">
      <span className="text-sm text-gray-600">
        {user?.name || user?.email}
      </span>
      <button
        onClick={handleLogout}
        className="rounded border border-gray-300 px-3 py-1 text-sm text-gray-600 hover:bg-gray-50"
      >
        Logout
      </button>
    </div>
  );
}
