//! Impressão do folheto em uma WebView separada da interface: sem IPC, sem
//! scripts do documento, sem armazenamento e, pela CSP do compositor, sem rede.
use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering},
};
use tauri::{
    AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder, http, ipc::Response,
    webview::PageLoadEvent,
};

/// Última composição, servida pelo protocolo `folio:` à prévia e à janela de
/// impressão nas plataformas sem PDF direto. Não entra no projeto.
#[derive(Default)]
pub struct Composed(Mutex<String>);

const PAGE: &str = if cfg!(windows) {
    "http://folio.localhost/"
} else {
    "folio://localhost/"
};

pub fn serve(app: &AppHandle) -> http::Response<Vec<u8>> {
    let html = app.state::<Composed>().0.lock().map(|h| h.clone()).unwrap_or_default();
    let mut response = http::Response::new(html.into_bytes());
    response.headers_mut().insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static("text/html; charset=utf-8"),
    );
    response
}

/// Guarda a composição e devolve o endereço dela.
#[tauri::command]
pub fn folio_page(composed: State<'_, Composed>, html: String) -> Result<String, String> {
    if html.len() > 24 * 1024 * 1024 {
        return Err("O folheto ficou grande demais para imprimir.".into());
    }
    *composed.0.lock().map_err(|e| e.to_string())? = html;
    Ok(PAGE.into())
}

/// Abre a composição numa janela própria e chama o diálogo de impressão do
/// sistema. Assíncrono: criar janela num comando síncrono trava o WebView2.
#[tauri::command]
pub async fn folio_print_dialog(app: AppHandle) -> Result<(), String> {
    static WINDOWS: AtomicU32 = AtomicU32::new(0);
    for (label, window) in app.webview_windows() {
        if label.starts_with("folheto-") {
            let _ = window.close();
        }
    }
    let label = format!("folheto-{}", WINDOWS.fetch_add(1, Ordering::Relaxed));
    let url = PAGE.parse().map_err(|_| "Endereço do folheto inválido.".to_string())?;
    WebviewWindowBuilder::new(&app, label, WebviewUrl::CustomProtocol(url))
        .title("Notker")
        .inner_size(900.0, 800.0)
        .on_page_load(|window, payload| {
            if payload.event() == PageLoadEvent::Finished {
                // Os scripts do documento são bloqueados; espera fixa pelas fontes.
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(1500));
                    let _ = window.print();
                });
            }
        })
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn folio_pdf(
    app: AppHandle,
    html: String,
    paper: String,
    margin: u32,
) -> Result<Response, String> {
    if html.len() > 24 * 1024 * 1024 {
        return Err("O folheto ficou grande demais para imprimir.".into());
    }
    if !matches!(paper.as_str(), "A4" | "A5") || !(5..=30).contains(&margin) {
        return Err("Papel ou margem do folheto inválidos.".into());
    }
    print(app, html, paper == "A4", f64::from(margin))
        .await
        .map(Response::new)
}

#[cfg(not(target_os = "linux"))]
async fn print(_: AppHandle, _: String, _: bool, _: f64) -> Result<Vec<u8>, String> {
    Err("A prévia do folheto ainda só funciona no Linux.".into())
}

#[cfg(target_os = "linux")]
async fn print(app: AppHandle, html: String, a4: bool, margin: f64) -> Result<Vec<u8>, String> {
    use std::{sync::mpsc, time::Duration};
    // Pasta nova e privada a cada impressão.
    let folder = std::env::temp_dir().join(format!(
        "notker-folheto-{}-{}",
        std::process::id(),
        std::time::UNIX_EPOCH
            .elapsed()
            .map_err(|e| e.to_string())?
            .as_nanos()
    ));
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&folder)
            .map_err(|e| e.to_string())?;
    }
    let output = folder.join("folheto.pdf");
    let (sender, receiver) = mpsc::channel();
    let target = output.clone();
    // O GTK só pode ser usado na thread principal.
    let started = app.run_on_main_thread(move || linux::start(&html, a4, margin, &target, sender));
    let result = match started {
        Err(error) => Err(error.to_string()),
        Ok(()) => tauri::async_runtime::spawn_blocking(move || {
            receiver
                .recv_timeout(Duration::from_secs(120))
                .map_err(|_| "A impressão do folheto não terminou.".to_string())?
        })
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r),
    };
    let bytes = result.and_then(|()| std::fs::read(&output).map_err(|e| e.to_string()));
    let _ = std::fs::remove_dir_all(&folder);
    bytes
}

#[cfg(target_os = "linux")]
mod linux {
    use gtk::{glib, prelude::*};
    use std::{cell::RefCell, path::Path, rc::Rc, sync::mpsc::Sender};
    use javascriptcore::ValueExt;
    use webkit2gtk::{
        HardwareAccelerationPolicy, LoadEvent, PrintOperation, PrintOperationExt, SettingsExt, WebContext, WebView,
        WebViewExt,
    };

    type Done = Sender<Result<(), String>>;
    /// Mantém a janela oculta viva até a primeira resposta.
    type Pending = Rc<RefCell<Option<(gtk::OffscreenWindow, Done)>>>;

