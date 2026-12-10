import React, { useEffect, useMemo, useState } from 'react';
import { ChevronLeft, ChevronRight, Search } from 'lucide-react';
import type { LoteriaEngineClient } from '../lib/engine';
import { parseConcursoFilter, parseNumbersInput } from '../lib/parseNumbers';
import type { Modalidade, ModalityStats, SearchResult } from '../lib/types';

interface HistoricoTabProps {
  engine: LoteriaEngineClient;
  modalidade: Modalidade;
  stats: ModalityStats | null;
}

const PAGE_SIZE = 20;

export const HistoricoTab: React.FC<HistoricoTabProps> = ({
  engine,
  modalidade,
  stats,
}) => {
  const [concursoInput, setConcursoInput] = useState('');
  const [dataInput, setDataInput] = useState('');
  const [dezenasInput, setDezenasInput] = useState('');
  const [page, setPage] = useState(1);

  useEffect(() => {
    setPage(1);
  }, [modalidade, concursoInput, dataInput, dezenasInput]);

  const maxNumber = modalidade === 'mega-sena' ? 60 : 25;

  const { result, filterError } = useMemo((): {
    result: SearchResult;
    filterError: string | null;
  } => {
    const parsedConcurso = parseConcursoFilter(concursoInput);
    if (parsedConcurso.error) {
      return {
        result: { total: 0, page: 1, page_size: PAGE_SIZE, items: [] },
        filterError: parsedConcurso.error,
      };
    }

    const parsedDezenas = dezenasInput.trim()
      ? parseNumbersInput(dezenasInput, 1, maxNumber).numbers
      : [];

    try {
      const data = engine.buscarHistorico(modalidade, {
        concurso: parsedConcurso.value,
        data: dataInput.trim() || null,
        dezenas: parsedDezenas,
        page,
        page_size: PAGE_SIZE,
      });
      return { result: data, filterError: null };
    } catch (err) {
      return {
        result: { total: 0, page: 1, page_size: PAGE_SIZE, items: [] },
        filterError: err instanceof Error ? err.message : String(err),
      };
    }
  }, [engine, modalidade, concursoInput, dataInput, dezenasInput, page, maxNumber]);

  const totalPages = Math.max(1, Math.ceil(result.total / PAGE_SIZE));

  const ballStyle =
    modalidade === 'mega-sena'
      ? 'bg-emerald-500/20 text-emerald-200 border border-emerald-500/40'
      : 'bg-fuchsia-500/20 text-fuchsia-200 border border-fuchsia-500/40';

  return (
    <div className="space-y-5">
      {stats && (
        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
          <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-3.5">
            <p className="text-xs text-slate-400">Total de Concursos</p>
            <p className="mt-1 text-lg font-bold text-white">
              {stats.total_concursos.toLocaleString('pt-BR')}
            </p>
          </div>
          <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-3.5">
            <p className="text-xs text-slate-400">Último Concurso</p>
            <p className="mt-1 text-lg font-bold text-amber-300">
              #{stats.ultimo_concurso}
            </p>
          </div>
          <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-3.5">
            <p className="text-xs text-slate-400">Data mais recente</p>
            <p className="mt-1 text-lg font-bold text-white">{stats.ultima_data}</p>
          </div>
          <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-3.5">
            <p className="text-xs text-slate-400">Faixa de Soma Histórica</p>
            <p className="mt-1 text-lg font-bold text-emerald-300">
              {stats.soma_min} – {stats.soma_max}
            </p>
          </div>
        </div>
      )}

      <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4 grid gap-3 sm:grid-cols-3">
        <div>
          <label htmlFor="busca-concurso" className="block text-xs font-medium text-slate-400 mb-1">
            Nº do Concurso
          </label>
          <input
            id="busca-concurso"
            type="number"
            min={1}
            value={concursoInput}
            onChange={(e) => setConcursoInput(e.target.value)}
            placeholder="Ex: 2700"
            className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white placeholder:text-slate-500 focus:border-amber-400 focus:outline-none"
          />
        </div>
        <div>
          <label htmlFor="busca-data" className="block text-xs font-medium text-slate-400 mb-1">
            Data (trecho ou ano)
          </label>
          <input
            id="busca-data"
            type="text"
            value={dataInput}
            onChange={(e) => setDataInput(e.target.value)}
            placeholder="Ex: 31/12 ou 2025"
            className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white placeholder:text-slate-500 focus:border-amber-400 focus:outline-none"
          />
        </div>
        <div>
          <label htmlFor="busca-dezenas" className="block text-xs font-medium text-slate-400 mb-1">
            Contendo as dezenas
          </label>
          <input
            id="busca-dezenas"
            type="text"
            value={dezenasInput}
            onChange={(e) => setDezenasInput(e.target.value)}
            placeholder="Ex: 10 53"
            className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white placeholder:text-slate-500 focus:border-amber-400 focus:outline-none"
          />
        </div>
      </div>

      {filterError && (
        <div className="rounded-xl border border-amber-500/40 bg-amber-950/30 p-3 text-xs text-amber-200">
          {filterError}
        </div>
      )}

      <div className="flex items-center justify-between text-xs text-slate-400">
        <span className="inline-flex items-center gap-1.5">
          <Search className="h-3.5 w-3.5" />
          <strong className="text-slate-200">{result.total.toLocaleString('pt-BR')}</strong>{' '}
          sorteio(s) encontrado(s)
        </span>
        <span>
          Página {page} de {totalPages}
        </span>
      </div>

      <div className="space-y-2">
        {result.items.map((draw) => (
          <div
            key={draw.concurso}
            className="rounded-xl border border-slate-800 bg-slate-900/60 p-3.5 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3"
          >
            <div className="flex items-center gap-3 shrink-0">
              <span className="rounded-lg bg-slate-800 px-2.5 py-1 text-xs font-bold text-amber-300">
                #{draw.concurso}
              </span>
              <span className="text-xs text-slate-400">{draw.data}</span>
            </div>
            <div className="flex flex-wrap gap-1.5">
              {draw.bolas.map((b) => (
                <span
                  key={b}
                  className={`inline-flex h-8 w-8 items-center justify-center rounded-full text-xs font-bold ${ballStyle}`}
                >
                  {String(b).padStart(2, '0')}
                </span>
              ))}
            </div>
          </div>
        ))}

        {result.items.length === 0 && (
          <div className="rounded-2xl border border-slate-800 bg-slate-900/40 p-10 text-center text-sm text-slate-400">
            Nenhum concurso encontrado com os filtros informados.
          </div>
        )}
      </div>

      {totalPages > 1 && (
        <div className="flex items-center justify-center gap-3">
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
            {page} / {totalPages}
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
  );
};
