# Upload deploy/harrix-stack to the VPS and run install.sh.
# Usage from the repo root:
#   powershell -File deploy/harrix-stack/scripts/push-stack.ps1
param(
    [string]$HostAlias = "harrix-vps",
    [string]$RemoteDir = "/opt/harrix-stack"
)

$ErrorActionPreference = "Stop"
$LocalStack = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$Upload = "/tmp/harrix-stack-upload"
$Utf8NoBom = New-Object System.Text.UTF8Encoding $false

# Write a LF script without BOM, then feed it to remote bash (avoids PowerShell BOM/CRLF traps).
function Invoke-Remote([string]$Script) {
    $tmp = Join-Path $env:TEMP ("hsk-remote-" + [guid]::NewGuid().ToString("N") + ".sh")
    try {
        $normalized = ($Script -replace "`r`n", "`n" -replace "`r", "`n")
        [System.IO.File]::WriteAllText($tmp, $normalized, $Utf8NoBom)
        cmd /c "type `"$tmp`" | ssh -o BatchMode=yes $HostAlias bash -s"
        if ($LASTEXITCODE -ne 0) { throw "Remote command failed on $HostAlias" }
    }
    finally {
        Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
    }
}

Invoke-Remote "rm -rf $Upload && mkdir -p $Upload $RemoteDir"

$items = @("docker-compose.yml", "Caddyfile", ".env.example", "README.md", "api", "git", "host", "coming-soon", "scripts", "www-seed")
foreach ($item in $items) {
    scp -r -q (Join-Path $LocalStack $item) "${HostAlias}:$Upload/"
    if ($LASTEXITCODE -ne 0) { throw "Upload of $item failed" }
}

Invoke-Remote @"
set -e
find $Upload -name __pycache__ -type d -prune -exec rm -rf {} +
cp -a $Upload/. $RemoteDir/
find $RemoteDir -type f \( -name '*.sh' -o -name post-receive -o -name Caddyfile -o -name '*.yml' -o -name .env.example -o -name '*.service' -o -name '*.example' \) -exec sed -i 's/\r`$//' {} +
chmod +x $RemoteDir/scripts/*.sh $RemoteDir/git/post-receive $RemoteDir/host/login-alert/*.sh
STACK_DIR=$RemoteDir bash $RemoteDir/scripts/install.sh </dev/null
bash $RemoteDir/host/login-alert/install.sh </dev/null
"@