    fn finish(pending: &Pending, result: Result<(), String>) {
        let Some((window, done)) = pending.borrow_mut().take() else {
            return;
        };
        let _ = done.send(result);
        // Fora do sinal em andamento.
        glib::idle_add_local_once(move || unsafe { window.destroy() });
    }

    pub fn start(html: &str, a4: bool, margin: f64, output: &Path, done: Done) {
        let uri = match glib::filename_to_uri(output, None) {
            Ok(uri) => uri,
            Err(error) => {
                let _ = done.send(Err(error.to_string()));
                return;
            }
        };
        let context = WebContext::new_ephemeral();
        let view = WebView::with_context(&context);
        if let Some(settings) = WebViewExt::settings(&view) {
            settings.set_enable_javascript_markup(false);
            settings.set_print_backgrounds(true);
            // Sem isto o WebKitGTK aborta o processo em janela fora da tela.
            settings.set_hardware_acceleration_policy(HardwareAccelerationPolicy::Never);
        }
        let window = gtk::OffscreenWindow::new();
        window.set_default_size(if a4 { 794 } else { 559 }, 720);
        window.add(&view);
        let pending: Pending = Rc::new(RefCell::new(Some((window.clone(), done))));

        let failed = pending.clone();
        view.connect_load_failed(move |_, _, _, error| {
            finish(&failed, Err(error.to_string()));
            true
        });
        let loaded = pending.clone();
        view.connect_load_changed(move |view, event| {
            if event != LoadEvent::Finished {
                return;
            }
            // As fontes em data: podem terminar depois do carregamento.
            let (view, pending, uri) = (view.clone(), loaded.clone(), uri.clone());
            wait_fonts(view, a4, margin, uri, pending, 0);
        });
        window.show_all();
        view.load_html(html, None);
    }

    fn wait_fonts(view: WebView, a4: bool, margin: f64, uri: glib::GString, pending: Pending, attempt: u32) {
        glib::timeout_add_local_once(std::time::Duration::from_millis(100), move || {
            let ready = view.clone();
            view.evaluate_javascript(
                "document.fonts.status === 'loaded'",
                None,
                None,
                gtk::gio::Cancellable::NONE,
                move |result| match result {
                    Ok(value) if value.to_boolean() => print(&ready, a4, margin, &uri, &pending),
                    _ if attempt < 600 => {
                        wait_fonts(ready, a4, margin, uri, pending, attempt + 1);
                    }
                    _ => finish(&pending, Err("As fontes do folheto não carregaram.".into())),
                },
            );
        });
    }

    fn print(view: &WebView, a4: bool, margin: f64, uri: &str, pending: &Pending) {
        let settings = gtk::PrintSettings::new();
        let paper = gtk::PaperSize::new(Some(if a4 { "iso_a4" } else { "iso_a5" }));
        // O nome da impressora virtual vem traduzido pelo próprio GTK.
        settings.set_printer(&glib::dgettext(Some("gtk30"), "Print to File"));
        settings.set_paper_size(&paper);
        settings.set_orientation(gtk::PageOrientation::Portrait);
        settings.set_scale(100.0);
        settings.set("output-uri", Some(uri));
        settings.set("output-file-format", Some("pdf"));
        let setup = gtk::PageSetup::new();
        setup.set_paper_size(&paper);
        setup.set_top_margin(margin, gtk::Unit::Mm);
        setup.set_bottom_margin(margin, gtk::Unit::Mm);
        setup.set_left_margin(margin, gtk::Unit::Mm);
        setup.set_right_margin(margin, gtk::Unit::Mm);
        let operation = PrintOperation::new(view);
        operation.set_page_setup(&setup);
        operation.set_print_settings(&settings);
        let failed = pending.clone();
        operation.connect_failed(move |_, error| finish(&failed, Err(error.to_string())));
        // A operação precisa viver até o sinal de conclusão.
        let (done, keep) = (pending.clone(), operation.clone());
        operation.connect_finished(move |_| {
            let _ = &keep;
            finish(&done, Ok(()));
        });
        operation.print();
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    /// Precisa de sessão gráfica:
    /// `NOTKER_FOLHETO=composto.html cargo test -p notker-desktop prints_a_folio -- --ignored`.
    /// O PDF fica ao lado do HTML.
    #[test]
    #[ignore]
    fn prints_a_folio() {
        let source = std::path::PathBuf::from(std::env::var_os("NOTKER_FOLHETO").unwrap());
        let html = std::fs::read_to_string(&source).unwrap();
        gtk::init().unwrap();
        let output = std::path::absolute(source.with_extension("pdf")).unwrap();
        let (sender, receiver) = std::sync::mpsc::channel();
        super::linux::start(&html, false, 14.0, &output, sender);
        let started = std::time::Instant::now();
        let result = loop {
            if let Ok(result) = receiver.try_recv() {
                break result;
            }
            assert!(started.elapsed().as_secs() < 90, "sem resposta");
            gtk::main_iteration_do(false);
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        result.unwrap();
        assert!(std::fs::read(output).unwrap().starts_with(b"%PDF"));
    }
}
