//! A pinça no trackpad. O WebKitGTK amplia a janela inteira, com botões e painéis, sem avisar a
//! página. Aqui o gesto passa para a interface, que amplia só a partitura.
use gtk::glib::{
    gobject_ffi,
    translate::{IntoGlib, from_glib_none},
};
use gtk::prelude::*;
use serde::Serialize;
use tauri::{Emitter, WebviewWindow};

#[derive(Clone, Serialize)]
struct Pinch {
    /// Ampliação desde o começo do gesto. No começo, não há valor.
    scale: Option<f64>,
    end: bool,
    x: f64,
    y: f64,
}

pub fn forward(window: &WebviewWindow) -> tauri::Result<()> {
    let target = window.clone();
    window.with_webview(move |webview| {
        // O WebKit guarda o gesto na própria janela, com este nome.
        let found = unsafe {
            webview
                .inner()
                .data::<gtk::ffi::GtkGestureZoom>("wk-view-zoom-gesture")
        };
        // Sem ele, o zoom por Ctrl + rolagem continua a funcionar.
        let Some(found) = found else { return };
        let gesture: gtk::GestureZoom = unsafe { from_glib_none(found.as_ptr()) };
        // Só os tratadores destes dois sinais são do WebKit. O GTK liga outros no mesmo gesto e
        // depende deles. Bloquear, em vez de desligar, deixa o WebKit desfazer os seus ao fechar.
        for signal in [c"begin", c"scale-changed"] {
            unsafe {
                let id = gobject_ffi::g_signal_lookup(signal.as_ptr(), gesture.type_().into_glib());
                gobject_ffi::g_signal_handlers_block_matched(
                    found.as_ptr().cast(),
                    gobject_ffi::G_SIGNAL_MATCH_ID,
                    id,
                    0,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                );
            }
        }
        let finish = target.clone();
        let send = move |gesture: &gtk::GestureZoom, scale| {
            if let Some((x, y)) = gesture.bounding_box_center() {
                let _ = target.emit("pinch", Pinch { scale, end: false, x, y });
            }
        };
        let begin = send.clone();
        gesture.connect_begin(move |gesture, _| begin(gesture, None));
        gesture.connect_scale_changed(move |gesture, scale| send(gesture, Some(scale)));
        // A última escala vira o zoom persistente quando o gesto termina,
        // inclusive quando o GTK cancela a sequência.
        let end = move |_: &gtk::GestureZoom, _: Option<&gtk::gdk::EventSequence>| {
            let _ = finish.emit("pinch", Pinch { scale: None, end: true, x: 0., y: 0. });
        };
        gesture.connect_end(end.clone());
        gesture.connect_cancel(end);
    })
}
