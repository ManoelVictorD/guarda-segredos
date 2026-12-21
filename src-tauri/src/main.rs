// Comandos Tauri + modo CLI (`guarda-segredos scan ...`).
//
// Os achados vivem em memória no `AppState`: o front-end recebe só a
// versão serializável de `Finding` — sem o campo `secret`, que é excluído
// da serialização (ver `scanner.rs`). Verificação ao vivo e correção
// consultam o estado pelo `id` do achado, nunca recebem o segredo do front.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use guarda_segredos::cli;
use guarda_segredos::fixer::{self, FixReport};
use guarda_segredos::scanner::{self, Finding, FindingStatus, LiveStatus};
use guarda_segredos::verifier;
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use tauri::State;

struct AppState {
    findings: Mutex<HashMap<String, Finding>>,
    /// Pasta da última varredura — é nela que vivem `.env.example` e
    /// `.gitignore` usados pela correção em 1 clique.
    scan_root: Mutex<Option<String>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            findings: Mutex::new(HashMap::new()),
            scan_root: Mutex::new(None),
        }
    }
}

fn remember(state: &State<AppState>, root: &str, findings: Vec<Finding>) -> Vec<Finding> {
    *state.scan_root.lock().unwrap_or_else(|e| e.into_inner()) = Some(root.to_string());
    let mut map = state.findings.lock().unwrap_or_else(|e| e.into_inner());
    for f in &findings {
        map.insert(f.id.clone(), f.clone());
    }
    findings
}

#[tauri::command]
fn scan_directory(path: String, state: State<AppState>) -> Result<Vec<Finding>, String> {
    let findings = scanner::scan_directory(Path::new(&path))?;
    Ok(remember(&state, &path, findings))
}

/// Limite de commits varridos no histórico por chamada IPC.
/// Sem teto, o front-end (ou qualquer chamador do comando) poderia pedir
/// `git log -p` ilimitado e travar a interface — o scanner já limita o
/// padrão a 500 (ver `scanner.rs`); o teto aqui é a segunda barreira.
const MAX_HISTORY_COMMITS: usize = 5000;

#[tauri::command]
fn scan_history(
    path: String,
    max_commits: Option<usize>,
    state: State<AppState>,
) -> Result<Vec<Finding>, String> {
    let max = max_commits.unwrap_or(500).min(MAX_HISTORY_COMMITS);
    let findings = scanner::scan_history(Path::new(&path), max).map_err(|e| e.to_string())?;
    Ok(remember(&state, &path, findings))
}

#[tauri::command]
fn verify_finding(id: String, state: State<AppState>) -> Result<LiveStatus, String> {
    let mut map = state.findings.lock().unwrap_or_else(|e| e.into_inner());
    let Some(finding) = map.get_mut(&id) else {
        return Err("achado não encontrado (re-escaneie a pasta).".to_string());
    };
    if finding.live == LiveStatus::Manual {
        return Err(
            "a v1 só verifica chaves do GitHub ao vivo. Para os outros provedores, \
             verifique manualmente no painel do provedor e revogue a chave se ela \
             tiver vazado."
                .to_string(),
        );
    }
    let status = verifier::verify_github_token(&finding.secret);
    finding.live = status;
    Ok(status)
}

#[tauri::command]
fn fix_finding(id: String, state: State<AppState>) -> Result<FixReport, String> {
    let root = state
        .scan_root
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default();
    let mut map = state.findings.lock().unwrap_or_else(|e| e.into_inner());
    let Some(finding) = map.get_mut(&id) else {
        return Err("achado não encontrado (re-escaneie a pasta).".to_string());
    };
    let report = fixer::fix_finding(finding, Path::new(&root))?;
    finding.status = FindingStatus::Fixed;
    Ok(report)
}

#[tauri::command]
fn ignore_finding(id: String, reason: String, state: State<AppState>) -> Result<(), String> {
    if reason.trim().is_empty() {
        return Err("informe uma justificativa para ignorar o achado.".to_string());
    }
    if reason.chars().count() > 280 {
        return Err("a justificativa tem no máximo 280 caracteres.".to_string());
    }
    let mut map = state.findings.lock().unwrap_or_else(|e| e.into_inner());
    let Some(finding) = map.get_mut(&id) else {
        return Err("achado não encontrado (re-escaneie a pasta).".to_string());
    };
    finding.status = FindingStatus::Ignored;
    finding.ignore_reason = Some(reason);
    Ok(())
}

#[tauri::command]
fn install_hook(path: String) -> Result<String, String> {
    fixer::install_pre_commit_hook(Path::new(&path))
}

/// Relatório de achados com segredos mascarados — o que é exportado nunca
/// contém um segredo inteiro (o campo `secret` não serializa).
#[derive(Serialize)]
struct Report {
    generated_by: &'static str,
    findings: Vec<Finding>,
}

#[tauri::command]
fn export_report(state: State<AppState>) -> Result<String, String> {
    let map = state.findings.lock().unwrap_or_else(|e| e.into_inner());
    let mut findings: Vec<Finding> = map.values().cloned().collect();
    findings.sort_by(|a, b| a.file.cmp(&b.file).then(a.line.cmp(&b.line)));
    let report = Report {
        generated_by: "guarda-segredos 1.0.0",
        findings,
    };
    serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
}

/// Checagem de atualizacao assinada (ESP-08): o plugin updater confere
/// a assinatura minisign do pacote contra a chave publica embutida no
/// tauri.conf.json antes de instalar; pacote sem assinatura valida e
/// recusado pelo proprio plugin (a verificacao nao pode ser desligada).
/// Sem rede ou sem release nova, falha em silencio e o app segue local.
/// A instalacao so acontece com confirmacao da pessoa na interface
/// (comando `instalar_atualizacao`), nunca automatica em silencio.
#[tauri::command]
async fn verificar_atualizacao(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_updater::UpdaterExt;
    let updater = app.updater().map_err(|e| e.to_string())?;
    match updater.check().await {
        Ok(Some(update)) => Ok(Some(update.version)),
        Ok(None) => Ok(None),
        Err(_) => Ok(None),
    }
}

#[tauri::command]
async fn instalar_atualizacao(app: tauri::AppHandle) -> Result<bool, String> {
    use tauri_plugin_updater::UpdaterExt;
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|e| e.to_string())?;
    match update {
        Some(update) => {
            update
                .download_and_install(|_, _| {}, || {})
                .await
                .map_err(|e| e.to_string())?;
            app.restart();
        }
        None => Ok(false),
    }
}

fn main() {
    // Modo CLI (usado pelo hook de pre-commit): `guarda-segredos scan ...`
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("scan") {
        std::process::exit(cli::run_scan(&args[2..]));
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            use tauri::Manager;
            if let Some(janela) = app.get_webview_window("main") {
                let _ = janela.unminimize();
                let _ = janela.set_focus();
            }
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            verificar_atualizacao,
            instalar_atualizacao,
            scan_directory,
            scan_history,
            verify_finding,
            fix_finding,
            ignore_finding,
            install_hook,
            export_report
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o guarda-segredos");
}
