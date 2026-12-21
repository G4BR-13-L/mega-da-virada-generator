import React, { useMemo, useState } from 'react';
import { Download, SearchCheck, Trash2 } from 'lucide-react';
import { downloadCsv } from '../lib/csv';
import type { Modalidade, SavedGame } from '../lib/types';

interface MeusJogosTabProps {
  savedGames: SavedGame[];
  onDelete: (id: string) => void;
  onUpdateNote: (id: string, nota: string) => void;
  onClearAll: () => void;
  onVerify: (modalidade: Modalidade, numeros: number[]) => void;
}

export const MeusJogosTab: React.FC<MeusJogosTabProps> = ({
  savedGames,
  onDelete,
  onUpdateNote,
  onClearAll,
  onVerify,
}) => {
  const [filter, setFilter] = useState<'todas' | Modalidade>('todas');
  const [confirmClear, setConfirmClear] = useState(false);

  const visibleGames = useMemo(() => {
    if (filter === 'todas') return savedGames;
    return savedGames.filter((g) => g.modalidade === filter);
  }, [savedGames, filter]);

  const handleExportCsv = (mod: Modalidade) => {
    const subset = savedGames.filter((g) => g.modalidade === mod);
    if (subset.length === 0) return;
    const rows = subset.map((g) => {
      const soma = g.numeros.reduce((acc, n) => acc + n, 0);
      const pares = g.numeros.filter((n) => n % 2 === 0).length;
      return {
        numeros: g.numeros,
        soma,
        pares,
        impares: g.numeros.length - pares,
        origem: g.origem,
        nota: g.nota,
        createdAt: g.createdAt,
      };
    });
    downloadCsv(rows, mod, `${mod}-meus-jogos.csv`);
  };

  const megaCount = savedGames.filter((g) => g.modalidade === 'mega-sena').length;
  const lfCount = savedGames.filter((g) => g.modalidade === 'lotofacil').length;

  return (
    <div className="space-y-5">
      <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4 flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-2">
          {(['todas', 'mega-sena', 'lotofacil'] as const).map((item) => (
            <button
              key={item}
              type="button"
              onClick={() => setFilter(item)}
              className={`rounded-lg px-3 py-1.5 text-xs font-semibold border transition-colors cursor-pointer ${
                filter === item
                  ? 'border-amber-400/50 bg-amber-400/15 text-amber-300'
                  : 'border-slate-700 bg-slate-950/60 text-slate-300 hover:bg-slate-800'
              }`}
            >
              {item === 'todas'
                ? `Todas (${savedGames.length})`
                : item === 'mega-sena'
                  ? `Mega-Sena (${megaCount})`
                  : `Lotofácil (${lfCount})`}
            </button>
          ))}
        </div>

        <div className="flex flex-wrap items-center gap-2">
          {megaCount > 0 && (
            <button
              type="button"
              onClick={() => handleExportCsv('mega-sena')}
              className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-emerald-300 hover:bg-slate-800 cursor-pointer"
            >
              <Download className="h-3.5 w-3.5" />
              CSV Mega-Sena
            </button>
          )}
          {lfCount > 0 && (
            <button
              type="button"
              onClick={() => handleExportCsv('lotofacil')}
              className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-fuchsia-300 hover:bg-slate-800 cursor-pointer"
            >
              <Download className="h-3.5 w-3.5" />
              CSV Lotofácil
            </button>
          )}
          {savedGames.length > 0 && !confirmClear && (
            <button
              type="button"
              onClick={() => setConfirmClear(true)}
              className="inline-flex items-center gap-1 rounded-xl border border-rose-500/30 bg-rose-950/30 px-3 py-1.5 text-xs font-semibold text-rose-300 hover:bg-rose-950/60 cursor-pointer"
            >
              <Trash2 className="h-3.5 w-3.5" />
              Limpar tudo
            </button>
          )}
          {confirmClear && (
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                onClick={() => {
                  onClearAll();
                  setConfirmClear(false);
                }}
                className="rounded-lg bg-rose-600 px-3 py-1.5 text-xs font-bold text-white hover:bg-rose-500 cursor-pointer"
              >
                Confirmar exclusão
              </button>
              <button
                type="button"
                onClick={() => setConfirmClear(false)}
                className="rounded-lg border border-slate-700 px-2.5 py-1.5 text-xs text-slate-300 hover:bg-slate-800 cursor-pointer"
              >
                Cancelar
              </button>
            </div>
          )}
        </div>
      </div>

      {visibleGames.length === 0 ? (
        <div className="rounded-2xl border border-slate-800 bg-slate-900/40 p-12 text-center space-y-2">
          <p className="text-sm font-medium text-slate-300">
            Nenhum jogo salvo neste navegador ainda.
          </p>
          <p className="text-xs text-slate-500">
            Gere jogos, verifique uma combinação ou crie um desdobramento e clique em "Salvar".
          </p>
        </div>
      ) : (
        <div className="grid gap-3 md:grid-cols-2">
          {visibleGames.map((game) => {
            const isMega = game.modalidade === 'mega-sena';
            const ballStyle = isMega
              ? 'bg-gradient-to-br from-emerald-400 to-emerald-600 text-slate-950'
              : 'bg-gradient-to-br from-fuchsia-400 to-purple-600 text-white';

            return (
              <div
                key={game.id}
                className="rounded-xl border border-slate-800 bg-slate-900/70 p-4 space-y-3"
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <span
                      className={`rounded-full px-2.5 py-0.5 text-[11px] font-bold ${
                        isMega
                          ? 'bg-emerald-500/20 text-emerald-300 border border-emerald-500/30'
                          : 'bg-fuchsia-500/20 text-fuchsia-300 border border-fuchsia-500/30'
                      }`}
                    >
                      {isMega ? 'Mega-Sena' : 'Lotofácil'}
                    </span>
                    <span className="text-[11px] text-slate-400 capitalize">
                      {game.origem}
                    </span>
                  </div>
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      onClick={() => onVerify(game.modalidade, game.numeros)}
                      className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1 text-xs text-slate-200 hover:bg-slate-800 cursor-pointer"
                    >
                      <SearchCheck className="h-3.5 w-3.5 text-emerald-400" />
                      Verificar
                    </button>
                    <button
                      type="button"
                      onClick={() => onDelete(game.id)}
                      title="Excluir jogo"
                      className="rounded-lg border border-slate-700 p-1 text-slate-400 hover:border-rose-500/40 hover:text-rose-300 cursor-pointer"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>

                <div className="flex flex-wrap gap-1.5">
                  {game.numeros.map((n) => (
                    <span
                      key={n}
                      className={`inline-flex h-8 w-8 items-center justify-center rounded-full text-xs font-bold ${ballStyle}`}
                    >
                      {String(n).padStart(2, '0')}
                    </span>
                  ))}
                </div>

                <input
                  type="text"
                  defaultValue={game.nota ?? ''}
                  onBlur={(e) => onUpdateNote(game.id, e.target.value)}
                  placeholder="Adicionar nota (ex: Bolão da firma, Mega da Virada)…"
                  className="w-full rounded-lg border border-slate-800 bg-slate-950/70 px-3 py-1.5 text-xs text-slate-200 placeholder:text-slate-600 focus:border-amber-400 focus:outline-none"
                />
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};
