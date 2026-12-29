use std::{path::Path, process::Command};

fn npm(args: &[&str]) {
    let program = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let status = Command::new(program)
        .current_dir("..")
        .args(args)
        .status()
        .expect("Instale o Node.js e o npm para compilar a interface do Notker");
    assert!(status.success(), "Falha em npm {}", args.join(" "));
}

fn main() {
    // Em tauri dev, o Vite serve a interface com recarga automática.
    if cfg!(feature = "custom-protocol") {
        for input in [
            "ui",
            "public",
            // O painel de ajuda incorpora estes textos e imagens.
            "docs/tutorial.md",
            "docs/manual.md",
            "docs/tutorial",
            "index.html",
            "vite.config.ts",
            "tools/build.mjs",
            "tsconfig.json",
            "package.json",
            "package-lock.json",
        ] {
            println!("cargo:rerun-if-changed=../{input}");
        }
        // No GitHub, a interface é compilada em uma etapa anterior.
        const READY: &str = "NOTKER_INTERFACE_PRONTA";
        println!("cargo:rerun-if-env-changed={READY}");
        if std::env::var_os(READY).is_some() {
            assert!(
                Path::new("../dist/index.html").exists(),
                "{READY} foi definida, mas falta a interface. Execute npm run build"
            );
        } else {
            if !Path::new("../node_modules/vite/package.json").exists() {
                npm(&["ci"]);
            }
            npm(&["run", "build"]);
        }
    }
    tauri_build::build()
}
