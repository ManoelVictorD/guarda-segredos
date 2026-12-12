import { describe, expect, it } from "vitest";
import { hidesSecret, maskSecret } from "../src/lib/masking";

describe("maskSecret (front-end — espelha masking.rs)", () => {
  it("mostra só prefixo e sufixo de segredo longo", () => {
    // Segredo falso gerado no teste — nunca um token inteiro no código.
    const secret = `ghp_${"a".repeat(36)}`;
    const masked = maskSecret(secret);
    expect(masked.startsWith("ghp_")).toBe(true);
    expect(masked.endsWith("aaaa")).toBe(true);
    expect(hidesSecret(secret, masked)).toBe(true);
  });

  it("mascara por inteiro segredo curto", () => {
    expect(maskSecret("abc123")).toBe("••••••");
    expect(hidesSecret("abc123", maskSecret("abc123"))).toBe(true);
  });

  it("nunca deixa o segredo inteiro passar", () => {
    const secrets = [
      `AKIA${"A".repeat(16)}`,
      `sk_live_${"a".repeat(24)}`,
      `xoxb-${"1".repeat(12)}-${"2".repeat(13)}-${"A".repeat(22)}`,
    ];
    for (const secret of secrets) {
      expect(hidesSecret(secret, maskSecret(secret))).toBe(true);
    }
  });
});

describe("maskSecret — regressões auditoria 12/12", () => {
  it("segredo de 9 caracteres é mascarado por inteiro", () => {
    expect(maskSecret("123456789")).toBe("••••••••");
  });
  it("segredo de 16 é inteiro; de 17 mostra só as bordas", () => {
    expect(maskSecret("1234567890123456")).toBe("••••••••");
    const masked = maskSecret("12345678901234567");
    expect(masked.startsWith("1234")).toBe(true);
    expect(masked.endsWith("4567")).toBe(true);
  });
});
