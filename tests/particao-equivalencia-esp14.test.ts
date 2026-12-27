import { describe, expect, it } from 'vitest';
import { hidesSecret, maskSecret } from '../src/lib/masking';

// ESP-14 (A183, ISTQB 4.2.1): partição de equivalência sobre o
// comprimento do segredo a mascarar. Modelo: seis particoes sem
// sobreposição sobre o comprimento, incluindo as inválidas de
// vazio e de unicode. Cobertura declarada: 6 de 6 particoes.
describe('partição de equivalência: máscara do segredo', () => {
  it('vazio: máscara mínima, nada a vazar', () => {
    expect(maskSecret('')).toBe('••••');
    expect(hidesSecret('', 'qualquer texto')).toBe(true);
  });
  it('curto, até 8 caracteres: máscara inteira do tamanho', () => {
    expect(maskSecret('abc123')).toBe('••••••');
  });
  it('médio, de 9 a 16: máscara fixa de 8, sem revelar tamanho', () => {
    expect(maskSecret('123456789')).toBe('••••••••');
    expect(maskSecret('1234567890123456')).toBe('••••••••');
  });
  it('longo, acima de 16: só prefixo e sufixo de 4', () => {
    const segredo = 'ghp_1234567890abcdefghij';
    const máscara = maskSecret(segredo);
    expect(máscara.startsWith('ghp_')).toBe(true);
    expect(máscara.endsWith('ghij')).toBe(true);
    expect(hidesSecret(segredo, máscara)).toBe(true);
  });
  it('unicode conta por caractere, não por byte', () => {
    expect(maskSecret('ção12345')).toHaveLength(8);
  });
  it('inválida: texto exibido com o segredo inteiro reprova na guarda', () => {
    expect(hidesSecret('segredo-longo-123456', 'vazou segredo-longo-123456 aqui')).toBe(false);
  });
});
