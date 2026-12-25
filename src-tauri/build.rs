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
            "tsconfig.json",
            "package.json",
            "package-lock.json",
        ] {
            println!("cargo:rerun-if-changed=../{input}");
        }
        if !Path::new("../node_modules/vite/package.json").exists() {
            npm(&["ci"]);
        }
        npm(&["run", "build"]);
    }
    tauri_build::build()
}
