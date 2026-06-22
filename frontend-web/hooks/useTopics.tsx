'use client';

import { useState, useEffect, useRef } from 'react';
import { apiFetch } from '../lib/api';

interface TopicsResponse {
  topics: string[];
}

export function useTopics() {
  const [topics, setTopics] = useState<string[]>([]);
  const [fetched, setFetched] = useState(false);

  useEffect(() => {
    if (fetched) return;
    apiFetch<TopicsResponse>('/topics')
      .then((data) => {
        setTopics(data.topics);
        setFetched(true);
      })
      .catch(() => {
        setFetched(true);
      });
  }, [fetched]);

  return { topics };
}

interface TopicAutocompleteProps {
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
  className?: string;
  autoFocus?: boolean;
}

export function TopicAutocomplete({
  value,
  onChange,
  placeholder,
  className,
  autoFocus,
}: TopicAutocompleteProps) {
  const { topics } = useTopics();
  const [showDropdown, setShowDropdown] = useState(false);
  const [highlightIndex, setHighlightIndex] = useState(-1);
  const wrapperRef = useRef<HTMLDivElement>(null);

  const filtered = topics
    .filter((t) => t.toLowerCase().startsWith(value.toLowerCase()) && t !== value)
    .slice(0, 5);

  useEffect(() => {
    function handleClickOutside(event: MouseEvent) {
      if (wrapperRef.current && !wrapperRef.current.contains(event.target as Node)) {
        setShowDropdown(false);
      }
    }
    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, []);

  return (
    <div ref={wrapperRef} className="relative">
      <input
        type="text"
        value={value}
        onChange={(e) => {
          onChange(e.target.value);
          setShowDropdown(true);
          setHighlightIndex(-1);
        }}
        onFocus={() => setShowDropdown(true)}
        onKeyDown={(e) => {
          if (e.key === 'ArrowDown') {
            e.preventDefault();
            setHighlightIndex((prev) => Math.min(prev + 1, filtered.length - 1));
          } else if (e.key === 'ArrowUp') {
            e.preventDefault();
            setHighlightIndex((prev) => Math.max(prev - 1, -1));
          } else if (e.key === 'Enter' && highlightIndex >= 0) {
            e.preventDefault();
            onChange(filtered[highlightIndex]);
            setShowDropdown(false);
            setHighlightIndex(-1);
          } else if (e.key === 'Escape') {
            setShowDropdown(false);
            setHighlightIndex(-1);
          }
        }}
        placeholder={placeholder}
        className={className}
        autoFocus={autoFocus}
      />
      {showDropdown && filtered.length > 0 && (
        <ul className="absolute z-10 mt-1 w-full rounded-lg border border-gray-200 bg-white shadow-lg">
          {filtered.map((topic, i) => (
            <li
              key={topic}
              onMouseDown={(e) => {
                e.preventDefault();
                onChange(topic);
                setShowDropdown(false);
              }}
              onMouseEnter={() => setHighlightIndex(i)}
              className={`cursor-pointer px-4 py-2 text-sm transition-colors ${
                i === highlightIndex
                  ? 'bg-blue-50 text-blue-700'
                  : 'text-gray-700 hover:bg-gray-50'
              }`}
            >
              {topic}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
