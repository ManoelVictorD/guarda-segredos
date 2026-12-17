// Regressão AUD-04 (auditoria especializada 17/12/2026): axe serious
// color-contrast 3,78:1 no .panel-meta (#737373 sobre #171717).
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

describe("auditoria especializada 17/12 — contraste", () => {
  it("--faint tem contraste AA sobre o painel escuro", () => {
    const css = readFileSync("src/index.css", "utf8");
    expect(css).toContain("--faint: #a3a3a3");
    expect(css).not.toContain("--faint: #737373");
  });
});
