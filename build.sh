# Simulador - build sem GitHub Actions
# Uso:  ./build.sh
# Requisitos: rustup/cargo e Godot 4.4 no PATH (ou GODOT=/caminho/godot).

set -e
cd "$(dirname "$0")"

GODOT="${GODOT:-godot}"

echo "[1/4] Compilando o Rust (release)..."
(cd rust && cargo build --release)

echo "[2/4] Montando a pasta dist..."
rm -rf dist
mkdir -p dist

find rust/target/release -maxdepth 1 -name '*.dll' -exec cp {} dist/ \;
find rust/target/release -maxdepth 1 -name '*.so' -exec cp {} dist/ \;

cp -r godot/. dist/
rm -f dist/*.gd dist/*.godot dist/*.cfg dist/*.gdextension.bak

# O .gdextension precisa apontar para as libs que estao ao lado do executavel
for f in dist/*.gdextension; do
  [ -e "$f" ] || continue
  sed -i 's|res://|./|g' "$f"
done

echo "[3/4] Exportando o jogo com o Godot..."
"$GODOT" --headless --path godot --export-release "Windows Desktop" "../dist/Simulador.exe"

echo "[4/4] Empacotando..."
(cd dist && zip -r ../Simulador-win64.zip . >/dev/null)

echo "PRONTO: Simulador-win64.zip"
