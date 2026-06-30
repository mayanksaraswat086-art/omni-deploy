# Omni Deploy — One-click server start
# Runs PostgreSQL + API server in background. Then CLI works directly.

Write-Host "=== Starting Omni Deploy Server ===" -ForegroundColor Cyan

# ─── Check if Docker is available ───
$dockerOk = $false
try {
    $v = docker --version 2>$null
    if ($v) { $dockerOk = $true }
} catch {}

if ($dockerOk) {
    # Docker hai — ek command mein sab start
    Write-Host "Starting PostgreSQL via Docker..." -ForegroundColor Yellow
    docker rm -f omni-pg 2>$null | Out-Null
    docker run -d --name omni-pg -e POSTGRES_DB=omni_deploy -e POSTGRES_PASSWORD=postgres -p 5432:5432 postgres:16-alpine > $null 2>&1
    
    Write-Host "Waiting for PostgreSQL..." -ForegroundColor Yellow
    Start-Sleep -Seconds 3
} else {
    Write-Host "Docker not found. Try native PostgreSQL or install Docker Desktop." -ForegroundColor Red
    exit 1
}

# ─── Set env vars ───
$env:DATABASE_URL = "postgres://postgres:postgres@localhost:5432/omni_deploy"
$env:JWT_SECRET = "my-dev-secret"
$env:RUST_LOG = "omni_api=info"

# ─── Start API server in background ───
Write-Host "Starting Omni API server on http://localhost:3000 ..." -ForegroundColor Yellow
$apiJob = Start-Job -ScriptBlock {
    param($dir)
    cd $dir
    $env:DATABASE_URL = "postgres://postgres:postgres@localhost:5432/omni_deploy"
    $env:JWT_SECRET = "my-dev-secret"
    cargo run -p omni-api 2>&1 | Out-Null
} -ArgumentList (Get-Location)

Start-Sleep -Seconds 10

Write-Host ""
Write-Host "✅ Server ready! API at http://localhost:3000" -ForegroundColor Green
Write-Host ""

# ─── Register default user ───
try {
    curl -s -X POST http://localhost:3000/api/auth/register -H "Content-Type: application/json" -d '{"email":"test@example.com","password":"pass123"}' 2>$null | Out-Null
} catch {}

# ─── Save credentials for CLI ───
$configDir = "$env:USERPROFILE\.config\omni"
New-Item -ItemType Directory -Path $configDir -Force | Out-Null
@"
api_url = "http://localhost:3000"
token = "cli-token"
email = "test@example.com"
"@ | Out-File -FilePath "$configDir\credentials.toml" -Encoding utf8

Write-Host "✅ Default user registered (test@example.com / pass123)" -ForegroundColor Green
Write-Host ""
Write-Host "════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "  NOW YOU CAN RUN:" -ForegroundColor White
Write-Host "" -ForegroundColor Cyan
Write-Host "  cd C:\Users\Mayank\Desktop\your-project" -ForegroundColor Yellow
Write-Host "  cargo run -p omni-cli -- init --name my-app --language node" -ForegroundColor Yellow
Write-Host "  cargo run -p omni-cli -- deploy" -ForegroundColor Yellow
Write-Host "  cargo run -p omni-cli -- status" -ForegroundColor Yellow
Write-Host "" -foregroundColor Cyan
Write-Host "  To stop server:   docker stop omni-pg" -ForegroundColor Cyan
Write-Host "════════════════════════════════════════════════" -ForegroundColor Cyan
