#!/bin/sh
# Instala o Notker para o usuário atual e associa .gabc, .nabc e .gly.
set -eu
cd "$(dirname "$0")/.."
cargo build --release -p notker-desktop
data="${XDG_DATA_HOME:-$HOME/.local/share}"
bin="$HOME/.local/bin"
mkdir -p "$bin" "$data/applications" "$data/mime/packages" "$data/icons/hicolor/512x512/apps"
install -m 755 target/release/notker-desktop "$bin/notker-desktop"
cp src-tauri/icons/icon.png "$data/icons/hicolor/512x512/apps/notker.png"
cat > "$data/applications/notker.desktop" <<END
[Desktop Entry]
Type=Application
Name=Notker
Comment=Editor de canto gregoriano
Exec="$bin/notker-desktop" %f
Icon=notker
Terminal=false
Categories=AudioVideo;Music;
MimeType=application/x-gabc;application/x-gly;
END
cat > "$data/mime/packages/notker.xml" <<END
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-gabc">
    <comment>Partitura GABC</comment>
    <sub-class-of type="text/plain"/>
    <glob pattern="*.gabc"/>
    <glob pattern="*.nabc"/>
  </mime-type>
  <mime-type type="application/x-gly">
    <comment>Partitura GLY</comment>
    <sub-class-of type="text/plain"/>
    <glob pattern="*.gly"/>
  </mime-type>
</mime-info>
END
update-mime-database "$data/mime"
update-desktop-database "$data/applications"
xdg-mime default notker.desktop application/x-gabc application/x-gly
echo "Notker instalado. Arquivos .gabc, .nabc e .gly abrem com dois cliques."
