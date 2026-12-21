import React, { useCallback, useEffect, useMemo, useState } from 'react';
import {
  Bookmark,
  CheckCircle2,
  Dices,
  History,
  Layers,
  RefreshCw,
  Sparkles,
} from 'lucide-react';
import {
  initLoteriaEngine,
  resetLoteriaEngineCache,
  type LoteriaEngineClient,
} from '../lib/engine';
import {
  clearSavedGames,
  deleteSavedGame,
  loadSavedGames,
  saveGames,
  updateSavedGameNote,
} from '../lib/storage';
import type {
  GameOrigin,
  HeuristicConfig,
  HeuristicInfo,
  Modalidade,
  ModalityStats,
  SavedGame,
} from '../lib/types';
import { DesdobramentoTab } from './DesdobramentoTab';
import { GeradorTab } from './GeradorTab';
import { HistoricoTab } from './HistoricoTab';
import { MeusJogosTab } from './MeusJogosTab';
import { VerificadorTab } from './VerificadorTab';

export type TabId = 'gerador' | 'verificador' | 'historico' | 'desdobramento' | 'salvos';

const VALID_TABS: TabId[] = [
  'gerador',
  'verificador',
  'historico',
  'desdobramento',
  'salvos',
];

function readTabFromHash(): TabId {
  if (typeof window === 'undefined') return 'gerador';
  const raw = window.location.hash.replace(/^#/, '') as TabId;
  return VALID_TABS.includes(raw) ? raw : 'gerador';
}

export default function AppShell() {
  const [modalidade, setModalidade] = useState<Modalidade>('mega-sena');
  const [activeTab, setActiveTab] = useState<TabId>('gerador');
  const [engine, setEngine] = useState<LoteriaEngineClient | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [savedGames, setSavedGames] = useState<SavedGame[]>([]);
  const [verifierSeed, setVerifierSeed] = useState<number[] | null>(null);

  const [configsByModality, setConfigsByModality] = useState<
    Record<Modalidade, HeuristicConfig[]>
  >({
    'mega-sena': [],
    lotofacil: [],
  });

  const loadEngine = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const client = await initLoteriaEngine();
      setEngine(client);
      setConfigsByModality({
        'mega-sena': client.listarHeuristicas('mega-sena').map((h) => ({
          id: h.id,
          enabled: h.enabled,
          tolerancia: h.tolerancia_padrao ?? undefined,
        })),
        lotofacil: client.listarHeuristicas('lotofacil').map((h) => ({
          id: h.id,
          enabled: h.enabled,
          tolerancia: h.tolerancia_padrao ?? undefined,
        })),
      });
    } catch (err) {
      setError(
        err instanceof Error
          ? err.message
          : 'Erro inesperado ao inicializar motor Rust/WASM.'
      );
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    setActiveTab(readTabFromHash());
    setSavedGames(loadSavedGames());
    void loadEngine();

    const onHashChange = () => setActiveTab(readTabFromHash());
    window.addEventListener('hashchange', onHashChange);
    return () => window.removeEventListener('hashchange', onHashChange);
  }, [loadEngine]);

  const handleSelectTab = (tab: TabId) => {
    setActiveTab(tab);
    if (typeof window !== 'undefined') {
      window.location.hash = tab;
    }
  };

  const handleSaveBatch = useCallback(
    (items: Array<{ modalidade: Modalidade; numeros: number[]; origem: GameOrigin }>) => {
      const res = saveGames(items);
      setSavedGames(res.saved);
      return { addedCount: res.addedCount, error: res.error };
    },
    []
  );

  const handleVerifyFromSaved = (mod: Modalidade, numeros: number[]) => {
    setModalidade(mod);
    setVerifierSeed([...numeros]);
    handleSelectTab('verificador');
  };

  const heuristicInfos: HeuristicInfo[] = useMemo(() => {
    if (!engine) return [];
    return engine.listarHeuristicas(modalidade);
  }, [engine, modalidade]);

  const stats: ModalityStats | null = useMemo(() => {
    if (!engine) return null;
    return engine.estatisticas(modalidade);
  }, [engine, modalidade]);

  const activeConfigs = configsByModality[modalidade];
  const handleConfigsChange = (next: HeuristicConfig[]) => {
    setConfigsByModality((prev) => ({ ...prev, [modalidade]: next }));
  };

  const isMega = modalidade === 'mega-sena';

  const tabs: Array<{ id: TabId; label: string; icon: React.ReactNode; count?: number }> = [
    { id: 'gerador', label: 'Gerador', icon: <Dices className="h-4 w-4" /> },
    { id: 'verificador', label: 'Verificador', icon: <CheckCircle2 className="h-4 w-4" /> },
    { id: 'historico', label: 'Histórico', icon: <History className="h-4 w-4" /> },
    { id: 'desdobramento', label: 'Desdobramento', icon: <Layers className="h-4 w-4" /> },
    {
      id: 'salvos',
      label: 'Meus Jogos',
      icon: <Bookmark className="h-4 w-4" />,
      count: savedGames.length,
    },
  ];

  return (
    <div className="min-h-screen bg-[radial-gradient(ellipse_at_top,_var(--tw-gradient-stops))] from-emerald-950/60 via-slate-950 to-slate-950 text-slate-100">
      <header className="border-b border-slate-800/80 bg-slate-950/80 backdrop-blur-md sticky top-0 z-20">
        <div className="mx-auto max-w-6xl px-4 py-4">
          <div className="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
            <div>
              <div className="inline-flex items-center gap-1.5 rounded-full border border-amber-400/30 bg-amber-400/10 px-3 py-0.5 text-xs font-semibold text-amber-300 mb-1.5">
                <Sparkles className="h-3.5 w-3.5" />
                Mega da Virada — Prêmio Estimado R$ 1 Bilhão
              </div>
              <h1 className="text-xl sm:text-2xl font-bold tracking-tight text-white">
                Gerador & Analisador de Loterias{' '}
                <span className="text-xs font-mono font-medium text-emerald-400 align-middle ml-1 px-2 py-0.5 rounded bg-emerald-500/10 border border-emerald-500/20">
                  Rust + WASM
                </span>
              </h1>
              {stats && (
                <p className="mt-1 text-xs text-slate-400">
                  Base histórica carregada no navegador:{' '}
                  <strong className="text-slate-200">{stats.total_concursos.toLocaleString('pt-BR')}</strong>{' '}
                  concursos (até #{stats.ultimo_concurso} em {stats.ultima_data})
                </p>
              )}
            </div>

            <div className="inline-flex rounded-xl border border-slate-800 bg-slate-900/90 p-1 self-start md:self-auto">
              <button
                type="button"
                onClick={() => setModalidade('mega-sena')}
                className={`rounded-lg px-4 py-2 text-sm font-semibold transition-all cursor-pointer ${
                  isMega
                    ? 'bg-gradient-to-r from-emerald-500 to-emerald-600 text-slate-950 shadow'
                    : 'text-slate-300 hover:text-white'
                }`}
              >
                Mega-Sena
              </button>
              <button
                type="button"
                onClick={() => setModalidade('lotofacil')}
                className={`rounded-lg px-4 py-2 text-sm font-semibold transition-all cursor-pointer ${
                  !isMega
                    ? 'bg-gradient-to-r from-fuchsia-500 to-purple-600 text-white shadow'
                    : 'text-slate-300 hover:text-white'
                }`}
              >
                Lotofácil
              </button>
            </div>
          </div>

          <nav className="mt-4 flex gap-1.5 overflow-x-auto pb-1" aria-label="Ferramentas">
            {tabs.map((tab) => {
              const active = activeTab === tab.id;
              return (
                <button
                  key={tab.id}
                  type="button"
                  onClick={() => handleSelectTab(tab.id)}
                  className={`inline-flex shrink-0 items-center gap-2 rounded-xl px-3.5 py-2 text-sm font-medium transition-colors cursor-pointer ${
                    active
                      ? isMega
                        ? 'bg-emerald-500/15 text-emerald-300 border border-emerald-500/40'
                        : 'bg-fuchsia-500/15 text-fuchsia-300 border border-fuchsia-500/40'
                      : 'text-slate-400 border border-transparent hover:bg-slate-900 hover:text-slate-200'
                  }`}
                >
                  {tab.icon}
                  <span>{tab.label}</span>
                  {tab.count !== undefined && tab.count > 0 && (
                    <span className="rounded-full bg-slate-800 px-1.5 py-0.5 text-[11px] font-semibold text-amber-300">
                      {tab.count}
                    </span>
                  )}
                </button>
              );
            })}
          </nav>
        </div>
      </header>

      <main className="mx-auto max-w-6xl px-4 py-6">
        {loading && (
          <div className="rounded-2xl border border-slate-800 bg-slate-900/50 p-12 text-center space-y-3">
            <div className="mx-auto h-8 w-8 animate-spin rounded-full border-2 border-emerald-400 border-t-transparent" />
            <p className="text-sm text-slate-300">
              Carregando motor Rust/WebAssembly e históricos oficiais…
            </p>
          </div>
        )}

        {!loading && error && (
          <div className="rounded-2xl border border-rose-500/40 bg-rose-950/30 p-6 text-center space-y-3">
            <p className="text-sm font-medium text-rose-200">{error}</p>
            <button
              type="button"
              onClick={() => {
                resetLoteriaEngineCache();
                void loadEngine();
              }}
              className="inline-flex items-center gap-2 rounded-xl bg-rose-500 px-4 py-2 text-sm font-semibold text-white hover:bg-rose-400 cursor-pointer"
            >
              <RefreshCw className="h-4 w-4" />
              Tentar novamente
            </button>
          </div>
        )}

        {!loading && !error && engine && (
          <>
            {activeTab === 'gerador' && (
              <GeradorTab
                engine={engine}
                modalidade={modalidade}
                heuristicInfos={heuristicInfos}
                configs={activeConfigs}
                onConfigsChange={handleConfigsChange}
                savedGames={savedGames}
                onSaveGames={handleSaveBatch}
              />
            )}

            {activeTab === 'verificador' && (
              <VerificadorTab
                engine={engine}
                modalidade={modalidade}
                configs={activeConfigs}
                initialNumbers={verifierSeed}
                onClearInitial={() => setVerifierSeed(null)}
                onSaveGame={(mod, numeros) =>
                  handleSaveBatch([{ modalidade: mod, numeros, origem: 'verificador' }])
                }
              />
            )}

            {activeTab === 'historico' && (
              <HistoricoTab engine={engine} modalidade={modalidade} stats={stats} />
            )}

            {activeTab === 'desdobramento' && (
              <DesdobramentoTab
                engine={engine}
                modalidade={modalidade}
                heuristicInfos={heuristicInfos}
                configs={activeConfigs}
                onConfigsChange={handleConfigsChange}
                savedGames={savedGames}
                onSaveGames={handleSaveBatch}
              />
            )}

            {activeTab === 'salvos' && (
              <MeusJogosTab
                savedGames={savedGames}
                onDelete={(id) => setSavedGames(deleteSavedGame(id))}
                onUpdateNote={(id, nota) => setSavedGames(updateSavedGameNote(id, nota))}
                onClearAll={() => {
                  clearSavedGames();
                  setSavedGames([]);
                }}
                onVerify={handleVerifyFromSaved}
              />
            )}
          </>
        )}
      </main>

      <footer className="mt-12 border-t border-slate-900 py-6 text-center text-xs text-slate-500">
        100% client-side em Astro + Rust/WebAssembly • Seus jogos ficam salvos apenas no seu navegador.
      </footer>
    </div>
  );
}
