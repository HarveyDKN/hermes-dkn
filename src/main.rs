//! Hermes DKN — lanzador, instalador y actualizador de Hermes Agent.

mod hermes;
mod selftest;
mod server;

use hermes::{App, APP_ID, APP_NAME, APP_SLUG, BUNDLED_VERSION};
use std::sync::Arc;
use webkit2gtk::{PermissionRequestExt, SettingsExt, WebView, WebViewExt};
use gtk::prelude::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("Hermes DKN {BUNDLED_VERSION}");
        return;
    }
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_help();
        return;
    }
    if args.iter().any(|arg| arg == "--selftest") {
        let ok = selftest::run();
        std::process::exit(if ok { 0 } else { 1 });
    }
    if args.iter().any(|arg| arg == "--check-launcher") {
        let app = App::new();
        app.check_launcher_update();
        println!("{}", serde_json::to_string_pretty(&app.status()).unwrap_or_default());
        return;
    }
    if args.iter().any(|arg| arg == "--update-launcher") {
        let app = App::new();
        app.check_launcher_update();
        match app.update_launcher() {
            Ok(message) => println!("{message}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    if args.iter().any(|arg| arg == "--check-deps") {
        let app = App::new();
        app.check_dependencies();
        println!("{}", serde_json::to_string_pretty(&app.status()).unwrap_or_default());
        return;
    }
    if args.iter().any(|arg| arg == "--install") {
        let app = App::new();
        app.install_app();
        println!("{}", app.status().message);
        return;
    }

    let app = Arc::new(App::new());
    app.start_update_check();
    let port = match server::start(app.clone()) {
        Ok(port) => port,
        Err(error) => {
            eprintln!("No se pudo iniciar la interfaz local de {APP_NAME}: {error}");
            std::process::exit(1);
        }
    };
    app.set_ui_port(port);

    let gtk_app = gtk::Application::builder().application_id(APP_ID).build();
    let ui_url = app.launcher_url();
    gtk_app.connect_activate(move |application| {
        build_window(application, app.clone(), ui_url.clone());
    });
    let _ = gtk_app.run_with_args(&[APP_SLUG]);
}

fn build_window(application: &gtk::Application, app: Arc<App>, ui_url: String) {
    let window = gtk::ApplicationWindow::builder()
        .application(application)
        .title(APP_NAME)
        .default_width(1080)
        .default_height(760)
        .build();
    window.set_icon_name(Some("hermes-dkn"));

    let header = gtk::HeaderBar::new();
    header.set_title(Some(APP_NAME));

    let home = gtk::Button::with_label("Inicio");
    let reload = gtk::Button::with_label("Recargar");
    header.pack_start(&home);
    header.pack_end(&reload);
    window.set_titlebar(Some(&header));

    let webview = WebView::new();
    if let Some(settings) = WebViewExt::settings(&webview) {
        settings.set_enable_media(true);
        settings.set_enable_media_stream(true);
        settings.set_enable_webrtc(true);
        settings.set_enable_webgl(true);
        settings.set_enable_developer_extras(true);
    }

    wire_webview(&webview, app.clone());

    let home_view = webview.clone();
    let home_url = ui_url.clone();
    home.connect_clicked(move |_| {
        home_view.load_uri(&home_url);
    });
    let reload_view = webview.clone();
    reload.connect_clicked(move |_| reload_view.reload());

    window.add(&webview);
    window.show_all();

    let close_app = app.clone();
    window.connect_destroy(move |_| {
        close_app.stop_owned_gateway();
        close_app.log("Ventana de Hermes DKN cerrada");
    });

    webview.load_uri(&ui_url);
}

fn wire_webview(webview: &WebView, app: Arc<App>) {
    let view = webview.clone();
    webview.connect_permission_request(move |_, request| {
        let allowed = view
            .uri()
            .map(|uri| app.allows_uri(&uri))
            .unwrap_or(false);
        if allowed {
            request.allow();
        } else {
            request.deny();
        }
        true
    });
}

fn print_help() {
    println!(
        "{APP_NAME} {BUNDLED_VERSION}\n\
         Lanzador, instalador y actualizador de Hermes Agent.\n\n\
         Uso:\n  hermes-dkn [--launcher] [--version] [--selftest] [--install] [--check-launcher] [--check-deps] [--update-launcher]\n\n\
         La interfaz se abre en una ventana propia. Hermes se conserva en ~/.hermes.\n\
         No se instala autostart ni se actualiza en silencio."
    );
}
