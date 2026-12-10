import React from 'react';
import type { Modalidade } from '../lib/types';

interface VolanteProps {
  modalidade: Modalidade;
  selected: number[];
  maxSelectable: number;
  onToggle: (num: number) => void;
  disabled?: boolean;
}

export const Volante: React.FC<VolanteProps> = ({
  modalidade,
  selected,
  maxSelectable,
  onToggle,
  disabled = false,
}) => {
  const maxNumber = modalidade === 'mega-sena' ? 60 : 25;
  const selectedSet = new Set(selected);
  const atLimit = selected.length >= maxSelectable;

  const gridCols =
    modalidade === 'mega-sena'
      ? 'grid-cols-6 sm:grid-cols-10'
      : 'grid-cols-5';

  const activeClass =
    modalidade === 'mega-sena'
      ? 'bg-gradient-to-br from-emerald-400 to-emerald-600 text-slate-950 font-bold ring-2 ring-amber-300/80 shadow-lg shadow-emerald-500/30 scale-105'
      : 'bg-gradient-to-br from-fuchsia-400 to-purple-600 text-white font-bold ring-2 ring-fuchsia-300/80 shadow-lg shadow-purple-500/30 scale-105';

  return (
    <div className={`grid ${gridCols} gap-2`}>
      {Array.from({ length: maxNumber }, (_, idx) => {
        const num = idx + 1;
        const isSelected = selectedSet.has(num);
        const isDisabled = disabled || (!isSelected && atLimit);

        return (
          <button
            key={num}
            type="button"
            aria-pressed={isSelected}
            disabled={isDisabled}
            onClick={() => onToggle(num)}
            className={`h-10 rounded-full text-sm transition-all duration-150 focus:outline-none focus:ring-2 focus:ring-amber-400 ${
              isSelected
                ? activeClass
                : isDisabled
                  ? 'bg-slate-900/40 text-slate-600 border border-slate-800/60 cursor-not-allowed'
                  : 'bg-slate-900/80 text-slate-200 border border-slate-700/80 hover:border-slate-500 hover:bg-slate-800 cursor-pointer'
            }`}
          >
            {String(num).padStart(2, '0')}
          </button>
        );
      })}
    </div>
  );
};
