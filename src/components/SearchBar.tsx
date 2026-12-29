import { useEffect, useRef } from 'react';
import { ChevronDown, ChevronUp, X } from 'lucide-react';

interface SearchBarProps {
  query: string;
  caseSensitive: boolean;
  status: string;
  onQueryChange: (q: string) => void;
  onCaseToggle: () => void;
  onNext: () => void;
  onPrevious: () => void;
  onClose: () => void;
}

export function SearchBar({
  query,
  caseSensitive,
  status,
  onQueryChange,
  onCaseToggle,
  onNext,
  onPrevious,
  onClose,
}: SearchBarProps) {
  const inputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    inputRef.current?.focus();
    inputRef.current?.select();
  }, []);

  return (
    <div className="search-bar">
      <input
        ref={inputRef}
        type="text"
        className="nt-input"
        placeholder="Search terminal output"
        value={query}
        onChange={(e) => onQueryChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Escape') {
            e.preventDefault();
            onClose();
          } else if (e.key === 'Enter') {
            e.preventDefault();
            if (e.shiftKey) onPrevious();
            else onNext();
          }
        }}
      />
      {status && <span className="search-status">{status}</span>}
      <button
        type="button"
        className={`flat ${caseSensitive ? 'active' : ''}`}
        title="Match case"
        onClick={onCaseToggle}
        style={{ fontFamily: 'monospace', fontSize: 11, fontWeight: 700 }}
      >
        Aa
      </button>
      <button
        type="button"
        className="flat"
        title="Previous match (Shift+Enter)"
        onClick={onPrevious}
      >
        <ChevronUp size={15} />
      </button>
      <button
        type="button"
        className="flat"
        title="Next match (Enter)"
        onClick={onNext}
      >
        <ChevronDown size={15} />
      </button>
      <button
        type="button"
        className="flat"
        title="Close search (Escape)"
        onClick={onClose}
      >
        <X size={14} />
      </button>
    </div>
  );
}
