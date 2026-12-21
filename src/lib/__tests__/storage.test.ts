import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
  STORAGE_KEY,
  clearSavedGames,
  deleteSavedGame,
  loadSavedGames,
  saveGames,
  updateSavedGameNote,
} from '../storage';

function createMemoryStorage(): Storage {
  const store = new Map<string, string>();
  return {
    get length() {
      return store.size;
    },
    clear() {
      store.clear();
    },
    getItem(key: string) {
      return store.has(key) ? store.get(key)! : null;
    },
    key(index: number) {
      return Array.from(store.keys())[index] ?? null;
    },
    removeItem(key: string) {
      store.delete(key);
    },
    setItem(key: string, value: string) {
      store.set(key, String(value));
    },
  };
}

describe('storage', () => {
  beforeEach(() => {
    vi.restoreAllMocks();
    Object.defineProperty(globalThis, 'localStorage', {
      value: createMemoryStorage(),
      configurable: true,
      writable: true,
    });
  });

  it('saves, deduplicates, updates note, deletes, and clears games', () => {
    const r1 = saveGames([
      { modalidade: 'mega-sena', numeros: [58, 4, 22, 15, 47, 33], origem: 'gerado' },
      { modalidade: 'mega-sena', numeros: [4, 15, 22, 33, 47, 58], origem: 'gerado' },
    ]);
    expect(r1.error).toBeUndefined();
    expect(r1.saved).toHaveLength(1);
    expect(r1.saved[0].numeros).toEqual([4, 15, 22, 33, 47, 58]);

    const updated = updateSavedGameNote(r1.saved[0].id, 'Mega da Virada');
    expect(updated[0].nota).toBe('Mega da Virada');

    const afterDelete = deleteSavedGame(r1.saved[0].id);
    expect(afterDelete).toHaveLength(0);

    saveGames([
      {
        modalidade: 'lotofacil',
        numeros: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        origem: 'verificador',
      },
    ]);
    clearSavedGames();
    expect(loadSavedGames()).toEqual([]);
  });

  it('recovers cleanly from corrupted JSON in localStorage', () => {
    localStorage.setItem(STORAGE_KEY, '{broken json');
    expect(loadSavedGames()).toEqual([]);
  });

  it('returns an error message without throwing on QuotaExceededError', () => {
    vi.spyOn(globalThis.localStorage, 'setItem').mockImplementation(() => {
      throw new DOMException('Quota exceeded', 'QuotaExceededError');
    });
    const res = saveGames([
      { modalidade: 'mega-sena', numeros: [1, 2, 3, 4, 5, 6], origem: 'gerado' },
    ]);
    expect(res.error).toContain('CSV');
  });
});
