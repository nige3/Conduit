Conduit Admin UI (React + Vite)

Development

1. Install dependencies:

```bash
cd web/admin
npm install
```

2. Run dev server (proxy to API using `VITE_API_BASE`):

```bash
VITE_API_BASE=http://localhost:8080 npm run dev
```

Build

```bash
npm run build
```

Docker

```bash
docker build -t conduit-admin:ci .
```