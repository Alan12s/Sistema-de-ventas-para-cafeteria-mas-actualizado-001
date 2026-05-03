# 📋 Comandos del Sistema Cafetería

Referencia completa de todos los comandos que vas a necesitar.

---

## 🚀 Setup inicial (una sola vez)

```bash
# 1. Instalar Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# 2. Verificar instalación
rustc --version
cargo --version
node --version

# 3. Instalar dependencias npm
npm install

# 4. Instalar dependencias del sistema (Linux Mint / Ubuntu)
sudo apt-get update && sudo apt-get install -y \
  libwebkit2gtk-4.1-dev \
  libgtk-3-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libssl-dev \
  pkg-config \
  build-essential
```

---

## 🛠️ Desarrollo diario

```bash
# Iniciar en modo desarrollo (hot-reload Vue + Rust en watch)
./build.sh dev
# equivalente a:
npm run tauri dev

# Compilar solo el frontend (activa acceso móvil durante dev)
./build.sh mobile
# equivalente a:
npm run build

# Verificar tipos TypeScript sin compilar
npx vue-tsc --noEmit

# Ver errores de Rust sin lanzar la app
cd src-tauri && cargo check
cd src-tauri && cargo clippy   # linting más estricto
```

---

## 📦 Build para producción

```bash
# ── Linux Mint (.deb + .AppImage) ────────────────────────────
./build.sh linux
# equivalente a:
npm run tauri build

# Los instaladores quedan en:
# src-tauri/target/release/bundle/deb/cafeteria-app_1.0.0_amd64.deb
# src-tauri/target/release/bundle/appimage/cafeteria-app_1.0.0_amd64.AppImage

# Instalar el .deb en Linux Mint:
sudo dpkg -i src-tauri/target/release/bundle/deb/cafeteria-app_*.deb
# Desinstalar:
sudo apt-get remove cafeteria-app

# ── Windows 10 (.msi + .exe) ──────────────────────────────────
# OPCIÓN A — GitHub Actions (recomendada, no requiere Windows):
git tag v1.0.0
git push origin v1.0.0
# → El workflow .github/workflows/build.yml genera ambos instaladores.
# → Descargalos desde la pestaña "Releases" de tu repo.

# OPCIÓN B — En una PC Windows:
# 1. Instalar Rust: https://rustup.rs
# 2. Instalar Node.js: https://nodejs.org
# 3. Instalar Visual Studio Build Tools 2022
# 4. Ejecutar:
npm install
npm run tauri build
# Los instaladores quedan en:
# src-tauri\target\release\bundle\msi\cafeteria-app_1.0.0_x64_en-US.msi
# src-tauri\target\release\bundle\nsis\cafeteria-app_1.0.0_x64-setup.exe

# ── Cross-compile Windows desde Linux (avanzado) ─────────────
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
npm run tauri build -- --target x86_64-pc-windows-msvc
```

---

## 🗑️ Limpiar el target de Rust (libera espacio)

```bash
# Ver cuánto ocupa
du -sh src-tauri/target/

# Limpiar todo (hace falta recompilar desde cero)
cd src-tauri && cargo clean
# equivalente a:
rm -rf src-tauri/target/

# Limpiar solo builds debug (mantiene release)
cd src-tauri && cargo clean --profile dev

# Limpiar dependencias no usadas
cd src-tauri && cargo sweep --time 30   # requiere: cargo install cargo-sweep
```

> ⚠️ Después de `cargo clean`, la próxima compilación tarda varios minutos
> porque recompila todas las dependencias desde cero.
> Las compilaciones siguientes son rápidas gracias al caché incremental.

---

## 📱 Acceso móvil

```bash
# Activar interfaz web para celular (compilar el frontend)
./build.sh mobile

# Ver la IP de esta PC (para acceder desde el celular)
# Se muestra en Admin → Acceso Móvil dentro de la app,
# o desde la terminal:
hostname -I | awk '{print $1}'
ip route get 1 | awk '{print $7; exit}'

# El celular accede a:
# http://<IP-DE-LA-PC>:7878
```

---

## 🔧 Git — Setup inicial del repo

```bash
# Inicializar repo (ya tenés el .gitignore)
git init
git add .
git commit -m "feat: sistema cafetería inicial"

# Conectar con GitHub/GitLab
git remote add origin https://github.com/tuusuario/cafeteria-app.git
git branch -M main
git push -u origin main

# Flujo de trabajo diario
git add .
git commit -m "feat: descripción del cambio"
git push

# Crear tag para release (dispara build automático en CI/CD)
git tag v1.0.0
git push origin v1.0.0

# Ver tags existentes
git tag -l

# Ver estado
git status
git log --oneline -10
```

---

## 🗄️ Base de datos

```bash
# Ubicación de la DB
# Linux:   ~/.local/share/cafeteria-app/cafeteria.db
# Windows: C:\Users\<user>\AppData\Roaming\cafeteria-app\cafeteria.db

# Backup manual
cp ~/.local/share/cafeteria-app/cafeteria.db \
   ~/backups/cafeteria-$(date +%Y%m%d).db

# Abrir con SQLite CLI (para inspección/debug)
sqlite3 ~/.local/share/cafeteria-app/cafeteria.db
# Comandos útiles dentro de sqlite3:
#   .tables          → listar tablas
#   .schema usuarios → ver estructura de una tabla
#   SELECT * FROM usuarios;
#   .quit

# Instalar SQLite CLI si no lo tenés:
sudo apt-get install sqlite3
```

---

## 🔑 Credenciales por defecto

| Campo    | Valor      |
|----------|------------|
| Usuario  | `admin`    |
| Contraseña | `admin123` |

> Cambiar desde **Admin → Usuarios → 🔑** antes de usar en producción.

---

## 📁 Estructura del proyecto

```
cafeteria-app/
├── src/                    # Frontend Vue 3 + TypeScript
│   ├── assets/main.css     # Sistema de diseño global
│   ├── components/         # AppLayout, BaseModal, ToastContainer
│   ├── composables/        # useApi (Tauri/HTTP), useToast
│   ├── router/             # Rutas + guards por rol
│   ├── stores/             # Pinia: auth, productos, mesas
│   ├── types/              # Interfaces TypeScript
│   └── views/              # Una vista por pantalla
├── src-tauri/              # Backend Rust
│   ├── src/
│   │   ├── lib.rs          # Entry point
│   │   ├── db.rs           # SQLite: schema + seeds
│   │   ├── auth.rs         # Login, sesión, usuarios
│   │   ├── productos.rs    # CRUD productos + categorías
│   │   ├── tickets.rs      # Mesas, tickets, detalles
│   │   ├── reportes.rs     # Ventas, estadísticas
│   │   ├── configuracion.rs# Config del negocio
│   │   ├── mobile_server.rs# API REST + servidor estático
│   │   └── types.rs        # Structs compartidas
│   ├── Cargo.toml          # Dependencias Rust
│   └── tauri.conf.json     # Config de la app
├── .github/workflows/      # CI/CD para builds automáticos
├── build.sh                # Script de build local
├── COMMANDS.md             # Este archivo
└── README.md               # Documentación general
```

---

## 🔄 Actualizar dependencias

```bash
# Frontend
npm update
npm outdated   # ver qué está desactualizado

# Rust
cd src-tauri
cargo update   # actualiza Cargo.lock
cargo outdated # requiere: cargo install cargo-outdated
```
