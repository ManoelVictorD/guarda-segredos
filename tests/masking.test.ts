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
