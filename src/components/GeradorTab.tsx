import React, { useEffect, useMemo, useState } from 'react';
import { AlertTriangle, BookmarkPlus, Dices, Download } from 'lucide-react';
import type { LoteriaEngineClient } from '../lib/engine';
import { downloadCsv } from '../lib/csv';
import type {
  GeneratedGame,
  HeuristicConfig,
  HeuristicInfo,
  Modalidade,
  SavedGame,
} from '../lib/types';
import { GameCard } from './GameCard';
import { HeuristicasPanel } from './HeuristicasPanel';

interface GeradorTabProps {
  engine: LoteriaEngineClient;
  modalidade: Modalidade;
  heuristicInfos: HeuristicInfo[];
  configs: HeuristicConfig[];
  onConfigsChange: (next: HeuristicConfig[]) => void;
  savedGames: SavedGame[];
  onSaveGames: (
    games: Array<{ modalidade: Modalidade; numeros: number[]; origem: 'gerado' }>
  ) => { addedCount: number; error?: string };
}

const PRESETS = [1, 5, 10, 20, 50];

export const GeradorTab: React.FC<GeradorTabProps> = ({
  engine,
  modalidade,
  heuristicInfos,
  configs,
  onConfigsChange,
  savedGames,
  onSaveGames,
}) => {
  const [quantidade, setQuantidade] = useState(5);
  const [jogos, setJogos] = useState<GeneratedGame[]>([]);
  const [tentativas, setTentativas] = useState<number | null>(null);
  const [aviso, setAviso] = useState<string | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<string | null>(null);

  useEffect(() => {
    setJogos([]);
    setTentativas(null);
    setAviso(null);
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

  const handleGenerate = () => {
    setErro(null);
    setAviso(null);
    setFeedback(null);
    const qty = Math.max(1, Math.min(500, quantidade || 1));
    setQuantidade(qty);
    try {
      const out = engine.gerarJogos(modalidade, qty, configs);
      setJogos(out.jogos);
      setTentativas(out.tentativas_totais);
      setAviso(out.aviso ?? null);
    } catch (err) {
      setErro(err instanceof Error ? err.message : String(err));
    }
  };

  const handleSaveAll = () => {
    if (jogos.length === 0) return;
    const res = onSaveGames(
      jogos.map((g) => ({
        modalidade,
        numeros: g.numeros,
        origem: 'gerado',
      }))
    );
    if (res.error) {
      setErro(res.error);
    } else {
      setFeedback(
        res.addedCount > 0
          ? `${res.addedCount} jogo(s) salvo(s) no navegador.`
          : 'Todos esses jogos já estavam salvos.'
      );
    }
  };

  const handleExportCsv = () => {
    if (jogos.length === 0) return;
    const rows = jogos.map((g) => ({
      numeros: g.numeros,
      soma: g.soma,
      pares: g.pares,
      impares: g.impares,
      origem: 'gerado' as const,
    }));
    downloadCsv(rows, modalidade, `${modalidade}-gerados.csv`);
  };

  const primaryBtn =
    modalidade === 'mega-sena'
      ? 'bg-gradient-to-r from-emerald-500 to-emerald-600 hover:from-emerald-400 hover:to-emerald-500 text-slate-950'
      : 'bg-gradient-to-r from-fuchsia-500 to-purple-600 hover:from-fuchsia-400 hover:to-purple-500 text-white';

  return (
    <div className="space-y-5">
      <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4 sm:p-5 space-y-4">
        <div className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
          <div className="space-y-2">
            <label htmlFor="qtd-jogos" className="block text-sm font-semibold text-slate-100">
              Quantidade de jogos a gerar (1 a 500)
            </label>
            <div className="flex flex-wrap items-center gap-2">
              {PRESETS.map((n) => (
                <button
                  key={n}
                  type="button"
                  onClick={() => setQuantidade(n)}
                  className={`rounded-lg px-3 py-1.5 text-sm font-medium border transition-colors cursor-pointer ${
                    quantidade === n
                      ? 'border-amber-400/60 bg-amber-400/15 text-amber-300'
                      : 'border-slate-700 bg-slate-950/60 text-slate-300 hover:bg-slate-800'
                  }`}
                >
                  {n}
                </button>
              ))}
              <input
                id="qtd-jogos"
                type="number"
                min={1}
                max={500}
                value={quantidade}
                onChange={(e) => {
                  const v = Number.parseInt(e.target.value, 10);
                  setQuantidade(Number.isNaN(v) ? 1 : v);
                }}
                className="w-24 rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-sm font-semibold text-white focus:border-amber-400 focus:outline-none"
              />
            </div>
          </div>

          <button
            type="button"
            onClick={handleGenerate}
            className={`inline-flex items-center justify-center gap-2 rounded-xl px-6 py-3 text-sm font-bold shadow-lg transition-all cursor-pointer ${primaryBtn}`}
          >
            <Dices className="h-4 w-4" />
            Gerar {quantidade} {quantidade === 1 ? 'Jogo' : 'Jogos'}
          </button>
        </div>
      </div>

      <HeuristicasPanel
        modalidade={modalidade}
        infos={heuristicInfos}
        configs={configs}
        onChange={onConfigsChange}
      />

      {erro && (
        <div className="rounded-xl border border-rose-500/40 bg-rose-950/40 p-3.5 text-sm text-rose-200">
          {erro}
        </div>
      )}

      {aviso && (
        <div className="flex items-start gap-2.5 rounded-xl border border-amber-500/40 bg-amber-950/30 p-3.5 text-sm text-amber-200">
          <AlertTriangle className="h-5 w-5 shrink-0 text-amber-400 mt-0.5" />
          <p>{aviso}</p>
        </div>
      )}

      {feedback && (
        <div className="rounded-xl border border-emerald-500/30 bg-emerald-950/30 p-3 text-sm text-emerald-200">
          {feedback}
        </div>
      )}

      {jogos.length > 0 && (
        <div className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="text-sm text-slate-300">
              <strong className="text-white">{jogos.length}</strong> jogos gerados
              {tentativas !== null && (
                <span className="text-slate-400 ml-2">
                  ({tentativas.toLocaleString('pt-BR')} combinações avaliadas no WASM)
                </span>
              )}
            </div>
            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                onClick={handleSaveAll}
                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-900 px-3.5 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-800 cursor-pointer"
              >
                <BookmarkPlus className="h-4 w-4 text-amber-400" />
                Salvar todos
              </button>
              <button
                type="button"
                onClick={handleExportCsv}
                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-900 px-3.5 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-800 cursor-pointer"
              >
                <Download className="h-4 w-4 text-emerald-400" />
                Exportar CSV
              </button>
            </div>
          </div>

          <div className="grid gap-3 md:grid-cols-2">
            {jogos.map((jogo, idx) => {
              const key = jogo.numeros.join('-');
              return (
                <GameCard
                  key={key}
                  index={idx}
                  modalidade={modalidade}
                  numeros={jogo.numeros}
                  soma={jogo.soma}
                  pares={jogo.pares}
                  impares={jogo.impares}
                  isSaved={savedKeys.has(key)}
                  onSave={() => {
                    const res = onSaveGames([
                      { modalidade, numeros: jogo.numeros, origem: 'gerado' },
                    ]);
                    if (res.error) setErro(res.error);
                  }}
                />
              );
            })}
          </div>
        </div>
      )}
    </div>
  );
};
