import React, { useEffect, useMemo, useState } from 'react';
import {
  AlertTriangle,
  BookmarkPlus,
  ChevronLeft,
  ChevronRight,
  Download,
  Layers,
  Shuffle,
  Trash2,
} from 'lucide-react';
import { downloadCsv } from '../lib/csv';
import type { LoteriaEngineClient } from '../lib/engine';
import { pickRandomNumbers } from '../lib/parseNumbers';
import type {
  DesdobramentoOutput,
  HeuristicConfig,
  HeuristicInfo,
  Modalidade,
  SavedGame,
} from '../lib/types';
import { GameCard } from './GameCard';
import { HeuristicasPanel } from './HeuristicasPanel';
import { Volante } from './Volante';

interface DesdobramentoTabProps {
  engine: LoteriaEngineClient;
  modalidade: Modalidade;
  heuristicInfos: HeuristicInfo[];
  configs: HeuristicConfig[];
  onConfigsChange: (next: HeuristicConfig[]) => void;
  savedGames: SavedGame[];
  onSaveGames: (
    games: Array<{ modalidade: Modalidade; numeros: number[]; origem: 'desdobramento' }>
  ) => { addedCount: number; error?: string };
}

function nChooseK(n: number, k: number): number {
  if (k > n || k < 0) return 0;
  const kk = Math.min(k, n - k);
  let res = 1;
  for (let i = 1; i <= kk; i++) {
    res = (res * (n - kk + i)) / i;
  }
  return Math.round(res);
}

const PAGE_SIZE = 50;

