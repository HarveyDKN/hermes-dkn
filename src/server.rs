//! Servidor local de la interfaz de Hermes DKN.
//!
//! Escucha únicamente en 127.0.0.1, valida `Host` y exige un token por sesión
//! para la página y la API. Los assets estáticos no son secretos.

use crate::hermes::{App, BUNDLED_VERSION, ICON_SVG, UI_CSS, UI_HTML, UI_JS};
use serde_json::json;
use std::io::Read;
use std::sync::Arc;
use std::thread;
use tiny_http::{Header, Method, Request, Response, Server};

pub fn start(app: Arc<App>) -> std::io::Result<u16> {
    let server = Server::http(("127.0.0.1", 0)).map_err(std::io::Error::other)?;
    let port = server
        .server_addr()
        .to_ip()
        .map(|address| address.port())
        .unwrap_or(0);
    thread::spawn(move || {
        for request in server.incoming_requests() {
            let _ = handle(&app, request);
        }
    });
    Ok(port)
}

fn handle(app: &Arc<App>, mut request: Request) -> std::io::Result<()> {
    let raw_url = request.url().to_string();
    let (path, query) = raw_url
        .split_once('?')
        .map(|(path, query)| (path.to_string(), query.to_string()))
        .unwrap_or((raw_url.clone(), String::new()));

    if !host_allowed(&request, app) {
        return respond(request, 403, "text/plain; charset=utf-8", b"Forbidden".to_vec());
    }

    let is_get = *request.method() == Method::Get;
    let is_post = *request.method() == Method::Post;

    if is_get && path == "/" {
        if !token_ok(&query, app) {
            return respond(request, 401, "text/plain; charset=utf-8", b"Unauthorized".to_vec());
        }
        let html = UI_HTML.replace("__VERSION__", BUNDLED_VERSION);
        return respond(
            request,
            200,
            "text/html; charset=utf-8",
            html.into_bytes(),
        );
    }
    if is_get && path == "/logo.svg" {
        return respond(request, 200, "image/svg+xml", ICON_SVG.as_bytes().to_vec());
    }
    if is_get && path == "/style.css" {
        return respond(request, 200, "text/css; charset=utf-8", UI_CSS.as_bytes().to_vec());
    }
    if is_get && path == "/app.js" {
        return respond(
            request,
            200,
            "application/javascript; charset=utf-8",
            UI_JS.as_bytes().to_vec(),
        );
    }
    if is_get && path == "/api/status" {
        if !token_ok(&query, app) {
            return respond(request, 401, "application/json", b"{\"ok\":false,\"message\":\"Unauthorized\"}".to_vec());
        }
        app.refresh();
        let body = serde_json::to_string(&app.status()).unwrap_or_else(|_| "{}".into());
        return respond(request, 200, "application/json", body.into_bytes());
    }
    if is_get && path == "/api/update" {
        if !token_ok(&query, app) {
            return respond(request, 401, "application/json", b"{\"ok\":false,\"message\":\"Unauthorized\"}".to_vec());
        }
        let body = serde_json::to_string(&app.status()).unwrap_or_else(|_| "{}".into());
        return respond(request, 200, "application/json", body.into_bytes());
    }
    if is_get && path == "/api/log" {
        if !token_ok(&query, app) {
            return respond(request, 401, "application/json", b"{\"ok\":false,\"message\":\"Unauthorized\"}".to_vec());
        }
        let body = json!({ "log": app.log_text() }).to_string();
        return respond(request, 200, "application/json", body.into_bytes());
    }
    if is_post && path == "/api/action" {
        if !token_ok(&query, app) {
            return respond(request, 401, "application/json", b"{\"ok\":false,\"message\":\"Unauthorized\"}".to_vec());
        }
        let mut raw = String::new();
        request.as_reader().take(64 * 1024).read_to_string(&mut raw)?;
        let action = serde_json::from_str::<serde_json::Value>(&raw)
            .ok()
            .and_then(|value| value.get("action").and_then(|action| action.as_str()).map(str::to_string))
            .unwrap_or_default();
        let (ok, url, message) = run_action(app, &action);
        app.refresh();
        let status = app.status();
        let body = json!({
            "ok": ok,
            "url": url,
            "message": message,
            "status": status,
        })
        .to_string();
        return respond(request, 200, "application/json", body.into_bytes());
    }

    respond(request, 404, "text/plain; charset=utf-8", b"Not found".to_vec())
}

fn run_action(app: &Arc<App>, action: &str) -> (bool, Option<String>, String) {
    match action {
        "check" => {
            app.check_update();
            (true, None, app.status().message)
        }
        "launch" => match app.launch_hermes() {
            Ok(url) => (true, Some(url), "Hermes listo.".into()),
            Err(error) => (false, None, error),
        },
        "update" => {
            app.update_hermes();
            let message = app.status().message;
            (true, None, message)
        }
        "rollback" => {
            app.rollback_hermes();
            let message = app.status().message;
            (true, None, message)
        }
        "install-hermes" => {
            app.install_hermes();
            let message = app.status().message;
            (true, None, message)
        }
        "install-app" => {
            app.install_app();
            let message = app.status().message;
            (true, None, message)
        }
        "update-launcher" => match app.update_launcher() {
            Ok(message) => (true, None, message),
            Err(error) => (false, None, error),
        },
        "open-release" => {
            app.open_release();
            (true, None, "Release abierta.".into())
        }
        "open-browser" => match app.open_browser() {
            Ok(message) => (true, None, message),
            Err(error) => (false, None, error),
        }
        "stop" => {
            app.stop_owned_gateway();
            app.refresh();
            (true, None, "Gateway detenido.".into())
        }
        "refresh" => {
            app.refresh();
            (true, None, app.status().message)
        }
        _ => (false, None, "Acción desconocida.".into()),
    }
}

fn host_allowed(request: &Request, app: &App) -> bool {
    let expected_port = app.ui_port();
    let Some(header) = request
        .headers()
        .iter()
        .find(|header| header.field.equiv("Host"))
    else {
        return false;
    };
    let host = header.value.as_str();
    host == format!("127.0.0.1:{expected_port}") || host == format!("localhost:{expected_port}")
}

fn token_ok(query: &str, app: &App) -> bool {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .any(|(name, value)| name == "t" && value == app.token)
}

fn respond(request: Request, code: u16, content_type: &str, body: Vec<u8>) -> std::io::Result<()> {
    let mut response = Response::from_data(body).with_status_code(code);
    response.add_header(header("Content-Type", content_type));
    response.add_header(header("Cache-Control", "no-store"));
    response.add_header(header("X-Content-Type-Options", "nosniff"));
    response.add_header(header("Referrer-Policy", "no-referrer"));
    if content_type.starts_with("text/html") {
        response.add_header(header(
            "Content-Security-Policy",
            "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; script-src 'self'; \
             connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
        ));
    }
    request.respond(response)
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("cabecera estática válida")
}
