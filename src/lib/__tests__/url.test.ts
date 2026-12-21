import { describe, expect, it } from 'vitest';
import { resolveAssetUrl } from '../url';

describe('resolveAssetUrl', () => {
  it('resolves against root base URL', () => {
    expect(resolveAssetUrl('/', 'data/mega-sena.json')).toBe('/data/mega-sena.json');
  });

  it('resolves against GitHub Pages subpath without trailing slash', () => {
    expect(resolveAssetUrl('/mega-da-virada-generator', 'data/mega-sena.json')).toBe(
      '/mega-da-virada-generator/data/mega-sena.json'
    );
  });

  it('normalizes double slashes when both base and path have slashes', () => {
    expect(resolveAssetUrl('/mega-da-virada-generator/', '/data/mega-sena.json')).toBe(
      '/mega-da-virada-generator/data/mega-sena.json'
    );
  });
});
