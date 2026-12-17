//! Pruebas sin ventana de las piezas puras y de seguridad de Hermes DKN.

use crate::hermes::{
    extract_webapp_url, first_version, local_port, parse_update_check, version_gt, BUNDLED_VERSION,
    UI_CSS, UI_HTML, UI_JS,
};

pub fn run() -> bool {
    let mut checks: Vec<(&str, bool)> = Vec::new();
    checks.push(("versión 0.0.1", BUNDLED_VERSION == "0.0.1"));
    checks.push(("parseo de versión", first_version("Hermes Agent v0.23.1") == Some("0.23.1".into())));
    checks.push((
        "parseo de actualización",
        parse_update_check("→ Selected release available: stable v1.0.6 (bfc3)") == Some("1.0.6".into()),
    ));
    checks.push((
        "parseo de enlace webapp",
        extract_webapp_url("  http://127.0.0.1:9120/webapp/launch#ticket=abc\n") 
            == Some("http://127.0.0.1:9120/webapp/launch#ticket=abc".into()),
    ));
    checks.push(("puerto local", local_port("http://127.0.0.1:9120/webapp/launch") == Some(9120)));
    checks.push(("comparación de versiones", version_gt("1.0.6", "0.23.1")));
    checks.push(("assets presentes", UI_HTML.contains("Abrir Hermes") && UI_CSS.contains("--accent") && !UI_JS.is_empty()));

    let mut ok = true;
    for (name, passed) in checks {
        println!("{} {name}", if passed { "ok" } else { "FAIL" });
        ok &= passed;
    }
    ok
}
