#!/usr/bin/env bash
# =============================================================================
# build.sh — Script de compilación
#
# Uso:
#   ./build.sh dev      → Desarrollo con hot-reload
#   ./build.sh linux    → .deb + .AppImage para Linux Mint
#   ./build.sh windows  → Instrucciones para Windows (ver nota)
#   ./build.sh mobile   → Solo build del frontend (para habilitar acceso móvil)
# =============================================================================

set -euo pipefail

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'
BLUE='\033[0;34m'; CYAN='\033[0;36m'; BOLD='\033[1m'; NC='\033[0m'

info()    { echo -e "${CYAN}[INFO]${NC} $*"; }
success() { echo -e "${GREEN}[OK]${NC}   $*"; }
warn()    { echo -e "${YELLOW}[WARN]${NC} $*"; }
error()   { echo -e "${RED}[ERR]${NC}  $*"; exit 1; }
header()  { echo -e "\n${BOLD}${BLUE}═══ $* ═══${NC}\n"; }

check_deps() {
    header "Verificando dependencias"
    command -v node  >/dev/null 2>&1 || error "Node.js no instalado. https://nodejs.org"
    command -v npm   >/dev/null 2>&1 || error "npm no encontrado."
    command -v cargo >/dev/null 2>&1 || error "Rust/Cargo no instalado. https://rustup.rs"
    success "Node $(node --version) | npm $(npm --version) | Rust $(rustc --version | cut -d' ' -f2)"
}

install_deps() {
    if [ ! -d "node_modules" ]; then
        info "Instalando dependencias npm..."
        npm install
    fi
}

# Solo compila el frontend Vue → habilita la interfaz en el celular
build_frontend() {
    header "Build frontend (activa acceso móvil)"
    npm run build
    success "Frontend compilado en ./dist"
    info "El servidor HTTP en el ejecutable ya sirve esta carpeta automáticamente."
    info "Accedé desde el celular a: http://<IP-de-la-PC>:7878"
}

build_linux() {
    header "Build Linux (.deb + .AppImage)"

    local pkgs=(libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev pkg-config build-essential)
    local missing=()
    for pkg in "${pkgs[@]}"; do
        dpkg -s "$pkg" >/dev/null 2>&1 || missing+=("$pkg")
    done
    if [ ${#missing[@]} -gt 0 ]; then
        warn "Instalando dependencias del sistema: ${missing[*]}"
        sudo apt-get update -qq && sudo apt-get install -y "${missing[@]}"
    fi

    # Primero compilar el frontend para que el servidor móvil tenga los assets
    info "Compilando frontend..."
    npm run build

    info "Compilando Tauri para Linux..."
    npm run tauri build -- --target x86_64-unknown-linux-gnu

    echo ""
    success "Artefactos generados:"
    find src-tauri/target/release/bundle -name "*.deb" -o -name "*.AppImage" 2>/dev/null | \
        while read -r f; do echo "  📦 $f ($(du -sh "$f" | cut -f1))"; done
}

build_windows() {
    header "Build Windows"
    echo ""
    echo "  La forma más simple es usar GitHub Actions:"
    echo ""
    echo "    git tag v1.0.0"
    echo "    git push origin v1.0.0"
    echo ""
    echo "  El workflow .github/workflows/build.yml compilará en paralelo"
    echo "  para Linux y Windows, generando .deb, .AppImage, .msi y .exe."
    echo ""
    echo "  Para compilar en Windows nativamente:"
    echo "    1. Instalar Rust: https://rustup.rs"
    echo "    2. Instalar Node.js: https://nodejs.org"
    echo "    3. Instalar Visual Studio Build Tools"
    echo "    4. Ejecutar: ./build.sh linux  (mismo script, funciona en PowerShell)"
}

build_dev() {
    header "Modo desarrollo"
    info "Tip: ejecutá './build.sh mobile' primero para compilar el frontend"
    info "     y habilitar el acceso desde celular durante el desarrollo."
    echo ""
    npm run tauri dev
}

main() {
    cd "$(dirname "$0")"

    echo -e "${BOLD}╔══════════════════════════════════════╗${NC}"
    echo -e "${BOLD}║   Sistema Cafetería — Build Tool     ║${NC}"
    echo -e "${BOLD}╚══════════════════════════════════════╝${NC}"

    case "${1:-help}" in
        dev)     check_deps; install_deps; build_dev     ;;
        linux)   check_deps; install_deps; build_linux   ;;
        windows) build_windows                            ;;
        mobile)  check_deps; install_deps; build_frontend;;
        *)
            echo ""
            echo "Uso: ./build.sh [comando]"
            echo ""
            echo "  dev     → Inicia en modo desarrollo (hot-reload)"
            echo "  mobile  → Compila el frontend para habilitar acceso desde celular"
            echo "  linux   → Genera .deb y .AppImage para Linux Mint"
            echo "  windows → Instrucciones para build en Windows"
            ;;
    esac
}

main "$@"
