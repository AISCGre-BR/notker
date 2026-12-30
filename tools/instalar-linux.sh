#!/bin/sh
# Instala o Notker para o usuário atual e associa .gabc, .nabc e .notker.
set -eu
cd "$(dirname "$0")/.."
cargo build --release -p notker-desktop
data="${XDG_DATA_HOME:-$HOME/.local/share}"
bin="$HOME/.local/bin"
mkdir -p "$bin" "$data/applications" "$data/mime/packages"
install -m 755 target/release/notker-desktop "$bin/notker-desktop"
# O atalho e o ícone têm o nome com que a janela se identifica (app_id). Com outro
# nome, o GNOME e o KDE mostram a janela aberta sem ícone.
id=notker-desktop
icons="$data/icons/hicolor"
icon() {
  mkdir -p "$icons/$1/apps"
  install -m 644 "$2" "$icons/$1/apps/$id.${2##*.}"
}
icon 32x32 src-tauri/icons/32x32.png
icon 128x128 src-tauri/icons/128x128.png
icon 256x256 src-tauri/icons/128x128@2x.png
icon 512x512 src-tauri/icons/icon.png
icon scalable ui/logo.svg
# Nomes usados por versões anteriores deste script.
rm -f "$data/applications/notker.desktop" "$icons/512x512/apps/notker.png"
# A data da pasta avisa o sistema de que há ícones novos.
touch "$icons"
cat > "$data/applications/$id.desktop" <<END
[Desktop Entry]
Type=Application
Name=Notker
Comment=Editor de canto gregoriano
Exec="$bin/notker-desktop" %f
Icon=$id
StartupWMClass=$id
Terminal=false
Categories=AudioVideo;Music;
MimeType=application/x-gabc;application/x-notker;application/pdf;image/png;image/jpeg;image/svg+xml;image/tiff;image/webp;image/bmp;image/gif;image/avif;image/x-icon;image/x-portable-anymap;
END
cp src-tauri/linux/notker.xml "$data/mime/packages/notker.xml"
update-mime-database "$data/mime"
update-desktop-database "$data/applications"
xdg-mime default "$id.desktop" application/x-gabc application/x-notker
echo "Notker instalado. Arquivos .gabc, .nabc e .notker abrem com dois cliques."
