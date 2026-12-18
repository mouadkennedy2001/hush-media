#!/usr/bin/env bash
# hush-media installer for Linux (X11 recommended; Wayland works with limited window docking)
set -euo pipefail

echo "== hush-media installer =="
command -v cargo >/dev/null || { echo "Rust غير مثبّت. ثبّت من https://rustup.rs"; exit 1; }

if command -v apt-get >/dev/null 2>&1; then
  sudo apt-get update -y
  sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
elif command -v dnf >/dev/null 2>&1; then
  sudo dnf install -y webkit2gtk4.1-devel gtk3-devel libayatana-appindicator-devel rust-devel
elif command -v pacman >/dev/null 2>&1; then
  sudo pacman -S --needed webkit2gtk gtk3 libayatana-appindicator
else
  echo "توزيعة غير مدعومة تلقائياً — ثبّت webkit2gtk و gtk3 يدوياً."
fi

if ! command -v cargo-tauri >/dev/null 2>&1; then
  echo "جارٍ تثبيت Tauri CLI..."
  cargo install tauri-cli --version '^2' --locked
fi

echo "جارٍ بناء التطبيق..."
cargo tauri build

BIN="target/release/hush-media"
[ -f "$BIN" ] || { echo "لم يتم العثور على الملف $BIN"; exit 1; }

mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons"
install -Dm755 "$BIN" "$HOME/.local/bin/hush-media"
cp src-tauri/icons/128x128.png "$HOME/.local/share/icons/hush-media.png"

cat > "$HOME/.local/share/applications/hush-media.desktop" <<'EOF'
[Desktop Entry]
Name=hush-media
Comment=Lightweight social-only browser
Exec=hush-media
Icon=hush-media
Type=Application
Categories=Network;WebBrowser;
EOF

echo "تم التثبيت في ~/.local/bin/hush-media"
echo "أضف ~/.local/bin إلى PATH إذا لم يكن موجوداً، ثم شغّل: hush-media"
