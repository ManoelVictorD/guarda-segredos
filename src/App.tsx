import AvisoAtualizacao from "./components/AvisoAtualizacao";
import { invoke } from "@tauri-apps/api/core";
import { useCallback, useState } from "react";
import FindingsTable from "./components/FindingsTable";
import type { Finding, LiveStatus } from "./lib/types";

interface FixReport {
  file: string;
  backup: string;
  env_var: string;
  placeholder: string;
  gitignore_suggestion: string | null;
  message: string;
}

const HOME_HINT =
  typeof navigator !== "undefined" && navigator.platform.includes("Win")
    ? "Ex.: C:\\Users\\voce\\projetos\\meu-app"
    : "Ex.: /home/voce/projetos/meu-app";

export default function App() {
  const [path, setPath] = useState("");
  const [findings, setFindings] = useState<Finding[]>([]);
  const [scanning, setScanning] = useState(false);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");
  const [ignoreReason, setIgnoreReason] = useState("");

  const runScan = useCallback(
    async (history: boolean) => {
      if (!path.trim()) {
        setError("Informe a pasta a escanear.");
        return;
      }
      setScanning(true);
      setError("");
      setMessage("");
      try {
        const result = await invoke<Finding[]>(
          history ? "scan_history" : "scan_directory",
          history ? { path: path.trim(), maxCommits: 500 } : { path: path.trim() },
        );
        setFindings(result);
        setMessage(
          result.length === 0
            ? "Nenhum segredo encontrado. Bom trabalho — continue assim."
            : `${result.length} segredo(s) encontrado(s). Revise a lista abaixo.`,
        );
      } catch (e) {
        setError(`Falha na varredura: ${String(e)}`);
      } finally {
        setScanning(false);
      }
    },
    [path],
  );

  const verify = useCallback(async (finding: Finding) => {
    setBusyId(finding.id);
    setError("");
    try {
      const status = await invoke<LiveStatus>("verify_finding", { id: finding.id });
      setFindings((prev) =>
        prev.map((f) => (f.id === finding.id ? { ...f, live: status } : f)),
      );
      if (status === "alive") {
        setMessage(
          "A chave está VIVA no GitHub. Revogue-a agora no painel do GitHub e depois corrija o arquivo.",
        );
      } else if (status === "dead") {
        setMessage("A chave está morta (revogada ou inválida). Corrija o arquivo mesmo assim — o vazamento continua no histórico.");
      } else {
        setMessage("Não foi possível confirmar o status (rede ou GitHub indisponível). Tente de novo.");
      }
    } catch (e) {
      setError(`Verificação falhou: ${String(e)}`);
    } finally {
      setBusyId(null);
    }
  }, []);

  const fix = useCallback(async (finding: Finding) => {
    setBusyId(finding.id);
    setError("");
    try {
      const report = await invoke<FixReport>("fix_finding", { id: finding.id });
      setFindings((prev) =>
        prev.map((f) => (f.id === finding.id ? { ...f, status: "fixed" } : f)),
      );
      setMessage(
        `${report.message}${report.gitignore_suggestion ? ` ${report.gitignore_suggestion}` : ""}`,
      );
    } catch (e) {
      setError(`Correção falhou: ${String(e)}`);
    } finally {
      setBusyId(null);
    }
  }, []);

  const ignore = useCallback(
    async (finding: Finding) => {
      if (!ignoreReason.trim()) {
        setError("Escreva a justificativa no campo “Por que ignorar?” antes de ignorar um achado.");
        return;
      }
      setBusyId(finding.id);
      setError("");
      try {
        await invoke("ignore_finding", { id: finding.id, reason: ignoreReason.trim() });
        setFindings((prev) =>
          prev.map((f) =>
            f.id === finding.id
              ? { ...f, status: "ignored", ignore_reason: ignoreReason.trim() }
              : f,
          ),
        );
        setIgnoreReason("");
        setMessage("Achado ignorado com justificativa registrada.");
      } catch (e) {
        setError(`Falha ao ignorar: ${String(e)}`);
      } finally {
        setBusyId(null);
      }
    },
    [ignoreReason],
  );

  const installHook = useCallback(async () => {
    if (!path.trim()) {
      setError("Informe a pasta do repositório Git para instalar o hook.");
      return;
    }
    setError("");
    try {
      const msg = await invoke<string>("install_hook", { path: path.trim() });
      setMessage(msg);
    } catch (e) {
      setError(`Falha ao instalar o hook: ${String(e)}`);
    }
  }, [path]);

  const exportReport = useCallback(async () => {
    setError("");
    try {
      const json = await invoke<string>("export_report");
      const blob = new Blob([json], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "guarda-segredos-relatorio.json";
      a.click();
      URL.revokeObjectURL(url);
      setMessage("Relatório exportado (com segredos mascarados — nenhum valor inteiro sai daqui).");
    } catch (e) {
      setError(`Falha ao exportar: ${String(e)}`);
    }
  }, []);

  return (
    <main className="app" aria-busy={scanning}>
      <AvisoAtualizacao />
      <header>
        <div className="brand">
          <span className="vault-mark" aria-hidden="true" />
          <div>
            <p className="eyebrow">Cofre // Terminal de varredura</p>
            <h1>
              Guarda<span className="h1-lime">-</span>Segredos
            </h1>
          </div>
        </div>
        <p className="tagline">
          Pegue a chave vazada <strong>antes</strong> do push — não depois.
        </p>
        <ul className="chips" aria-label="Garantias">
          <li className="chip chip-secure">100% local</li>
          <li className="chip">Nada sai da sua máquina</li>
          <li className="chip">Segredos sempre mascarados</li>
        </ul>
      </header>

      <section className="scan-box" aria-label="Varredura">
        <div className="panel-head">
          <h2>› Varredura</h2>
          <span className="panel-meta">local · sem rede</span>
        </div>
        <label htmlFor="path">Pasta do projeto</label>
        <input
          id="path"
          type="text"
          value={path}
          onChange={(e) => setPath(e.target.value)}
          placeholder={HOME_HINT}
          spellCheck={false}
        />
        <div className="buttons">
          <button type="button" className="btn" disabled={scanning} onClick={() => void runScan(false)}>
            {scanning ? "Escaneando…" : "Escanear pasta"}
          </button>
          <button type="button" className="btn" disabled={scanning} onClick={() => void runScan(true)}>
            Escanear histórico Git
          </button>
          <button type="button" className="btn btn-ghost" onClick={() => void installHook()}>
            Instalar hook de pre-commit
          </button>
          <button type="button" className="btn btn-ghost" onClick={() => void exportReport()} disabled={findings.length === 0}>
            Exportar relatório (JSON)
          </button>
        </div>
        <p className="term-line" role="status" aria-live="polite">
          {scanning
            ? `carregando — escaneando ${path.trim() || "…"}`
            : findings.length > 0
              ? `varredura concluída — ${findings.length} achado(s)`
              : "aguardando pasta — digite o caminho e escaneie"}
          <span className="cursor" aria-hidden="true" />
        </p>
        <p className="hint">
          A varredura respeita o <code>.gitignore</code> e pula <code>target/</code>,{" "}
          <code>node_modules/</code> e arquivos binários. O histórico Git é varrido
          nos últimos 500 commits. Nada sai da sua máquina — exceto a verificação
          ao vivo do GitHub, que só acontece quando você clica em “Verificar”.
        </p>
      </section>

      {error && (
        <p className="alert alert-error" role="alert">
          {error}
        </p>
      )}
      {message && <p className="alert alert-ok" role="status">{message}</p>}

      <section className="ignore-box" aria-label="Ignorar com justificativa">
        <div className="panel-head">
          <h2>› Ignorar com justificativa</h2>
          <span className="panel-meta">registrado</span>
        </div>
        <label htmlFor="ignore-reason">Por que ignorar? (justificativa registrada)</label>
        <input
          id="ignore-reason"
          type="text"
          value={ignoreReason}
          onChange={(e) => setIgnoreReason(e.target.value)}
          placeholder="Ex.: falso positivo — é o token de exemplo da documentação"
          maxLength={280}
        />
      </section>

      <FindingsTable findings={findings} busyId={busyId} onVerify={(f) => void verify(f)} onFix={(f) => void fix(f)} onIgnore={(f) => void ignore(f)} />

      <footer>
        <span className="foot-label">◆ Segurança</span>
        <p>
          Segurança: o segredo nunca aparece inteiro nesta tela, em logs ou no
          relatório exportado — só prefixo e sufixo. A correção faz backup{" "}
          <code>.bak</code> antes de reescrever. Achados do histórico Git não
          são reescritos automaticamente: gire a chave e limpe o histórico com{" "}
          <code>git filter-repo</code>.
        </p>
      </footer>
    </main>
  );
}
