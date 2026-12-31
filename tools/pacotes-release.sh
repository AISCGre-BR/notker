#!/usr/bin/env bash
# Compartilhado pela publicação local e pelo fluxo que anexa a um rascunho.
# Usa repo, run e version já validados pelo chamador; retorna assets e out.
pacotes_release() {
    out=$(mktemp -d "${TMPDIR:-/tmp}/notker-release-$version.XXXXXX")
    echo "Pacotes temporários: $out"
    gh run download "$run" --repo "$repo" --dir "$out" \
      -n notker-Linux -n notker-Windows -n notker-macOS-arm64 -n notker-macOS-x64
    # Apoia o layout de artefatos do fluxo Instaladores, sem usar o resultado de outra execução.
    shopt -s nullglob
    linux=("$out"/notker-Linux/appimage/*.AppImage)
    mac_arm=("$out"/notker-macOS-arm64/*.dmg)
    mac_intel=("$out"/notker-macOS-x64/*.dmg)
    [[ ${#linux[@]} == 1 && ${#mac_arm[@]} == 1 && ${#mac_intel[@]} == 1 ]] || die 'Pacotes Linux ou macOS ausentes/ambíguos.'
    cp "${linux[0]}" "$out/Notker-Linux.AppImage"
    cp "${mac_arm[0]}" "$out/Notker-macOS-Apple-Silicon.dmg"
    cp "${mac_intel[0]}" "$out/Notker-macOS-Intel.dmg"
    for file in Notker-Windows.exe gregorio-lsp.exe gregorio-lsp-LICENSE.txt; do
      [[ -s "$out/notker-Windows/$file" ]] || die "Artefato Windows incompleto: $file"
    done
    zip -j "$out/Notker-Windows.zip" "$out"/notker-Windows/{Notker-Windows.exe,gregorio-lsp.exe,gregorio-lsp-LICENSE.txt}
    unzip -t "$out/Notker-Windows.zip"
    # O artefato Windows contém os arquivos portáteis e o instalador do Tauri.
    # Tags anteriores à 1.0 podem ter sido compiladas pelo fluxo antigo.
    windows_setup=("$out"/notker-Windows/target/release/bundle/nsis/*.exe)
    assets=("$out"/Notker-Linux.AppImage "$out"/Notker-Windows.zip)
    if [[ ${#windows_setup[@]} == 1 ]]; then
      cp "${windows_setup[0]}" "$out/Notker-Windows-Setup.exe"
      assets+=("$out/Notker-Windows-Setup.exe")
    elif [[ ${#windows_setup[@]} != 0 || "${version%%.*}" != 0 ]]; then
      die 'Instalador NSIS Windows ausente ou ambíguo.'
    fi
    assets+=("$out"/Notker-macOS-Apple-Silicon.dmg "$out"/Notker-macOS-Intel.dmg)
    for asset in "${assets[@]}"; do [[ -s "$asset" ]] || die "Arquivo vazio: $asset"; done
    ls -lh "${assets[@]}"
}
