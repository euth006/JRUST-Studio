#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod atualiza;
mod compila;
mod converte;
mod github;
mod jogo;
mod modelo;
mod plugin;
mod projeto;
mod salvar;
mod traduz;

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::Manager;

/// A tela avisa quando há texto sem salvar. Só nesse caso fechar a janela pergunta antes.
#[derive(Default)]
struct SemSalvar(AtomicBool);

#[tauri::command]
fn app_suja(on: bool, s: tauri::State<'_, SemSalvar>) {
    s.0.store(on, Ordering::Relaxed);
}

#[tauri::command]
fn app_fecha(app: tauri::AppHandle) {
    app.exit(0);
}

fn main() {
    tauri::Builder::default()
        // abrir de novo só traz para a frente a janela que já existe
        .plugin(tauri_plugin_single_instance::init(|app, _args, _pasta| {
            if let Some(janela) = app.get_webview_window("main") {
                let _ = janela.unminimize();
                let _ = janela.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let pasta = app.path().app_config_dir()?;
            // JRUST_RAIZ troca a pasta de trabalho, útil para testar sem mexer em Documentos
            let raiz = projeto::Raiz(match std::env::var_os("JRUST_RAIZ") {
                Some(p) => p.into(),
                None => app.path().document_dir()?.join("JRUST Studio"),
            });
            app.manage(plugin::Plugins::novo(raiz.clone(), pasta.clone()));
            app.manage(raiz);
            app.manage(SemSalvar::default());
            app.manage(jogo::Jogos::default());
            app.manage(compila::Obras::default());
            app.manage(github::Conta::nova(pasta));
            app.manage(atualiza::Atualizador::default());
            Ok(())
        })
        // arquivos arrastados do Explorador: só os caminhos vão para a tela
        .on_window_event(|janela, evento| {
            let Some(w) = janela.app_handle().get_webview_window(janela.label()) else { return };
            if let tauri::WindowEvent::CloseRequested { api, .. } = evento {
                if janela.state::<SemSalvar>().0.load(Ordering::Relaxed) {
                    api.prevent_close();
                    let _ = w.eval("querFechar()");
                }
                return;
            }
            let tauri::WindowEvent::DragDrop(e) = evento else { return };
            let js = match e {
                tauri::DragDropEvent::Enter { .. } => "arrasta(true)".to_string(),
                tauri::DragDropEvent::Leave => "arrasta(false)".to_string(),
                tauri::DragDropEvent::Drop { paths, .. } => {
                    let l: Vec<_> = paths.iter().map(|p| p.to_string_lossy()).collect();
                    format!("arrasta(false);soltou({})", serde_json::to_string(&l).unwrap_or_else(|_| "[]".into()))
                }
                _ => return,
            };
            let _ = w.eval(js);
        })
        .invoke_handler(tauri::generate_handler![
            app_suja,
            app_fecha,
            github::gh_estado,
            github::gh_config,
            github::gh_codigo,
            github::gh_espera,
            github::gh_cancela,
            github::gh_repos,
            github::gh_ligado,
            github::gh_prepara,
            github::gh_salva,
            github::gh_sair,
            github::gh_abre,
            atualiza::up_ve,
            atualiza::up_anda,
            atualiza::up_baixa,
            atualiza::up_instala,
            projeto::pr_escolhe,
            projeto::pr_abre,
            projeto::pr_lista,
            projeto::pr_ve,
            projeto::pr_marca,
            projeto::pr_le,
            projeto::pr_grava,
            projeto::pr_exemplo,
            projeto::pr_gera,
            projeto::pr_hmod,
            projeto::pr_rust,
            projeto::pr_classe,
            projeto::pr_java,
            projeto::pr_mapa,
            projeto::pr_modelos,
            compila::cp_abre,
            compila::cp_ve,
            compila::cp_para,
            jogo::jg_versoes,
            jogo::jg_abre,
            jogo::jg_ve,
            jogo::jg_para,
            jogo::jg_pasta,
            jogo::jg_launcher,
            jogo::jg_launchers,
            projeto::pr_abre_em,
            projeto::pr_mostra,
            projeto::pr_solto,
            projeto::pr_traz,
            projeto::pr_mostra_raiz,
            projeto::pr_apaga,
            projeto::pr_restaura,
            projeto::pr_esvazia,
            projeto::pr_renomeia,
            projeto::pr_duplica,
            projeto::pr_importa,
            projeto::pr_novo,
            projeto::pr_move,
            projeto::pr_tira,
            projeto::pr_devolve,
            projeto::pr_busca,
            plugin::pl_instala,
            plugin::pl_lista,
            plugin::pl_prontos,
            plugin::pl_pronto,
            plugin::pl_liga,
            plugin::pl_parados,
            plugin::pl_para,
            plugin::pl_cria,
            plugin::pl_roda,
            plugin::pl_abre_em
        ])
        .build(tauri::generate_context!())
        .expect("o JRUST Studio não conseguiu abrir")
        .run(|app, evento| {
            if let tauri::RunEvent::Exit = evento {
                app.state::<plugin::Plugins>().para_todos();
                app.state::<compila::Obras>().para_todas();
            }
        });
}
