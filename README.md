# ☕ Sistema Cafetería

Sistema de gestión para cafeterías — **Tauri 2 + Vue 3 + Rust + SQLite**.

## Stack

| Capa | Tecnología |
|---|---|
| UI | Vue 3 + TypeScript + Pinia + Vue Router |
| Backend | Rust (Tauri 2) |
| DB | SQLite (rusqlite bundled, sin instalación) |
| Contraseñas | bcrypt |
| Acceso móvil | tiny_http embebido en el ejecutable |
| Instaladores | .deb, .AppImage (Linux), .msi, .exe (Windows) |

## Estructura

```
cafeteria-app/
├── src/                     # Vue 3 frontend
│   ├── assets/main.css      # Sistema de diseño
│   ├── components/AppLayout.vue
│   ├── router/index.ts      # Rutas + guards por rol
│   ├── stores/auth.ts       # Pinia: sesión
│   ├── types/index.ts
│   └── views/
│       ├── LoginView.vue
│       ├── DashboardView.vue
│       ├── AdminView.vue    # Solo admin
│       └── MobileInfoView.vue
├── src-tauri/               # Rust backend
│   └── src/
│       ├── lib.rs           # Entry point
│       ├── db.rs            # SQLite + migraciones
│       ├── auth.rs          # Comandos Tauri
│       └── mobile_server.rs # HTTP server WiFi
├── .github/workflows/build.yml  # CI/CD
└── build.sh                 # Script local
```

## Inicio rápido

```bash
# 1. Requisitos
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh  # Rust
# Node.js >= 18

# 2. Instalar
npm install

# 3. Desarrollar
./build.sh dev

# 4. Compilar
./build.sh linux    # .deb + .AppImage
./build.sh windows  # .msi + .exe (ver nota cross-compile)
```

## Credenciales por defecto

**admin / admin123** — Cambiar antes de producción.

## Roles

| Acción | Admin | Vendedor |
|---|:---:|:---:|
| Dashboard | ✅ | ✅ |
| Gestión usuarios | ✅ | ❌ |
| Acceso móvil (info) | ✅ | ❌ |
| Cambiar propia contraseña | ✅ | ✅ |

## Acceso móvil

El exe levanta un servidor HTTP en `:7878`. Conectarse a `http://<IP-PC>:7878` desde cualquier celular en la misma WiFi.

## Cross-compile Windows desde Linux

Recomendado: usar **GitHub Actions** (`.github/workflows/build.yml`).  
Pushear un tag `v*` dispara el build en paralelo para Linux y Windows.

```bash
git tag v1.0.0 && git push origin v1.0.0
```

## DB

- Linux: `~/.local/share/cafeteria-app/cafeteria.db`  
- Windows: `%APPDATA%\cafeteria-app\cafeteria.db`  
- Tablas creadas automáticamente al primer inicio.
