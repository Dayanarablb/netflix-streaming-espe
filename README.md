# Netflix Streaming ESPE

Proyecto full-stack para el examen práctico de Desarrollo Web (ESPE Santo Domingo).

## Stack
- **Backend:** Rust (Axum + Tokio + SQLx + PostgreSQL + jsonwebtoken + reqwest)
- **Frontend:** React + Vite + Tailwind CSS + `@auth0/auth0-react`
- **Base de datos:** PostgreSQL 16 (Docker), script `database/netflixdb-postgres.sql`
- **Observabilidad:** Elasticsearch 8.15.0 + Kibana 8.15.0 (Docker), índice `netflix-audit-events`
- **Auth:** Auth0 + Google OAuth2/OIDC + JWT RS256 + RBAC (`reader` / `admin`)

## Estructura
```text
database/                 # SQL base + extensiones
backend/                  # API Rust modular (config/models/repositories/services/handlers/middleware)
frontend/                 # SPA React + Vite + Tailwind
docker-compose.yml        # PostgreSQL + Elasticsearch + Kibana
.env.example              # Variables de entorno (sin secretos)
```

## 1) Levantar infraestructura (Docker)
```powershell
docker compose up -d postgres elasticsearch kibana
docker compose ps
curl.exe "http://localhost:9200/_cluster/health?pretty"
```

## 2) Backend (Rust)
```powershell
Copy-Item .env.example .env
# Ajustar AUTH0_CLIENT_ID en frontend/.env si aplica; no subir .env
cd backend
$env:DATABASE_URL="postgres://netflix:change-me-local@localhost:5432/netflixdb"
$env:AUTH0_DOMAIN="dev-1bp38rx3st3opd1l.us.auth0.com"
$env:AUTH0_AUDIENCE="https://netflix-espe/api"
$env:ELASTICSEARCH_URL="http://localhost:9200"
$env:ELASTICSEARCH_INDEX="netflix-audit-events"
$env:CORS_ORIGIN="http://localhost:5173"
cargo run
```
Health público: `curl.exe http://localhost:8080/health`

## 3) Frontend (React)
```powershell
cd frontend
Copy-Item .env.example .env
# completar VITE_AUTH0_CLIENT_ID con el Client ID de la SPA en Auth0
npm install
npm run dev
```
Abrir `http://localhost:5173`.

## Variables de entorno
Raíz (`.env.example`): `DATABASE_URL`, `BACKEND_PORT`, `CORS_ORIGIN`, `AUTH0_DOMAIN`, `AUTH0_AUDIENCE`, `AUTH0_CLIENT_ID`, `ELASTICSEARCH_URL`, `ELASTICSEARCH_INDEX`, `KIBANA_URL`.
Frontend (`frontend/.env.example`): `VITE_AUTH0_DOMAIN`, `VITE_AUTH0_CLIENT_ID`, `VITE_AUTH0_AUDIENCE`, `VITE_API_BASE_URL`.

## Endpoints principales
- `GET /health` (público)
- CRUD: `/api/movies`, `/api/tv-shows`, `/api/seasons` (+ `/api/tv-shows/{id}/seasons`)
- Stats: `GET /api/stats/view-summary`
- ACID: `POST /api/tv-shows/with-season`
- Perfil: `GET /api/me` (JWT)

## Pruebas curl (PowerShell)
> Para endpoints protegidos usar token Auth0: `$token = "<JWT_ACCESS_TOKEN>"`

```powershell
# 401 (sin token)
curl.exe -i "http://localhost:8080/api/movies"

# GET con token (reader/admin)
curl.exe -H "Authorization: Bearer $token" "http://localhost:8080/api/movies?title=Matrix&page=1&per_page=10"

# 403 (reader intentando escribir)
curl.exe -i -X POST "http://localhost:8080/api/movies" -H "Authorization: Bearer $token" -H "Content-Type: application/json" -d '{"title":"Test Movie","original_title":"Test","release_date":"2024-01-01","runtime":120}'

# CRUD movie (admin)
curl.exe -X POST "http://localhost:8080/api/movies" -H "Authorization: Bearer $token" -H "Content-Type: application/json" -d '{"title":"Demo Movie","original_title":"Demo","locale":"en","release_date":"2024-01-01","runtime":100,"available_globally":true}'
curl.exe -H "Authorization: Bearer $token" "http://localhost:8080/api/movies/1"
curl.exe -X PUT "http://localhost:8080/api/movies/1" -H "Authorization: Bearer $token" -H "Content-Type: application/json" -d '{"title":"Movie Updated","original_title":"Demo","locale":"en","release_date":"2024-01-01","runtime":110,"available_globally":true}'
curl.exe -X DELETE "http://localhost:8080/api/movies/999999" -H "Authorization: Bearer $token"  # 404

# CRUD tv_show / season
curl.exe -X POST "http://localhost:8080/api/tv-shows" -H "Authorization: Bearer $token" -H "Content-Type: application/json" -d '{"title":"Demo Show","original_title":"Demo","locale":"en","release_date":"2024-01-01","available_globally":true}'
curl.exe -X POST "http://localhost:8080/api/seasons" -H "Authorization: Bearer $token" -H "Content-Type: application/json" -d '{"title":"Season 1","season_number":1,"tv_show_id":1,"runtime":45}'

# ACID COMMIT
curl.exe -X POST "http://localhost:8080/api/tv-shows/with-season" -H "Authorization: Bearer $token" -H "Content-Type: application/json" -d '{"tv_show":{"title":"Serie ACID OK","original_title":"ACID OK","locale":"en","release_date":"2024-01-01","available_globally":true},"season":{"title":"Temporada 1","season_number":1,"runtime":50}}'

# ACID ROLLBACK (season_number=0 => 400, no deja serie huérfana)
curl.exe -i -X POST "http://localhost:8080/api/tv-shows/with-season" -H "Authorization: Bearer $token" -H "Content-Type: application/json" -d '{"tv_show":{"title":"Serie ACID FAIL","original_title":"ACID FAIL","locale":"en","release_date":"2024-01-01","available_globally":true},"season":{"title":"Temporada 0","season_number":0,"runtime":50}}'
docker compose exec -T postgres psql -U netflix -d netflixdb -c "select title from tv_show where title='Serie ACID FAIL';"
```

## Errores HTTP controlados
- `400` validación JSON/campos (ej. `season_number=0`)
- `401` token faltante/inválido/expirado
- `403` rol `reader` en operación de escritura
- `404` recurso inexistente
- `409` conflicto de integridad (FK/duplicado)
- `500` error interno controlado (sin filtrar detalles sensibles)

## Consultas KQL (Kibana Discover)
Data View: `netflix-audit-events` (campo tiempo `timestamp`).

```kql
outcome : "denied" and http_status : 401
outcome : "denied" and http_status : 403
operation : "http.POST /api/tv-shows/with-season"
outcome : "success" and http_status >= 200 and http_status < 300
operation : "movie.*" or operation : "tv_show.*" or operation : "season.*"
```
