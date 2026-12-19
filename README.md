# Mascota Virtual

Aplicación de escritorio para Windows escrita en Rust. Una o varias mascotas
virtuales de pixel art dibujadas por código pasean por encima de todas las
ventanas y de todos los monitores, caminan, se sientan, duermen y se pueden
arrastrar con el mouse. Incluye un selector nativo de mascotas y un ícono en
la bandeja del sistema para controlar la app.

## Requisitos

- Windows 10/11 x64
- Rust con el toolchain `stable-x86_64-pc-windows-gnu`; no hace falta instalar
  las herramientas de compilación de MSVC.

## Compilar y ejecutar

```sh
cargo run --release
cargo run --release -- --count 3
cargo run --release -- --pet gato,perro,vaca,caballo,pollo
cargo run --release -- --help
```

Opciones:

- sin argumentos — restaura la última selección guardada y abre el selector de
  mascotas
- `--count N` — muestra N mascotas (1–32) con especies elegidas al azar; usa
  una cantidad fija, no abre el selector y no pisa la selección guardada
- `--pet LISTA` — muestra exactamente las especies indicadas, separadas por
  coma: `gato`, `perro`, `vaca`, `caballo`, `pollo` (también se aceptan los
  alias en inglés `cat`, `dog`, `cow`, `horse`, `chicken`). No distingue
  mayúsculas y permite repetidas, por ejemplo `--pet gato,gato,pollo`. No abre
  el selector ni modifica la selección guardada. No se puede combinar con
  `--count` ni con `--selector`.
- `--selector` — abre solo la ventana del selector de mascotas (uso
  avanzado/interno; normalmente se abre al iniciar o desde la bandeja)
- `--help` — muestra la ayuda y sale

Especies disponibles: **Gato**, **Perro**, **Vaca**, **Caballo** y **Pollo**.
Todas tienen arte pixel art propio y animaciones para reposo (con parpadeo),
caminata, sentarse, dormir (con la “z”), ser arrastradas y caer.

## Selector de mascotas

El selector se abre al iniciar cuando la app no recibe argumentos de línea de
comandos, y desde **Elegir mascotas…** en el menú de la bandeja. Es una ventana
fija y compacta titulada "Mascota virtual — Elegí tus mascotas" con una grilla
de tarjetas (3 arriba y 2 abajo) para Gato, Perro, Vaca, Caballo y Pollo. Cada
tarjeta muestra una vista previa animada grande, el nombre de la especie y un
control `−` / cantidad / `+`. Cada especie admite entre 0 y 10 mascotas y el
total está limitado a 32.

El botón **Soltar mascotas** aplica la selección: la app agrega o quita
ventanas de mascotas para que las que están en pantalla coincidan exactamente
con las cantidades elegidas. Cerrar el selector deja las mascotas corriendo; la
app sigue viviendo en la bandeja. Solo hay una copia de la app activa a la vez;
si la abrís de nuevo mientras ya está corriendo, le pide a esa copia que muestre
el selector.

La selección se guarda en `%APPDATA%\mascota-virtual\config.json` cada vez que
se aplica (se escribe de forma atómica con un archivo temporal). Si el archivo
no existe o está corrupto, se usa un Gato por defecto. Para pruebas o
ejecuciones de humo, la variable de entorno `MASCOTA_VIRTUAL_CONFIG_DIR`
reemplaza el directorio de configuración.

## Usar las mascotas

- Agarrá una mascota sobre sus píxeles visibles y arrastrala con el mouse. Los
  píxeles transparentes y las zonas fuera de las mascotas dejan pasar los
  clics a las ventanas de abajo.
- Soltá el mouse y la mascota cae con gravedad hasta el borde inferior del área
  de trabajo del monitor que tenga debajo.
- Por su cuenta, las mascotas alternan al azar entre reposo, caminata
  (incluso entre monitores), sentarse y dormir.
- Podés arrastrar a tus mascotas con el mouse en cualquier momento.

## Menú de la bandeja

Hacé clic en el ícono de la bandeja (con el botón derecho o izquierdo) para
abrir su menú:

- **Elegir mascotas…** — abre la ventana del selector de mascotas
- **Salir** — quita el ícono de la bandeja, cierra todas las ventanas de
  mascotas y termina la app limpiamente

El ícono de la bandeja se vuelve a agregar automáticamente si el Explorador de
Windows se reinicia.

## Plataforma

Solo Windows. Por ahora la compilación de release es un `cargo build --release`
normal; el empaquetado portátil en un único .exe está planificado para un
próximo hito.
