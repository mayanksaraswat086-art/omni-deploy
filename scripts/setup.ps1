# Omni Deploy — Windows Setup Script
# Installs PostgreSQL + runs migrations, no Docker needed

Write-Host "=== Omni Deploy Setup (Windows) ===" -ForegroundColor Cyan
Write-Host ""

# ─── 1. Check if PostgreSQL is installed ──────────────────────────
$pgInstalled = $false
try {
    $pgVersion = pg --version 2>$null
    if ($pgVersion) {
        Write-Host "✓ PostgreSQL detected: $pgVersion" -ForegroundColor Green
        $pgInstalled = $true
    }
} catch {}

if (-not $pgInstalled) {
    Write-Host "PostgreSQL not found. Installing via winget..." -ForegroundColor Yellow
    try {
        winget install -e --id PostgreSQL.PostgreSQL 2>&1 | Out-Null
        Write-Host "✓ PostgreSQL installed. Restart your terminal and re-run this script." -ForegroundColor Green
        exit 0
    } catch {
        Write-Host "✗ winget install failed. Install PostgreSQL manually from:" -ForegroundColor Red
        Write-Host "  https://www.enterprisedb.com/downloads/postgres-postgresql-downloads"
        Write-Host ""
        Write-Host "  During installation:"
        Write-Host "    - Set password: postgres"
        Write-Host "    - Port: 5432"
        Write-Host "    - Add to PATH: Yes"
        exit 1
    }
}

# ─── 2. Create database ───────────────────────────────────────────
Write-Host "Creating database 'omni_deploy'..." -ForegroundColor Yellow
try {
    $output = psql -U postgres -c "CREATE DATABASE omni_deploy;" 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ Database 'omni_deploy' created" -ForegroundColor Green
    } else {
        Write-Host "  Database may already exist (safe to ignore)" -ForegroundColor Yellow
    }
} catch {
    Write-Host "  Could not create database. It may already exist." -ForegroundColor Yellow
}

# ─── 3. Set environment variables ─────────────────────────────────
[Environment]::SetEnvironmentVariable("DATABASE_URL", "postgres://postgres:postgres@localhost:5432/omni_deploy", "User")
[Environment]::SetEnvironmentVariable("JWT_SECRET", "my-dev-secret", "User")

Write-Host ""
Write-Host "✓ Environment variables set (persistent)" -ForegroundColor Green

# ─── 4. Print next steps ──────────────────────────────────────────
Write-Host ""
Write-Host "=== Setup Complete ===" -ForegroundColor Cyan
Write-Host ""
Write-Host "Next steps (run in separate terminals):"
Write-Host ""
Write-Host "  Terminal 1 — Start API server:"
Write-Host "    cd $(Get-Location)"
Write-Host '    $env:DATABASE_URL="postgres://postgres:postgres@localhost:5432/omni_deploy"'
Write-Host '    $env:JWT_SECRET="my-dev-secret"'
Write-Host "    cargo run -p omni-api"
Write-Host ""
Write-Host "  Terminal 2 — Register + Deploy:"
Write-Host "    cd $(Get-Location)"
Write-Host '    curl -X POST http://localhost:3000/api/auth/register -H "Content-Type: application/json" -d "{\`"email\`":\`"test@example.com\`",\`"password\`":\`"pass123\`"}"'
Write-Host "    cargo run -p omni-cli -- login"
Write-Host "    cd path\to\your-project"
Write-Host "    cargo run -p omni-cli -- init --name my-app --language node"
Write-Host "    cargo run -p omni-cli -- deploy"
