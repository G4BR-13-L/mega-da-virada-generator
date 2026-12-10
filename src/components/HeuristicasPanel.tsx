import React from 'react';
import type { HeuristicConfig, HeuristicInfo, Modalidade } from '../lib/types';

interface HeuristicasPanelProps {
  modalidade: Modalidade;
  infos: HeuristicInfo[];
  configs: HeuristicConfig[];
  onChange: (next: HeuristicConfig[]) => void;
}

export const HeuristicasPanel: React.FC<HeuristicasPanelProps> = ({
  modalidade,
  infos,
  configs,
  onChange,
}) => {
  const minTol = modalidade === 'mega-sena' ? 3 : 11;
  const maxTol = modalidade === 'mega-sena' ? 6 : 15;

  const getConfig = (info: HeuristicInfo): HeuristicConfig => {
    const found = configs.find((c) => c.id === info.id);
    if (found) return found;
    return {
      id: info.id,
      enabled: info.enabled,
      tolerancia: info.tolerancia_padrao ?? undefined,
    };
  };

  const updateHeuristic = (id: string, patch: Partial<HeuristicConfig>) => {
    const next = infos.map((info) => {
      const current = getConfig(info);
      if (info.id === id) {
        return { ...current, ...patch };
      }
      return current;
    });
    onChange(next);
  };

  const toggleAll = (enabled: boolean) => {
    const next = infos.map((info) => ({
      ...getConfig(info),
      enabled,
    }));
    onChange(next);
  };

  const accentToggle =
    modalidade === 'mega-sena' ? 'bg-emerald-500' : 'bg-fuchsia-500';

  return (
    <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4 space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 className="text-sm font-semibold text-slate-100">
            Pipeline de Heurísticas (Rust/ECS)
          </h3>
          <p className="text-xs text-slate-400">
            Ative ou desative filtros estatísticos aplicados na validação
          </p>
        </div>
        <div className="flex gap-2 text-xs">
          <button
            type="button"
            onClick={() => toggleAll(true)}
            className="rounded-lg border border-slate-700 px-2.5 py-1 text-slate-300 hover:bg-slate-800 cursor-pointer"
          >
            Ativar todas
          </button>
          <button
            type="button"
            onClick={() => toggleAll(false)}
            className="rounded-lg border border-slate-700 px-2.5 py-1 text-slate-400 hover:bg-slate-800 cursor-pointer"
          >
            Desativar todas
          </button>
        </div>
      </div>

      <div className="grid gap-2.5 sm:grid-cols-2">
        {infos.map((info) => {
          const cfg = getConfig(info);
          const hasTolerance = info.tolerancia_padrao !== null;

          return (
            <div
              key={info.id}
              className={`rounded-xl border p-3 transition-colors ${
                cfg.enabled
                  ? 'border-slate-700 bg-slate-950/70'
                  : 'border-slate-800/70 bg-slate-950/30 opacity-65'
              }`}
            >
              <div className="flex items-start justify-between gap-3">
                <div className="min-w-0">
                  <p className="text-sm font-medium text-slate-100">{info.name}</p>
                  <p className="mt-0.5 text-xs text-slate-400 leading-relaxed">
                    {info.description}
                  </p>
                </div>
                <button
                  type="button"
                  role="switch"
                  aria-checked={cfg.enabled}
                  aria-label={`Alternar heurística ${info.name}`}
                  onClick={() => updateHeuristic(info.id, { enabled: !cfg.enabled })}
                  className={`relative inline-flex h-6 w-11 shrink-0 items-center rounded-full transition-colors cursor-pointer ${
                    cfg.enabled ? accentToggle : 'bg-slate-700'
                  }`}
                >
                  <span
                    className={`inline-block h-4 w-4 transform rounded-full bg-white transition-transform ${
                      cfg.enabled ? 'translate-x-6' : 'translate-x-1'
                    }`}
                  />
                </button>
              </div>

              {hasTolerance && cfg.enabled && (
                <div className="mt-3 flex items-center justify-between gap-2 border-t border-slate-800 pt-2.5 text-xs">
                  <label htmlFor={`tol-${info.id}`} className="text-slate-300">
                    Rejeitar a partir de N acertos históricos:
                  </label>
                  <input
                    id={`tol-${info.id}`}
                    type="number"
                    min={minTol}
                    max={maxTol}
                    value={cfg.tolerancia ?? info.tolerancia_padrao ?? minTol}
                    onChange={(e) => {
                      const v = Number.parseInt(e.target.value, 10);
                      if (!Number.isNaN(v)) {
                        updateHeuristic(info.id, {
                          tolerancia: Math.max(minTol, Math.min(maxTol, v)),
                        });
                      }
                    }}
                    className="w-16 rounded-lg border border-slate-700 bg-slate-900 px-2 py-1 text-center font-semibold text-amber-300 focus:border-amber-400 focus:outline-none"
                  />
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
};
