'use client';

import { create } from 'zustand';
import { apiFetch } from './api';

export interface User {
  id: string;
  email: string;
  name: string;
}

interface AuthState {
  token: string | null;
  user: User | null;
  isLoading: boolean;
  isAuthenticated: boolean;
  login: (token: string) => Promise<void>;
  logout: () => void;
  fetchMe: () => Promise<void>;
  initialize: () => Promise<void>;
}

export const useAuthStore = create<AuthState>((set, get) => ({
  token: null,
  user: null,
  isLoading: true,
  isAuthenticated: false,

  login: async (token: string) => {
    localStorage.setItem('token', token);
    set({ token, isAuthenticated: true });
    await get().fetchMe();
  },

  logout: () => {
    localStorage.removeItem('token');
    set({ token: null, user: null, isAuthenticated: false });
  },

  fetchMe: async () => {
    try {
      const user = await apiFetch<User>('/auth/me');
      set({ user, isLoading: false, isAuthenticated: true });
    } catch {
      localStorage.removeItem('token');
      set({ token: null, user: null, isLoading: false, isAuthenticated: false });
    }
  },

  initialize: async () => {
    const token = localStorage.getItem('token');
    if (token) {
      set({ token });
      await get().fetchMe();
    } else {
      set({ isLoading: false, isAuthenticated: false });
    }
  },
}));
