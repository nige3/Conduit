.PHONY: help migrate

help:
	@echo "Available targets: migrate"

# Run database migrations locally using sqlx-cli. Requires sqlx-cli installed.
migrate:
	@echo "Run migrations using sqlx-cli"
	@echo "Ensure DATABASE_URL is set. Example: export DATABASE_URL=postgresql://user:pass@localhost:5432/db"
	cd api-server && sqlx migrate run