export const DesdobramentoTab: React.FC<DesdobramentoTabProps> = ({
  engine,
  modalidade,
  heuristicInfos,
  configs,
  onConfigsChange,
  savedGames,
  onSaveGames,
}) => {
  const minPool = modalidade === 'mega-sena' ? 7 : 16;
  const maxPool = modalidade === 'mega-sena' ? 24 : 20;
  const maxNumber = modalidade === 'mega-sena' ? 60 : 25;
  const k = modalidade === 'mega-sena' ? 6 : 15;

  const [selected, setSelected] = useState<number[]>([]);
  const [filtrarHeuristicas, setFiltrarHeuristicas] = useState(false);
  const [output, setOutput] = useState<DesdobramentoOutput | null>(null);
  const [page, setPage] = useState(1);
  const [erro, setErro] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<string | null>(null);

  useEffect(() => {
    setSelected([]);
    setOutput(null);
    setPage(1);
    setErro(null);
    setFeedback(null);
  }, [modalidade]);

  const savedKeys = useMemo(() => {
    return new Set(
      savedGames
        .filter((g) => g.modalidade === modalidade)
        .map((g) => g.numeros.join('-'))
    );
  }, [savedGames, modalidade]);

  const expectedCombos = selected.length >= minPool ? nChooseK(selected.length, k) : 0;

  const toggleNumber = (num: number) => {
    setOutput(null);
    setFeedback(null);
    setSelected((prev) => {
      if (prev.includes(num)) return prev.filter((n) => n !== num);
      if (prev.length >= maxPool) return prev;
      return [...prev, num].sort((a, b) => a - b);
    });
  };

  const handleGenerate = () => {
    setErro(null);
    setFeedback(null);
    setPage(1);
    try {
      const res = engine.desdobrarJogos(
        modalidade,
        selected,
        filtrarHeuristicas,
        configs
      );
      setOutput(res);
    } catch (err) {
      setErro(err instanceof Error ? err.message : String(err));
    }
  };

  const totalPages = output ? Math.max(1, Math.ceil(output.jogos.length / PAGE_SIZE)) : 1;
  const pageItems = output
    ? output.jogos.slice((page - 1) * PAGE_SIZE, page * PAGE_SIZE)
    : [];

  const handleSaveList = (list: typeof pageItems) => {
    if (list.length === 0) return;
    const res = onSaveGames(
      list.map((g) => ({
        modalidade,
        numeros: g.numeros,
        origem: 'desdobramento',
      }))
    );
    if (res.error) {
      setErro(res.error);
    } else {
      setFeedback(
        res.addedCount > 0
          ? `${res.addedCount} combinação(ões) salva(s) no navegador.`
          : 'Essas combinações já estavam salvas.'
      );
    }
  };

  const handleExportCsv = () => {
    if (!output || output.jogos.length === 0) return;
    const rows = output.jogos.map((g) => ({
      numeros: g.numeros,
      soma: g.soma,
      pares: g.pares,
      impares: g.impares,
      origem: 'desdobramento' as const,
    }));
    downloadCsv(rows, modalidade, `${modalidade}-desdobramento-${selected.length}dz.csv`);
  };

  return (
    <div className="space-y-5">
      <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4 sm:p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="text-base font-bold text-white">
              Desdobramento / Comutação de Jogos
            </h2>
            <p className="text-xs text-slate-400">
              Selecione entre {minPool} e {maxPool} dezenas para gerar todas as combinações de {k} números
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() => {
                setSelected(pickRandomNumbers(maxPool, maxNumber));
                setOutput(null);
                setErro(null);
                setFeedback(null);
              }}
              className={`inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-semibold transition-colors cursor-pointer ${
                modalidade === 'mega-sena'
                  ? 'border-emerald-500/40 bg-emerald-500/15 text-emerald-300 hover:bg-emerald-500/25'
                  : 'border-fuchsia-500/40 bg-fuchsia-500/15 text-fuchsia-300 hover:bg-fuchsia-500/25'
              }`}
            >
              <Shuffle className="h-3.5 w-3.5" />
              Sortear {maxPool} aleatórios
            </button>
            {selected.length > 0 && (
              <button
                type="button"
                onClick={() => {
                  setSelected([]);
                  setOutput(null);
                }}
                className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1.5 text-xs text-slate-300 hover:bg-slate-800 cursor-pointer"
              >
                <Trash2 className="h-3.5 w-3.5" />
                Limpar ({selected.length})
              </button>
            )}
          </div>
        </div>

        <Volante
          modalidade={modalidade}
          selected={selected}
          maxSelectable={maxPool}
          onToggle={toggleNumber}
        />

        <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4 border-t border-slate-800 pt-4">
          <div className="space-y-2">
            <p className="text-sm text-slate-300">
              Selecionadas:{' '}
              <strong className="text-white">
                {selected.length}/{maxPool}
              </strong>{' '}
              • Combinações matemáticas:{' '}
              <strong className="text-amber-300">
                {expectedCombos.toLocaleString('pt-BR')}
              </strong>
            </p>
            {expectedCombos > 10_000 && (
              <p className="text-xs text-amber-300/90">
                Desdobramento grande ({expectedCombos.toLocaleString('pt-BR')} combinações) — pode levar alguns instantes; ativar o filtro de heurísticas reduz bastante o volume retornado.
              </p>
            )}
            <label className="inline-flex items-center gap-2 text-xs text-slate-300 cursor-pointer">
              <input
                type="checkbox"
                checked={filtrarHeuristicas}
                onChange={(e) => setFiltrarHeuristicas(e.target.checked)}
                className="h-4 w-4 rounded border-slate-600 bg-slate-900 accent-emerald-500"
              />
              Filtrar combinações usando as heurísticas ativas
            </label>
          </div>

          <button
            type="button"
            disabled={selected.length < minPool}
            onClick={handleGenerate}
            className={`inline-flex items-center justify-center gap-2 rounded-xl px-6 py-2.5 text-sm font-bold transition-all ${
              selected.length >= minPool
                ? modalidade === 'mega-sena'
                  ? 'bg-emerald-500 text-slate-950 hover:bg-emerald-400 cursor-pointer'
                  : 'bg-fuchsia-500 text-white hover:bg-fuchsia-400 cursor-pointer'
                : 'bg-slate-800 text-slate-500 cursor-not-allowed'
            }`}
          >
            <Layers className="h-4 w-4" />
            Gerar Desdobramento
          </button>
        </div>
      </div>

      {filtrarHeuristicas && (
        <HeuristicasPanel
          modalidade={modalidade}
          infos={heuristicInfos}
          configs={configs}
          onChange={onConfigsChange}
        />
      )}

      {erro && (
        <div className="rounded-xl border border-rose-500/40 bg-rose-950/40 p-3.5 text-sm text-rose-200">
          {erro}
        </div>
      )}

      {feedback && (
        <div className="rounded-xl border border-emerald-500/30 bg-emerald-950/30 p-3 text-sm text-emerald-200">
          {feedback}
        </div>
      )}

      {output && (
        <div className="space-y-3">
          {output.aviso && (
            <div className="flex items-start gap-2.5 rounded-xl border border-amber-500/40 bg-amber-950/30 p-3.5 text-sm text-amber-200">
              <AlertTriangle className="h-5 w-5 shrink-0 text-amber-400 mt-0.5" />
              <p>{output.aviso}</p>
            </div>
          )}
          <div className="flex flex-wrap items-center justify-between gap-3">
            <p className="text-sm text-slate-300">
              Aprovadas:{' '}
              <strong className="text-emerald-300">
                {output.total_aprovadas.toLocaleString('pt-BR')}
              </strong>{' '}
              de {output.total_combinacoes.toLocaleString('pt-BR')} combinações
            </p>
            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                onClick={() => handleSaveList(pageItems)}
                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-900 px-3 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-800 cursor-pointer"
              >
                <BookmarkPlus className="h-4 w-4 text-amber-400" />
                Salvar página ({pageItems.length})
              </button>
              <button
                type="button"
                onClick={handleExportCsv}
                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-900 px-3 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-800 cursor-pointer"
              >
                <Download className="h-4 w-4 text-emerald-400" />
                Exportar todos CSV ({output.jogos.length})
              </button>
            </div>
          </div>

          <div className="grid gap-3 md:grid-cols-2">
            {pageItems.map((jogo, idx) => {
              const key = jogo.numeros.join('-');
              return (
                <GameCard
                  key={key}
                  index={(page - 1) * PAGE_SIZE + idx}
                  modalidade={modalidade}
                  numeros={jogo.numeros}
                  soma={jogo.soma}
                  pares={jogo.pares}
                  impares={jogo.impares}
                  isSaved={savedKeys.has(key)}
                  onSave={() => handleSaveList([jogo])}
                />
              );
            })}
          </div>

          {totalPages > 1 && (
            <div className="flex items-center justify-center gap-3 pt-2">
              <button
                type="button"
                disabled={page <= 1}
                onClick={() => setPage((p) => Math.max(1, p - 1))}
                className="inline-flex items-center gap-1 rounded-xl border border-slate-700 bg-slate-900 px-3.5 py-2 text-xs font-semibold text-slate-200 disabled:opacity-40 hover:bg-slate-800 cursor-pointer"
              >
                <ChevronLeft className="h-4 w-4" />
                Anterior
              </button>
              <span className="text-xs text-slate-400">
                Página {page} de {totalPages}
              </span>
              <button
                type="button"
                disabled={page >= totalPages}
                onClick={() => setPage((p) => Math.min(totalPages, p + 1))}
                className="inline-flex items-center gap-1 rounded-xl border border-slate-700 bg-slate-900 px-3.5 py-2 text-xs font-semibold text-slate-200 disabled:opacity-40 hover:bg-slate-800 cursor-pointer"
              >
                Próxima
                <ChevronRight className="h-4 w-4" />
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
};
