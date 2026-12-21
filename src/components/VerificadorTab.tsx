import React, { useEffect, useState } from 'react';
import {
  BookmarkPlus,
  CheckCircle2,
  SearchCheck,
  Sparkles,
  Trash2,
  XCircle,
} from 'lucide-react';
import type { LoteriaEngineClient } from '../lib/engine';
import { parseNumbersInput } from '../lib/parseNumbers';
import type {
  HeuristicConfig,
  Modalidade,
  VerificationResult,
} from '../lib/types';
import { Volante } from './Volante';

interface VerificadorTabProps {
  engine: LoteriaEngineClient;
  modalidade: Modalidade;
  configs: HeuristicConfig[];
  initialNumbers?: number[] | null;
  onClearInitial?: () => void;
  onSaveGame: (modalidade: Modalidade, numeros: number[]) => { error?: string };
}

export const VerificadorTab: React.FC<VerificadorTabProps> = ({
  engine,
  modalidade,
  configs,
  initialNumbers,
  onClearInitial,
  onSaveGame,
}) => {
  const requiredCount = modalidade === 'mega-sena' ? 6 : 15;
  const maxNumber = modalidade === 'mega-sena' ? 60 : 25;

  const [selected, setSelected] = useState<number[]>([]);
  const [quickInput, setQuickInput] = useState('');
  const [parseWarning, setParseWarning] = useState<string | null>(null);
  const [result, setResult] = useState<VerificationResult | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [savedNotice, setSavedNotice] = useState<string | null>(null);

  useEffect(() => {
    setSelected([]);
    setResult(null);
    setErro(null);
    setParseWarning(null);
    setSavedNotice(null);
  }, [modalidade]);

  useEffect(() => {
    if (initialNumbers && initialNumbers.length === requiredCount) {
      const sorted = [...initialNumbers].sort((a, b) => a - b);
      setSelected(sorted);
      setQuickInput(sorted.map((n) => String(n).padStart(2, '0')).join(' '));
      try {
        setResult(engine.verificarJogo(modalidade, sorted, configs));
        setErro(null);
      } catch (err) {
        setErro(err instanceof Error ? err.message : String(err));
      }
      onClearInitial?.();
    }
  }, [initialNumbers, requiredCount, engine, modalidade, configs, onClearInitial]);

  const toggleNumber = (num: number) => {
    setResult(null);
    setSavedNotice(null);
    setSelected((prev) => {
      if (prev.includes(num)) {
        return prev.filter((n) => n !== num);
      }
      if (prev.length >= requiredCount) return prev;
      return [...prev, num].sort((a, b) => a - b);
    });
  };

  const handleApplyQuickInput = () => {
    setParseWarning(null);
    setErro(null);
    const parsed = parseNumbersInput(quickInput, 1, maxNumber);
    const warnings: string[] = [];
    if (parsed.invalidTokens.length > 0) {
      warnings.push(`Ignorados (inválidos/fora de 1-${maxNumber}): ${parsed.invalidTokens.join(', ')}`);
    }
    if (parsed.duplicates.length > 0) {
      warnings.push(`Duplicados removidos: ${parsed.duplicates.join(', ')}`);
    }
    if (parsed.numbers.length > requiredCount) {
      warnings.push(`Apenas os primeiros ${requiredCount} números foram mantidos.`);
    }
    if (warnings.length > 0) {
      setParseWarning(warnings.join(' • '));
    }
    setSelected(parsed.numbers.slice(0, requiredCount).sort((a, b) => a - b));
    setResult(null);
  };

  const handleVerify = () => {
    setErro(null);
    setSavedNotice(null);
    if (selected.length !== requiredCount) {
      setErro(`Selecione exatamente ${requiredCount} números para verificar.`);
      return;
    }
    try {
      const res = engine.verificarJogo(modalidade, selected, configs);
      setResult(res);
    } catch (err) {
      setErro(err instanceof Error ? err.message : String(err));
    }
  };

  const handleSave = () => {
    if (!result) return;
    const res = onSaveGame(modalidade, result.numeros);
    if (res.error) {
      setErro(res.error);
    } else {
      setSavedNotice('Jogo salvo em "Meus Jogos"!');
    }
  };

  return (
    <div className="space-y-5">
      <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4 sm:p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="text-base font-bold text-white">
              Verificar se um jogo já foi sorteado
            </h2>
            <p className="text-xs text-slate-400">
              Escolha {requiredCount} dezenas no volante ou cole os números abaixo ({selected.length}/{requiredCount} selecionadas)
            </p>
          </div>
          {selected.length > 0 && (
            <button
              type="button"
              onClick={() => {
                setSelected([]);
                setQuickInput('');
                setResult(null);
                setParseWarning(null);
              }}
              className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1 text-xs text-slate-300 hover:bg-slate-800 cursor-pointer"
            >
              <Trash2 className="h-3.5 w-3.5" />
              Limpar
            </button>
          )}
        </div>

        <div className="flex flex-col sm:flex-row gap-2">
          <input
            type="text"
            value={quickInput}
            onChange={(e) => setQuickInput(e.target.value)}
            placeholder={
              modalidade === 'mega-sena'
                ? 'Colar dezenas, ex: 04 15 22 33 47 58'
                : 'Colar 15 dezenas, ex: 01 02 04 06 07 09 11 12 14 16 17 19 20 22 24'
            }
            className="flex-1 rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2 text-sm text-white placeholder:text-slate-500 focus:border-amber-400 focus:outline-none"
          />
          <button
            type="button"
            onClick={handleApplyQuickInput}
            className="rounded-xl border border-slate-700 bg-slate-800 px-4 py-2 text-sm font-medium text-slate-200 hover:bg-slate-700 cursor-pointer"
          >
            Aplicar texto
          </button>
        </div>

        {parseWarning && (
          <p className="text-xs text-amber-300">{parseWarning}</p>
        )}

        <Volante
          modalidade={modalidade}
          selected={selected}
          maxSelectable={requiredCount}
          onToggle={toggleNumber}
        />

        <div className="flex justify-end">
          <button
            type="button"
            disabled={selected.length !== requiredCount}
            onClick={handleVerify}
            className={`inline-flex items-center gap-2 rounded-xl px-6 py-2.5 text-sm font-bold transition-all ${
              selected.length === requiredCount
                ? modalidade === 'mega-sena'
                  ? 'bg-emerald-500 text-slate-950 hover:bg-emerald-400 cursor-pointer'
                  : 'bg-fuchsia-500 text-white hover:bg-fuchsia-400 cursor-pointer'
                : 'bg-slate-800 text-slate-500 cursor-not-allowed'
            }`}
          >
            <SearchCheck className="h-4 w-4" />
            Verificar no histórico
          </button>
        </div>
      </div>

      {erro && (
        <div className="rounded-xl border border-rose-500/40 bg-rose-950/40 p-3.5 text-sm text-rose-200">
          {erro}
        </div>
      )}

      {result && (
        <div className="space-y-4">
          {result.ja_sorteado ? (
            <div className="rounded-2xl border border-amber-400/50 bg-amber-950/30 p-5 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
              <div>
                <p className="text-xs font-semibold uppercase tracking-wider text-amber-300">
                  Combinação já sorteada!
                </p>
                <h3 className="mt-1 text-lg font-bold text-white">
                  Este jogo saiu no Concurso #{result.ja_sorteado.concurso} ({result.ja_sorteado.data})
                </h3>
              </div>
              <button
                type="button"
                onClick={handleSave}
                className="inline-flex items-center gap-1.5 rounded-xl border border-amber-400/40 bg-amber-500/15 px-4 py-2 text-xs font-semibold text-amber-200 hover:bg-amber-500/25 cursor-pointer self-start sm:self-auto"
              >
                <BookmarkPlus className="h-4 w-4" />
                Salvar jogo
              </button>
            </div>
          ) : (
            <div className="rounded-2xl border border-emerald-500/40 bg-emerald-950/30 p-5 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
              <div>
                <p className="inline-flex items-center gap-1 text-xs font-semibold uppercase tracking-wider text-emerald-300">
                  <Sparkles className="h-3.5 w-3.5" />
                  Combinação Inédita
                </p>
                <h3 className="mt-1 text-lg font-bold text-white">
                  Esta combinação nunca foi sorteada exatamente na história!
                </h3>
                <p className="mt-1 text-xs text-slate-300">
                  Soma: {result.soma} • {result.pares} pares / {result.impares} ímpares
                </p>
              </div>
              <button
                type="button"
                onClick={handleSave}
                className="inline-flex items-center gap-1.5 rounded-xl border border-emerald-400/40 bg-emerald-500/15 px-4 py-2 text-xs font-semibold text-emerald-200 hover:bg-emerald-500/25 cursor-pointer self-start sm:self-auto"
              >
                <BookmarkPlus className="h-4 w-4" />
                Salvar jogo
              </button>
            </div>
          )}

          {savedNotice && (
            <p className="text-sm text-emerald-300">{savedNotice}</p>
          )}

          <div className="grid gap-4 md:grid-cols-2">
            <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4 space-y-3">
              <h4 className="text-sm font-semibold text-white">
                Premiações Parciais Históricas
              </h4>
              <div className="space-y-2">
                {result.acertos_parciais.map((group) => (
                  <details
                    key={group.acertos}
                    className="rounded-xl border border-slate-800 bg-slate-950/60 p-3"
                  >
                    <summary className="flex items-center justify-between cursor-pointer text-sm">
                      <span className="font-medium text-slate-200">
                        {group.acertos} acertos
                      </span>
                      <span className="rounded-full bg-slate-800 px-2.5 py-0.5 text-xs font-bold text-amber-300">
                        {group.total} {group.total === 1 ? 'vez' : 'vezes'}
                      </span>
                    </summary>
                    {group.concursos.length > 0 ? (
                      <div className="mt-2.5 max-h-48 overflow-y-auto space-y-1.5 border-t border-slate-800 pt-2">
                        {group.concursos.slice(0, 50).map((c) => (
                          <div
                            key={c.concurso}
                            className="flex items-center justify-between text-xs text-slate-300"
                          >
                            <span>
                              #{c.concurso} ({c.data})
                            </span>
                            <span className="font-mono text-slate-400">
                              {c.bolas.map((b) => String(b).padStart(2, '0')).join(' ')}
                            </span>
                          </div>
                        ))}
                        {group.concursos.length > 50 && (
                          <p className="text-[11px] text-slate-500">
                            Exibindo os 50 concursos mais recentes de {group.concursos.length}.
                          </p>
                        )}
                      </div>
                    ) : (
                      <p className="mt-2 text-xs text-slate-500">
                        Nenhum concurso histórico com {group.acertos} acertos.
                      </p>
                    )}
                  </details>
                ))}
              </div>
            </div>

            <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4 space-y-3">
              <h4 className="text-sm font-semibold text-white">
                Diagnóstico das Heurísticas
              </h4>
              <div className="space-y-2">
                {result.heuristicas.map((h) => (
                  <div
                    key={h.id}
                    className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/60 px-3 py-2 text-sm"
                  >
                    <span className="text-slate-200">{h.name}</span>
                    {h.passed ? (
                      <span className="inline-flex items-center gap-1 text-xs font-semibold text-emerald-400">
                        <CheckCircle2 className="h-4 w-4" />
                        Aprovado
                      </span>
                    ) : (
                      <span className="inline-flex items-center gap-1 text-xs font-semibold text-rose-400">
                        <XCircle className="h-4 w-4" />
                        Reprovado
                      </span>
                    )}
                  </div>
                ))}
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
