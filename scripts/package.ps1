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
    $exeRelease = Join-Path $dist "mascota-virtual.exe"
    $shaPath = Join-Path $dist "mascota-virtual.exe.sha256"
    if (Test-Path -LiteralPath $packageDir) {
        Remove-Item -LiteralPath $packageDir -Recurse -Force
    }
    if (Test-Path -LiteralPath $zipPath) {
        Remove-Item -LiteralPath $zipPath -Force
    }
    if (Test-Path -LiteralPath $exeRelease) {
        Remove-Item -LiteralPath $exeRelease -Force
    }
    if (Test-Path -LiteralPath $shaPath) {
        Remove-Item -LiteralPath $shaPath -Force
    }
    New-Item -ItemType Directory -Force -Path $packageDir | Out-Null

    $exeSource = Join-Path $root "target\release\mascota-virtual.exe"
    if (-not (Test-Path -LiteralPath $exeSource)) {
        throw "No se encontró $exeSource"
    }
    $exeDest = Join-Path $packageDir "mascota-virtual.exe"
    $leemeDest = Join-Path $packageDir "LEEME.txt"
    Copy-Item -LiteralPath $exeSource -Destination $exeDest
    Copy-Item -LiteralPath $exeSource -Destination $exeRelease
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $exeRelease).Hash.ToLowerInvariant()
    [System.IO.File]::WriteAllText(
        $shaPath,
        "$hash  mascota-virtual.exe`n",
        $utf8NoBom
    )

    $leeme = @'
Mascota Virtual
===============

Aplicación para Windows 10/11 x64: un único .exe, sin archivos extra, que se
puede instalar por usuario o usar portátil, sin permisos de administrador.

Cómo usarla
-----------
1. Descomprimí mascota-virtual.exe en una carpeta fija, por ejemplo:
   C:\Users\<tu usuario>\MascotaVirtual
2. Hacé doble clic en mascota-virtual.exe.
   Si Windows SmartScreen muestra un aviso porque la app no tiene firma
   digital, elegí "Más información" y después "Ejecutar de todas formas".
3. La primera vez que la abras te pregunta si querés instalar Mascota
   virtual en esta computadora:
   - Sí: se copia a %LOCALAPPDATA%\Programs\MascotaVirtual\mascota-virtual.exe,
     crea accesos directos en el escritorio y en el menú Inicio, y arranca
     desde ahí. Si más adelante abrís un .exe más nuevo, te ofrece
     actualizar la instalación; si hay una copia instalada abierta, cerrala
     primero desde la bandeja (Salir).
   - No: funciona portátil desde la carpeta donde esté y no vuelve a
     preguntar por ese .exe.
4. La app queda en la bandeja del sistema (junto al reloj). Hacé clic en su
   ícono para abrir el menú:
   - Elegir mascotas…: abre el selector para sumar o quitar mascotas.
   - Iniciar con Windows: activa o desactiva el inicio automático al iniciar
     sesión en Windows; se muestra con un tilde cuando está activo.
   - Buscar actualizaciones: busca si hay una versión nueva en GitHub.
   - Desinstalar (solo la copia instalada): pide confirmación, borra el
     programa, los accesos directos y el inicio con Windows, y cierra la
     app. Tus mascotas guardadas no se borran.
   - Salir: cierra la app y todas las mascotas.

Iniciar con Windows
-------------------
Al activar "Iniciar con Windows" la app se registra para abrirse sola al
iniciar sesión y restaurar tus mascotas guardadas, sin mostrar el selector.
Si movés el .exe a otra carpeta, el menú aparece desmarcado: hacé clic una
vez en "Iniciar con Windows" para actualizar la ruta. Al instalar la app se
actualiza la entrada si apuntaba al .exe que abriste, y al desinstalarla se
borra.

Actualizar
----------
La app busca actualizaciones en GitHub al iniciar y cada 24 horas. Cuando
hay una versión nueva, avisa con una notificación y agrega en el menú de la
bandeja la opción "Actualizar a vX.Y.Z" (también podés buscarla a mano con
"Buscar actualizaciones" o desde el selector). Al actualizar, descarga el
.exe nuevo, verifica su SHA-256, reemplaza este archivo en la misma carpeta
y se reinicia conservando tus mascotas y "Iniciar con Windows". Si la app
está instalada, se actualiza la copia instalada y los accesos directos siguen
funcionando. Si algo falla, se queda la versión anterior.

También podés actualizar a mano:
1. En el menú de la bandeja elegí "Salir" para cerrar la app.
2. Reemplazá mascota-virtual.exe en la misma carpeta por la versión nueva.
3. Volvé a abrirla. Tu selección guardada se conserva y "Iniciar con
   Windows" sigue funcionando sin cambios.

Dónde se guarda la configuración
--------------------------------
Tu selección de mascotas se guarda en:
   %APPDATA%\mascota-virtual\config.json
'@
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
    $exeItem = Get-Item -LiteralPath $exeRelease
    $shaItem = Get-Item -LiteralPath $shaPath
    Write-Output "Archivos para subir a la Release:"
    Write-Output "Zip: $($zipItem.FullName)"
    Write-Output "Exe: $($exeItem.FullName)"
    Write-Output "Sha256: $($shaItem.FullName)"
    Write-Output "Tamaño: $($zipItem.Length) bytes"
    Write-Output "SHA-256 del exe: $hash"
} finally {
    Pop-Location
}
