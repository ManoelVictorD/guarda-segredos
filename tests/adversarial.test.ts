import { describe, expect, it } from "vitest";
import { hidesSecret, maskSecret } from "../src/lib/masking";

/**
 * Teste adversário do mascaramento no front-end (A21, baseline v2.3,
 * 2026-12-07). O front-end NUNCA recebe o segredo inteiro — só o
 * `masked` — mas esta camada é defesa em profundidade: se um valor
 * bruto chegar por engano a um componente, nada do que for renderizado
 * pode conter o segredo inteiro. Segredos falsos, gerados no teste.
 */
describe("maskSecret adversário", () => {
  it("segredo vazio e de 1 caractere não vazam", () => {
    expect(maskSecret("")).toBe("••••");
    expect(maskSecret("x")).toBe("••••");
    expect(hidesSecret("", maskSecret(""))).toBe(true);
  });

  it("limite de 16/17 caracteres: até 16 mascara tudo, 17 mostra as pontas", () => {
    // Auditoria 12/12: 4+4 de um segredo de 9 revelava 8 de 9.
    expect(maskSecret("12345678")).toBe("••••••••");
    expect(maskSecret("123456789")).toBe("••••••••");
    const seventeen = maskSecret("12345678901234567");
    expect(seventeen.startsWith("1234")).toBe(true);
    expect(seventeen.endsWith("4567")).toBe(true);
    expect(hidesSecret("12345678901234567", seventeen)).toBe(true);
  });

  it("segredo com emoji não vaza (contagem por caractere, não byte)", () => {
    const secret = `tok_${"a".repeat(20)}😀${"b".repeat(20)}`;
    const masked = maskSecret(secret);
    expect(hidesSecret(secret, masked)).toBe(true);
    expect(masked).not.toContain(secret);
  });

  it("segredo muito longo (10 mil caracteres) não vaza nem estoura", () => {
    const secret = `sk_live_${"a".repeat(10000)}`;
    const masked = maskSecret(secret);
    // Miolo fixo: o mascarado não revela nem o comprimento exato.
    expect(masked.length).toBe(12);
    expect(hidesSecret(secret, masked)).toBe(true);
  });

  it("segredo com quebra de linha não vaza inteiro", () => {
    const secret = `chave_${"a".repeat(20)}\n${"b".repeat(20)}`;
    expect(hidesSecret(secret, maskSecret(secret))).toBe(true);
  });

  it("segredo que já é só bullets: documenta o limite da guarda", () => {
    // Se o "segredo" fosse literalmente "••••", o mascarado seria igual
    // a ele e o hidesSecret devolveria false. Na prática, segredos reais
    // nunca são só bullets — o caso é documentado, não corrigido.
    expect(hidesSecret("••••", maskSecret("••••"))).toBe(false);
  });

  it("propriedade: nenhum segredo gerado vaza pelo mascarado", () => {
    const prefixes = ["ghp_", "AKIA", "sk_live_", "xoxb-", "npm_"];
    for (const prefix of prefixes) {
      for (const len of [9, 12, 20, 40, 64]) {
        const secret = prefix + "q".repeat(len);
        expect(hidesSecret(secret, maskSecret(secret))).toBe(true);
      }
    }
  });
});
