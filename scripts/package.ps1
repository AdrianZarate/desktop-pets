param()

$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $cargo = Get-Command cargo -ErrorAction SilentlyContinue
    if (-not $cargo) {
        throw "No se encontró 'cargo'. Instalá Rust o agregalo al PATH."
    }

    & cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release falló con código $LASTEXITCODE"
    }

    $dist = Join-Path $root "dist"
    $packageDir = Join-Path $dist "mascota-virtual"
    $zipPath = Join-Path $dist "mascota-virtual.zip"
    if (Test-Path -LiteralPath $packageDir) {
        Remove-Item -LiteralPath $packageDir -Recurse -Force
    }
    if (Test-Path -LiteralPath $zipPath) {
        Remove-Item -LiteralPath $zipPath -Force
    }
    New-Item -ItemType Directory -Force -Path $packageDir | Out-Null

    $exeSource = Join-Path $root "target\release\mascota-virtual.exe"
    if (-not (Test-Path -LiteralPath $exeSource)) {
        throw "No se encontró $exeSource"
    }
    $exeDest = Join-Path $packageDir "mascota-virtual.exe"
    $leemeDest = Join-Path $packageDir "LEEME.txt"
    Copy-Item -LiteralPath $exeSource -Destination $exeDest

    $leeme = @'
Mascota Virtual
===============

Aplicación portátil para Windows 10/11 x64: un único .exe, sin instalador y
sin archivos extra.

Cómo usarla
-----------
1. Copiá mascota-virtual.exe a una carpeta fija, por ejemplo:
   C:\Users\<tu usuario>\MascotaVirtual
2. Hacé doble clic en mascota-virtual.exe.
   Si Windows SmartScreen muestra un aviso porque la app no tiene firma
   digital, elegí "Más información" y después "Ejecutar de todas formas".
3. La app queda en la bandeja del sistema (junto al reloj). Hacé clic en su
   ícono para abrir el menú:
   - Elegir mascotas…: abre el selector para sumar o quitar mascotas.
   - Iniciar con Windows: activa o desactiva el inicio automático al iniciar
     sesión en Windows; se muestra con un tilde cuando está activo.
   - Salir: cierra la app y todas las mascotas.

Iniciar con Windows
-------------------
Al activar "Iniciar con Windows" la app se registra para abrirse sola al
iniciar sesión y restaurar tus mascotas guardadas, sin mostrar el selector.
Si movés el .exe a otra carpeta, el menú aparece desmarcado: hacé clic una
vez en "Iniciar con Windows" para actualizar la ruta.

Actualizar
----------
1. En el menú de la bandeja elegí "Salir" para cerrar la app.
2. Reemplazá mascota-virtual.exe en la misma carpeta por la versión nueva.
3. Volvé a abrirla. Tu selección guardada se conserva y "Iniciar con
   Windows" sigue funcionando sin cambios.

Dónde se guarda la configuración
--------------------------------
Tu selección de mascotas se guarda en:
   %APPDATA%\mascota-virtual\config.json
'@
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($leemeDest, $leeme, $utf8NoBom)

    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [System.IO.Compression.ZipFile]::Open(
        $zipPath,
        [System.IO.Compression.ZipArchiveMode]::Create
    )
    try {
        $level = [System.IO.Compression.CompressionLevel]::Optimal
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $zip, $exeDest, "mascota-virtual/mascota-virtual.exe", $level
        ) | Out-Null
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $zip, $leemeDest, "mascota-virtual/LEEME.txt", $level
        ) | Out-Null
    } finally {
        $zip.Dispose()
    }

    $zipItem = Get-Item -LiteralPath $zipPath
    Write-Output "Zip: $($zipItem.FullName)"
    Write-Output "Tamaño: $($zipItem.Length) bytes"
} finally {
    Pop-Location
}
