import React, { useState } from 'react';
import { Bookmark, BookmarkCheck, Check, Copy } from 'lucide-react';
import type { Modalidade } from '../lib/types';

interface GameCardProps {
  index?: number;
  modalidade: Modalidade;
  numeros: number[];
  soma: number;
  pares: number;
  impares: number;
  isSaved?: boolean;
  onSave?: () => void;
  badge?: string;
}

export const GameCard: React.FC<GameCardProps> = ({
  index,
  modalidade,
  numeros,
  soma,
  pares,
  impares,
  isSaved = false,
  onSave,
  badge,
}) => {
  const [copied, setCopied] = useState(false);

  const ballStyle =
    modalidade === 'mega-sena'
      ? 'bg-gradient-to-br from-emerald-400 to-emerald-600 text-slate-950 ring-1 ring-amber-300/50'
      : 'bg-gradient-to-br from-fuchsia-400 to-purple-600 text-white ring-1 ring-fuchsia-300/40';

  const handleCopy = async () => {
    const formatted = numeros.map((n) => String(n).padStart(2, '0')).join(' - ');
    try {
      await navigator.clipboard.writeText(formatted);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      // Clipboard may be unavailable in non-HTTPS contexts
    }
  };

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-3.5 transition-colors hover:border-slate-700">
      <div className="flex flex-wrap items-center justify-between gap-2 mb-3">
        <div className="flex items-center gap-2">
          {index !== undefined && (
            <span className="text-xs font-semibold text-slate-400">
              Jogo #{index + 1}
            </span>
          )}
          {badge && (
            <span className="rounded-full bg-amber-500/15 px-2 py-0.5 text-[11px] font-medium text-amber-300 border border-amber-400/20">
              {badge}
            </span>
          )}
        </div>
        <div className="flex items-center gap-2 text-xs text-slate-400">
          <span>Soma: <strong className="text-slate-200">{soma}</strong></span>
          <span>•</span>
          <span>{pares}P / {impares}I</span>
          <button
            type="button"
            onClick={handleCopy}
            title="Copiar dezenas"
            className="ml-1 inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2 py-1 text-slate-300 hover:bg-slate-800 cursor-pointer"
          >
            {copied ? <Check className="h-3.5 w-3.5 text-emerald-400" /> : <Copy className="h-3.5 w-3.5" />}
            <span className="hidden sm:inline">{copied ? 'Copiado' : 'Copiar'}</span>
          </button>
          {onSave && (
            <button
              type="button"
              onClick={onSave}
              disabled={isSaved}
              title={isSaved ? 'Já salvo no navegador' : 'Salvar no navegador'}
              className={`inline-flex items-center gap-1 rounded-lg border px-2 py-1 cursor-pointer ${
                isSaved
                  ? 'border-emerald-500/40 bg-emerald-500/15 text-emerald-300 cursor-default'
                  : 'border-slate-700 text-slate-300 hover:bg-slate-800'
              }`}
            >
              {isSaved ? <BookmarkCheck className="h-3.5 w-3.5" /> : <Bookmark className="h-3.5 w-3.5" />}
              <span className="hidden sm:inline">{isSaved ? 'Salvo' : 'Salvar'}</span>
            </button>
          )}
        </div>
      </div>

      <div className="flex flex-wrap gap-2">
        {numeros.map((n) => (
          <span
            key={n}
            className={`inline-flex h-9 w-9 items-center justify-center rounded-full text-sm font-bold shadow-sm ${ballStyle}`}
          >
            {String(n).padStart(2, '0')}
          </span>
        ))}
      </div>
    </div>
  );
};
