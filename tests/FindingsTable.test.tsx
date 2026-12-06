import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import FindingsTable from "../src/components/FindingsTable";
import type { Finding } from "../src/lib/types";

const finding: Finding = {
  id: "config.js:1:github-pat",
  file: "config.js",
  line: 1,
  column: 15,
  rule_id: "github-pat",
  rule_name: "Token pessoal do GitHub (clássico)",
  provider: "github",
  // Só o trecho mascarado — o componente nunca recebe o segredo inteiro.
  masked: "ghp_••••…aaaa",
  severity: "high",
  live: "unknown",
  status: "pending",
  ignore_reason: null,
  commit: null,
};

describe("FindingsTable", () => {
  it("renderiza o achado com o trecho mascarado", () => {
    render(
      <FindingsTable
        findings={[finding]}
        busyId={null}
        onVerify={vi.fn()}
        onFix={vi.fn()}
        onIgnore={vi.fn()}
      />,
    );
    expect(screen.getByText("config.js")).toBeInTheDocument();
    expect(screen.getByText("ghp_••••…aaaa")).toBeInTheDocument();
    expect(screen.getByText("Token pessoal do GitHub (clássico)")).toBeInTheDocument();
    expect(screen.getByText("Não verificada")).toBeInTheDocument();
    expect(screen.getByText("Verificar")).toBeInTheDocument();
    expect(screen.getByText("Corrigir")).toBeInTheDocument();
    expect(screen.getByText("Ignorar")).toBeInTheDocument();
  });

  it("não oferece corrigir achado do histórico Git", () => {
    render(
      <FindingsTable
        findings={[{ ...finding, commit: "abc123def456" }]}
        busyId={null}
        onVerify={vi.fn()}
        onFix={vi.fn()}
        onIgnore={vi.fn()}
      />,
    );
    expect(screen.queryByText("Corrigir")).not.toBeInTheDocument();
    expect(screen.getByText(/git filter-repo/)).toBeInTheDocument();
  });

  it("mostra estado vazio quando não há achados", () => {
    render(
      <FindingsTable
        findings={[]}
        busyId={null}
        onVerify={vi.fn()}
        onFix={vi.fn()}
        onIgnore={vi.fn()}
      />,
    );
    expect(screen.getByText(/Nenhum achado ainda/)).toBeInTheDocument();
  });

  it("marca chave viva com destaque de urgência", () => {
    render(
      <FindingsTable
        findings={[{ ...finding, live: "alive" }]}
        busyId={null}
        onVerify={vi.fn()}
        onFix={vi.fn()}
        onIgnore={vi.fn()}
      />,
    );
    expect(screen.getByText("Viva — revogue já!")).toBeInTheDocument();
  });
});
