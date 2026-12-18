# Publica la página de inicio y la política de privacidad en GitHub Pages (gratis).
# Google las exige para pasar la app OAuth a "En producción". El repositorio público
# solo contiene estas dos páginas; el código de Pendientes sigue privado.

$ErrorActionPreference = 'Stop'
$gh = 'C:\Program Files\GitHub CLI\gh.exe'
$repo = 'pendientes-privacidad'
$usuario = (& $gh api user --jq .login)

$tmp = Join-Path $env:TEMP "pendientes-privacidad-$(Get-Random)"
New-Item -ItemType Directory $tmp | Out-Null
Copy-Item (Join-Path $PSScriptRoot 'index.html'), (Join-Path $PSScriptRoot 'privacidad.html') $tmp

Push-Location $tmp
git init -q -b main
git add .
git commit -q -m "Página de inicio y política de privacidad"
& $gh repo create $repo --public --source . --push --description 'Página y política de privacidad de Pendientes'
Pop-Location

& $gh api -X POST "repos/$usuario/$repo/pages" -f 'source[branch]=main' -f 'source[path]=/' | Out-Null
Remove-Item -Recurse -Force $tmp

Write-Host "Listo: https://$($usuario.ToLower()).github.io/$repo/"
