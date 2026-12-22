# Mascota Virtual

Aplicación de escritorio para Windows escrita en Rust. Una o varias mascotas
virtuales de pixel art dibujadas por código pasean por encima de todas las
ventanas y de todos los monitores, caminan, se sientan, tienen sus
comportamientos propios y se pueden arrastrar con el mouse; entre ellas hay un
pato de goma que se queda quietecito donde lo dejes para acompañarte mientras
trabajás y un arbolito de Navidad que vive en el piso con luces que titilan.
Incluye un selector nativo de mascotas y un ícono en la bandeja del sistema
para controlar la app.

## Descarga

1. Descargá `mascota-virtual.zip` desde la página de
   [Releases](https://github.com/AdrianZarate/desktop-pets/releases/latest).
2. Descomprimí el zip en una carpeta fija y hacé doble clic en
   `mascota-virtual.exe`. Es para Windows 10/11 de 64 bits y no necesita
   permisos de administrador.
3. La primera vez que la abras te va a preguntar si querés instalarla en esta
   computadora. Si decís **Sí**, se copia a
   `%LOCALAPPDATA%\Programs\MascotaVirtual\mascota-virtual.exe`, se crean
   accesos directos en el escritorio y en el menú Inicio, y la app arranca
   desde ahí. Si decís **No**, funciona portátil desde la carpeta donde esté y
   no te vuelve a preguntar por ese `.exe`.
4. La primera vez, Windows SmartScreen puede mostrar el aviso
   "Windows protegió su PC" porque el `.exe` no tiene firma digital: elegí
   **Más información** → **Ejecutar de todas formas**.

Tu selección de mascotas y la configuración se guardan por computadora y por
usuario en `%APPDATA%\mascota-virtual\config.json`.

## Instalar y desinstalar

La app se puede usar instalada o portátil, sin permisos de administrador:

- **Instalada**: la primera vez que abrís el `.exe` descargado (desde
  Descargas, el escritorio, una memoria USB, etc.) te pregunta
  "¿Querés instalar Mascota virtual en esta computadora?". Si aceptás, se copia
  a `%LOCALAPPDATA%\Programs\MascotaVirtual\mascota-virtual.exe` y crea el
  acceso directo **Mascota virtual** en tu escritorio (respetando el escritorio
  de OneDrive si lo usás) y en el menú Inicio. Si ya está instalada y abrís un
  `.exe` más nuevo, te ofrece actualizar la instalación; si es igual o más
  viejo, abre la copia instalada. Si hay una instancia instalada abierta, para
  actualizarla te pide que la cierres primero desde la bandeja.
- **Portátil**: si respondés **No**, la app sigue funcionando desde la carpeta
  donde la abriste, sin instalar nada y sin volver a preguntar por ese `.exe`.
  La copia portátil no muestra la opción **Desinstalar** en la bandeja.
- **Desinstalar**: la copia instalada agrega **Desinstalar** en el menú de la
  bandeja. Te pide confirmación, borra el valor de **Iniciar con Windows** si
  apunta a la app instalada, borra los accesos directos del escritorio y del
  menú Inicio si apuntan a la copia instalada, cierra la app y elimina
  `%LOCALAPPDATA%\Programs\MascotaVirtual`. Tus mascotas guardadas en
  `%APPDATA%\mascota-virtual\config.json` no se borran.

Para pruebas o ejecuciones de humo, las variables de entorno
`MASCOTA_VIRTUAL_INSTALL_DIR` y `MASCOTA_VIRTUAL_SHORTCUT_DIR` reemplazan la
carpeta de instalación y la carpeta de accesos directos.

## Aviso

Este es un proyecto de fans, sin fines de lucro y sin afiliación ni respaldo de
los titulares de derechos. One Piece (Eiichiro Oda / Shueisha / Toei Animation),
Black Clover (Yūki Tabata / Shueisha), Kamisama Hajimemashita (Julietta Suzuki /
Hakusensha), Spiderman (Marvel) y sus personajes
pertenecen a sus dueños. Lionel Messi, Cristiano Ronaldo y Charles Leclerc son
personas reales representadas como caricaturas sin afiliación, y los nombres y
uniformes de selecciones y equipos pertenecen a sus dueños. Si algún titular de
derechos lo solicita, el contenido se retira.

## Requisitos

- Windows 10/11 x64
- Rust con el toolchain `stable-x86_64-pc-windows-gnu`; no hace falta instalar
  las herramientas de compilación de MSVC.

## Compilar desde el código

Requiere Rust stable con el toolchain `stable-x86_64-pc-windows-gnu`; el
proyecto apunta al target `x86_64-pc-windows-gnu` (configurado en
`.cargo/config.toml`) y no necesita las herramientas de compilación de MSVC.

```sh
cargo build --release
```

El ejecutable queda en `target\release\mascota-virtual.exe`. Para armar el
paquete portátil (`dist/mascota-virtual.zip` con el `.exe` y `LEEME.txt`):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package.ps1
```

## Compilar y ejecutar

```sh
cargo run --release
cargo run --release -- --count 3
cargo run --release -- --pet gato,perro,vaca,caballo,pollo,luffy,zoro
cargo run --release -- --pet sanji,tomoe,law,messi,cristiano,leclerc
cargo run --release -- --pet pato
cargo run --release -- --pet arbolito
cargo run --release -- --pet ace
cargo run --release -- --pet spiderman
cargo run --release -- --pet asta
cargo run --release -- --pet gato,pato,duck
cargo run --release -- --check-update
cargo run --release -- --version
cargo run --release -- --help
```

Opciones:

- sin argumentos — restaura la última selección guardada y abre el selector de
  mascotas
- `--count N` — muestra N mascotas (1–32) con especies elegidas al azar; usa
  una cantidad fija, no abre el selector y no pisa la selección guardada
- `--pet LISTA` — muestra exactamente las especies indicadas, separadas por
  coma: `gato`, `perro`, `vaca`, `caballo`, `pollo`, `luffy`, `zoro`, `sanji`,
  `tomoe`, `law`, `messi`, `cristiano` (alias `ronaldo`), `leclerc`, `pato`
  (alias `duck`), `ace`, `spiderman` (alias `spidey`), `arbolito` (alias
  `arbol`, `tree`) y `asta` (también se aceptan los alias en inglés `cat`, `dog`,
  `cow`, `horse`, `chicken`). No distingue mayúsculas y permite repetidas, por
  ejemplo `--pet gato,gato,pollo` o `--pet luffy,zoro`. No abre el selector ni
  modifica la selección guardada. No se puede combinar con `--count` ni con
  `--selector`.
- `--selector` — abre solo la ventana del selector de mascotas (uso
  avanzado/interno; normalmente se abre al iniciar o desde la bandeja)
- `--autostart` — (uso interno) lo usa "Iniciar con Windows": restaura tu
  selección guardada sin abrir el selector. No se puede combinar con
  `--selector`, `--count` ni `--pet`
- `--updated-from PID` — (uso interno) lo usa la actualización automática:
  espera a que termine el proceso `PID`, restaura tus mascotas guardadas y
  muestra el aviso de que la app se actualizó. No se puede combinar con
  `--selector`, `--autostart`, `--count` ni `--pet`
- `--open-selector` — (uso interno) junto con `--updated-from`, vuelve a abrir
  el selector automáticamente cuando la actualización se inició desde el
  selector; se rechaza si se usa sin `--updated-from`
- `--check-update` — busca si hay una versión nueva en GitHub, muestra la
  versión actual y la última (o el enlace a la release si no se puede
  actualizar sola) y sale; no se puede combinar con otras opciones
- `--version` — muestra la versión instalada (por ejemplo
  `mascota-virtual 0.7.5`) y sale
- `--help` — muestra la ayuda y sale

Especies disponibles: **Gato**, **Perro**, **Vaca**, **Caballo**, **Pollo**,
**Luffy**, **Zoro**, **Sanji**, **Tomoe**, **Law**, **Messi**, **Cristiano**,
**Leclerc**, **Pato**, **Ace**, **Spiderman**, **Arbolito** y **Asta**. Todas tienen
arte pixel art propio; el Pato es un pato de goma quietecito con animaciones en el
lugar, el Arbolito es un árbol de Navidad quietecito con luces que titilan y
que cae al piso si lo soltás, y el resto tiene animaciones para reposo,
caminata, ser arrastradas y caer. Los animales (Gato, Perro, Vaca, Caballo y
Pollo) se dibujan en 32×32 píxeles lógicos escalados ×3 y además se sientan;
solo el gato duerme (con la “z”), mientras que el perro ladra, la vaca y el
caballo comen pasto y el pollo picotea maíz.

Luffy y Zoro son fan art chibi de One Piece, también dibujado por código pero
con más resolución y proporciones más naturales: 64×64 píxeles lógicos
escalados ×2 (algunas acciones usan fotogramas más anchos o más altos, siempre
apoyados en el piso). Luffy tiene su sombrero de paja con banda roja, pelo negro
despeinado, cicatriz bajo el ojo izquierdo, chaleco rojo abierto, short azul,
sandalias y gran sonrisa; Zoro tiene el pelo verde corto, tres katanas en la
cadera, camisa blanca, haramaki verde, pantalón oscuro, botas y tres aros
dorados en la oreja izquierda. Los detalles asimétricos (la cicatriz y el ojo
cerrado de Zoro, sus aros en la oreja izquierda y la cicatriz de Luffy) quedan
siempre del mismo lado del cuerpo: no se intercambian cuando el personaje mira
hacia la izquierda, y las katanas de Zoro van bien pegadas a la cadera y al
haramaki con las vainas junto a la pierna en todos sus estados.

Los otros nueve personajes (Sanji, Tomoe, Law, Messi, Cristiano, Leclerc, Ace,
Spiderman y Asta) comparten ese mismo estilo chibi de 64×64 píxeles lógicos
escalados ×2 y tampoco se sientan ni se duermen: cada uno tiene sus propios
comportamientos característicos, se puede arrastrar y cae con gravedad como el
resto.

**Sanji** (`--pet sanji`)

- Reposo fumando con volutas de humo.
- Caminata con las manos en los bolsillos.
- Diable Jambe: patada giratoria en llamas.
- Cocina: sartén con llamas y la comida saltando.
- Enamorado: ojos de corazón, baile y corazones flotando.

**Tomoe** (`--pet tomoe`)

- Reposo con los brazos en las mangas y la cola de zorro moviéndose.
- Caminata.
- Fox Fire: fuegos fatuos azul-violeta orbitando su mano.
- Barre el santuario con una escoba y hojas en el piso.
- Pout: gira la cabeza hacia otro lado con un globo de “¡Hmph!”.

**Law** (`--pet law`)

- Reposo con la espada Kikoku apoyada en el hombro.
- Caminata con la espada al hombro.
- Room: cúpula azul translúcida que se expande a su alrededor con un globo de “ROOM”.
- Shambles: destello azul, desaparece y reaparece un trecho más allá sobre el
  mismo piso, siempre en un lugar válido del escritorio.
- Se apoya en la espada.

**Messi** (`--pet messi`)

- Reposo haciendo jueguito con la pelota.
- Caminata gambeteando.
- Tiro: patea la pelota, que sale volando y vuelve.
- Festejo con los dos índices apuntando al cielo.

**Cristiano** (`--pet cristiano`, alias `ronaldo`)

- Reposo picando la pelota.
- Caminata con amagues.
- Postura de tiro libre (piernas separadas, respiro profundo) seguida siempre
  del tiro.
- “¡SIUUU!”: salto con giro y caída con los brazos abiertos y el globo de
  “¡SIUUU!”.

**Leclerc** (`--pet leclerc`)

- Reposo con el casco bajo el brazo saludando.
- Cuando avanza hacia la derecha conduce su auto de Fórmula 1 rojo, con
  fotogramas más anchos y el doble y medio de velocidad que caminando; cuando
  avanza hacia la izquierda camina. Al cambiar de dirección en el borde de la
  pantalla, el auto se convierte en caminata y viceversa, y sus tramos de
  caminata o manejo duran hasta 20 s (normalmente entre 8 y 20 s).
- Cada 25-40 s hace su gesto característico: celebra con puño, trofeo y
  champán, y después retoma la caminata o el manejo.

**Ace** (`--pet ace`)

Portgas D. Ace, fan art chibi de One Piece: sombrero vaquero naranja con las
dos insignias de caras (sonriente y triste) al frente, pelo negro ondulado,
pecas, torso desnudo, collar de cuentas rojas, short negro con cinturón y
bolsillo naranja, botas negras y el tatuaje «ASCE» con la S tachada en su
brazo izquierdo (queda siempre del mismo lado cuando mira hacia la izquierda,
igual que los otros detalles asimétricos). Se dibuja en 64×64 píxeles lógicos
escalados ×2.

- Reposo y caminata como el resto de los personajes.
- Hiken (Puño de fuego): lanza su puño envuelto en llamas hacia adelante con
  fotogramas anchos y un puño de fuego gigante; el cuerpo visible queda siempre
  dentro de la pantalla.
- Mera Mera: se prende fuego con llamas que envuelven su cuerpo y los brazos
  levantados.
- Saludo con el sombrero: se saca el sombrero, hace una reverencia y se lo
  vuelve a poner.

**Spiderman** (`--pet spiderman`, alias `spidey`)

El héroe arácnido con su traje clásico rojo y azul: máscara roja con líneas de
telara negras finas y espaciadas (se lee claramente roja, con las líneas
radiantes desde entre los lentes y un par de arcos concéntricos), grandes
lentes blancos con borde negro, torso rojo con telaraña negra y el emblema de la
araña en el pecho, costados y piernas azules y botas rojas. Se dibuja en 64×64
píxeles lógicos escalados ×2, y el emblema del pecho queda siempre del mismo
lado cuando mira hacia la izquierda.

- Reposo y caminata como el resto de los personajes.
- Pose de Spiderman: se agacha en la pose clásica de cuclillas con una mano
  apoyada en el piso y vuelve a levantarse.
- Tirar telaraña: extiende el brazo y dispara un hilo de telaraña hacia
  adelante con fotogramas anchos, mantiene la telaraña extendida un instante y
  la recoge; el cuerpo visible queda siempre dentro de la pantalla.
- Trepar por el borde de la pantalla: camina hasta el borde izquierdo o derecho
  más cercano de su monitor (si ya está en el borde arranca ahí mismo), sube por
  la pared con el cuerpo vertical, la cabeza arriba y la panza contra la pared,
  con manos y pies alternando; al llegar cerca de arriba se queda un momento y
  baja por el mismo borde hasta el piso para seguir caminando. El sprite se
  voltea según la pared quede a la izquierda o a la derecha, y el ciclo de
  trepado se invierte al bajar.
- Columpiarse con la telaraña: dispara la telaraña hacia un punto anclado cerca
  de arriba del área de trabajo y se columpia describiendo un arco suave hasta
  otro punto del piso del mismo monitor, donde aterriza y retoma la caminata.
- Colgarse de cabeza: dispara la telaraña hacia arriba y sube de un tirón
  desde el piso hasta lo alto del área de trabajo; desde el ancla baja cabeza
  abajo hasta quedarse colgando en la parte superior, se mece un rato, vuelve a
  trepar por la línea hasta arriba y se suelta para caer al piso con la
  gravedad normal antes de retomar la caminata. La línea completa de la
  telaraña, desde su mano o pies hasta el ancla, se dibuja en tiempo real dentro
  de la ventana de la mascota, y sus píxeles dejan pasar los clics: solo el
  cuerpo de Spiderman se puede agarrar.
- Al caer al piso (al soltarlo después de arrastrarlo, al soltarse de la
  telaraña o si un cambio de monitores lo hace caer al piso), hace la Pose de
  Spiderman como aterrizaje desde el primer fotograma y después retoma su
  comportamiento normal; no cuenta como gesto ni altera el temporizador de
  gestos.
- Todos sus gestos (Pose, Tirar telaraña, Trepar, Columpiarse y Colgarse de
  cabeza) se eligen con el mismo temporizador de 25-40 s del resto de los
  personajes. Si lo agarrás con el mouse en medio de un movimiento, se cancela
  y al soltarlo cae al piso como las demás mascotas; si cambian los monitores a
  mitad de un movimiento, también se cancela y cae al piso nuevo. Todas las
  posiciones quedan siempre dentro del área de trabajo del monitor.

**Asta** (`--pet asta`)

Asta de Black Clover, fan art chibi dibujado por código: pelo negro
despeinado y en puntas, con reflejos gris oscuro; cinta en la frente con la marca
del Toro Negro, túnica
negra con cuello blanco, ribetes y faja dorados, botas pesadas y la enorme
espada mata demonios (Demon-Slayer) siempre a su lado. Se dibuja en 64×64
píxeles lógicos escalados ×2.

- Reposo y caminata como el resto de los personajes, con la espada gigante
  apoyada a un costado o levantada al caminar.
- Tajo de anti-magia: blande la enorme espada en un arco con una estela roja y
  negra de anti-magia.
- Forma oscura: se envuelve en un aura roja y negra de anti-magia con alas
  oscuras que se agitan detrás de su silueta.
- Grito de batalla: levanta el puño y grita con energía, con destellos dorados.
- Se puede arrastrar y cae con gravedad hasta el piso como el resto; nunca se
  sienta ni se duerme.

**Pato** (`--pet pato`, alias `duck`)

Un pato de goma clásico, amarillo con pico naranja y brillito plástico, pensado
para acompañarte en las jornadas largas de trabajo. Está inspirado en la idea
de «explicarle tu problema al pato» (*rubber duck debugging*): cuando te
trabás con algo, contale en voz alta qué estás haciendo o qué te pasa; el pato
no responde ni hace ruido, pero ayuda a ordenar las ideas. Se dibuja en 64×64
píxeles lógicos escalados ×2, igual que los personajes.

- **Nunca camina ni se mueve solo** y no emite sonidos: se queda donde lo
  dejaste.
- Se puede arrastrar con el mouse como las demás, pero al soltarlo **queda
  exactamente donde lo soltaste**, siempre dentro del área de trabajo de algún
  monitor (no cae con gravedad).
- Su **posición se recuerda en la configuración** (igual que la del Arbolito)
  y se restaura al volver a abrir la app; si ese lugar ya no está en la
  pantalla, aparece abajo a la derecha del área de trabajo principal. Si hay
  varios patos, se acomodan con un pequeño desfase para no superponerse
  exactamente.
- Un **clic sin arrastrar** lo aplasta un instante con un globo de “¡Cuac!”.
- **Mira hacia el centro del monitor** donde está: en la mitad derecha mira
  hacia la izquierda y en la mitad izquierda mira hacia la derecha (en el
  medio exacto mira hacia la izquierda); se actualiza al soltarlo, al
  arrastrarlo y si cambia la disposición de monitores.
- En reposo se balancea suavemente y parpadea; cada 25-40 s hace uno de sus
  gestos en el lugar: inclina la cabeza como escuchando, asiente, se acicala
  las plumas, hace “¡Cuac!” o muestra una frase para pensar: “Contame…”,
  “¿Y eso por qué?”, “Paso a paso” o “Tomate un agua”.
- **Recordatorios de salud**, siempre activos (no hay nada que prender ni
  apagar) y solo mientras haya al menos un pato en pantalla:
  - **Agua** cada 1 h: “TOMATE UN AGUA”.
  - **Vista** cada 20 min (regla 20-20-20): “MIRÁ LEJOS 20 S”.
  - **Postura** cada 30 min: “SENTATE BIEN”.
  - **Estirarse** cada 2 h: “ESTIRATE”.
  Los textos van en mayúsculas, como “¡Cuac!”, en un globo que queda en
  pantalla con una animación de atención del pato **hasta que le hacés clic**.
  Ese clic cuenta como acuse de recibo: el pato hace el aplastado con “¡Cuac!”
  como confirmación y el plazo de ese recordatorio vuelve a empezar. Mientras
  hay un recordatorio pendiente el pato no hace sus gestos ni frases de
  siempre, pero se lo puede arrastrar igual. Si dos o más recordatorios
  coinciden se juntan en un solo globo con etiquetas cortas (por ejemplo
  “AGUA + VISTA”); si hay varios patos, solo uno muestra los globos. No suena
  nada.
  Los plazos se miden en tiempo real (reloj de pared), no en ticks: cada
  recordatorio cuenta desde que arranca la app o desde la última vez que lo
  aceptaste, así que un cuelgue del bucle o una suspensión no estiran los
  plazos. Si la PC estuvo suspendida o el proceso quedó detenido un rato
  largo, los recordatorios que ya vencieron aparecen juntos una sola vez en un
  globo y los que estaban a mitad de camino reinician su cuenta desde ese
  momento, así no te salta un aviso apenas volvés. Sin pato en pantalla no hay
  recordatorios; si agregás un pato desde el selector, los plazos empiezan a
  contar desde ese momento.

**Arbolito** (`--pet arbolito`, alias `arbol`, `tree`)

Un arbolito de Navidad decorado, quietecito y sin sonido, pensado para
acompañar las fiestas en el escritorio. Se dibuja en 64×64 píxeles lógicos
escalados ×2, de la altura de los personajes: pino verde en capas con tronco
marrón en una maceta roja, una estrella dorada arriba que destella suavemente,
luces de colores (rojo, amarillo, azul, verde y blanco), esferas brillantes,
una guirnalda de oropel y tres regalitos con moño al pie (siempre tres, sin
variantes por fecha).

- **Nunca camina, se sienta ni se duerme** y no hace gestos con el temporizador
  de 25-40 s: se queda quietecito con sus luces animadas.
- Las luces **parpadean suavemente** modulando el brillo (nunca se apagan de
  golpe) y el patrón cambia cada 15 s del reloj del estado: todos titilan
  despacio, una ola recorre las tiras de izquierda a derecha (*chase*) y dos
  grupos de colores (cálidos y fríos) se alternan en brillo.
- Si lo arrastrás y lo soltás, **cae con gravedad hasta el piso del monitor que
  tenga debajo** y se queda ahí, con el mismo mecanismo de caída que el resto.
  Al iniciar la app aparece apoyado en el piso.
- Un **clic sin arrastrar** lo hace temblar un instante: se balancea, las
  esferas se hamacan y todas las luces brillan fuerte un momento, y después
  vuelve al reposo.
- Su **posición se recuerda en la configuración** (igual que el Pato) y se
  restaura al volver a abrir la app, al iniciar con Windows o después de una
  actualización, siempre apoyado en el piso de su monitor; si ese monitor ya no
  está, se acomoda en el más cercano. Si hay varios arbolitos, se acomodan con
  un pequeño desfase para no superponerse exactamente. Sin posición guardada,
  aparece en el piso, abajo a la derecha del área de trabajo principal.

## Ícono de la aplicación

El `.exe` lleva incrustado un ícono de varios tamaños (16, 24, 32, 48, 64 y
256 px) generado por código a partir del gato de pixel art, el mismo arte que
usan la bandeja del sistema y la ventana del selector. Explorer, el escritorio
y la barra de tareas muestran la mascota en lugar del ícono genérico.

El archivo `assets/icon.ico` se regenera (solo si cambiás el arte) con:

```sh
cargo run --example make_icon -- assets/icon.ico
```

`build.rs` incrusta ese `.ico` en el `.exe` como recurso de Windows sin
necesitar `rc.exe` ni `windres`, así que no hace falta instalar herramientas
extra de compilación.

## Selector de mascotas

El selector se abre al iniciar cuando la app no recibe argumentos de línea de
comandos, y desde **Elegir mascotas…** en el menú de la bandeja. Es una ventana
fija titulada "Mascota virtual — Elegí tus mascotas" con una grilla de 18
tarjetas sin barra de desplazamiento, en tres filas (6 + 6 + 6) para Gato,
Perro, Vaca, Caballo, Pollo, Luffy, Zoro, Sanji, Tomoe, Law, Messi, Cristiano,
Leclerc, Pato, Ace, Spiderman, Arbolito y Asta. Cada tarjeta muestra una vista
previa animada grande, el nombre de la especie y un control `−` / cantidad / `+`.
Cada especie admite entre 0 y 10 mascotas y el total está limitado a 32.

El botón **Soltar mascotas** aplica la selección: la app agrega o quita
ventanas de mascotas para que las que están en pantalla coincidan exactamente
con las cantidades elegidas. En el pie del selector también está la casilla
**Iniciar con Windows**, que comparte el mismo estado y la misma lógica que la
opción del menú de la bandeja: al marcarla o desmarcarla el cambio se aplica en
el momento (sin necesidad de tocar **Soltar mascotas**), se lee al abrir el
selector y se vuelve a consultar periódicamente y al recuperar el foco para
reflejar cambios hechos desde la bandeja. Si falla, se muestra un mensaje en el
pie y la casilla conserva el estado real del registro. En el pie también se
muestra discretamente la versión actual (por ejemplo `v0.7.5`). Si hay una
versión nueva disponible, arriba de las tarjetas aparece el aviso **Hay una
nueva versión: vX.Y.Z** con el botón **Actualizar**: al hacer clic el selector
le pide a la app principal que descargue, verifique y aplique la actualización
(el selector nunca reemplaza el `.exe` por sí mismo). Si la actualización se
inició desde el selector, al reiniciar la versión nueva el selector se vuelve a
abrir solo cuando la app nueva ya está corriendo y el reinicio se confirmó, y
muestra la versión nueva en el pie. Si la actualización se inició desde la
bandeja, el selector no se abre solo. Cerrar el selector deja
las mascotas corriendo; la app sigue viviendo en la bandeja. Solo hay una copia
de la app activa a la vez; si la abrís de nuevo mientras ya está corriendo, le
pide a esa copia que muestre el selector.

La selección se guarda en `%APPDATA%\mascota-virtual\config.json` cada vez que
se aplica (se escribe de forma atómica con un archivo temporal). Ahí también se
guarda la posición de los patos y de los arbolitos; si el archivo viene de una
versión anterior y no tiene alguno de esos campos, se carga igual y la mascota
se ubica abajo a la derecha del área de trabajo principal (el Arbolito, además,
apoyado en el piso). La posición de patos y arbolitos solo se actualiza cuando
las mascotas vienen de la selección guardada o cuando aplicás el selector: una
ejecución suelta con `--count` o `--pets` no pisa las posiciones guardadas. Si
el archivo no existe o está corrupto, se usa un Gato por defecto. Para pruebas o ejecuciones de humo, la
variable de entorno `MASCOTA_VIRTUAL_CONFIG_DIR` reemplaza el directorio de
configuración.

## Usar las mascotas

- Agarrá una mascota sobre sus píxeles visibles y arrastrala con el mouse. Los
  píxeles transparentes y las zonas fuera de las mascotas dejan pasar los
  clics a las ventanas de abajo.
- Soltá el mouse y la mascota cae con gravedad hasta el borde inferior del área
  de trabajo del monitor que tenga debajo. La excepción es el Pato: queda
  exactamente donde lo soltaste, siempre dentro del área de trabajo de algún
  monitor, y recuerda ese lugar para la próxima vez. El Arbolito sí cae al piso
  del monitor, se queda ahí y también recuerda su posición para la próxima vez.
- Por su cuenta, todas las mascotas alternan caminatas largas (hasta 20 s,
  normalmente entre 8 y 20 s) con pausas cortas (2-5 s; reposo, o sentarse en
  los animales). Cada mascota tiene su propio reloj y cada 25-40 s (al azar,
  alrededor de 30 s) hace un gesto característico de 2-4 s (los gestos
  tranquilos, como la siesta del gato y la meditación de Zoro, duran más) y
  vuelve a caminar o descansar; los gestos nunca empiezan fuera de ese momento.
  En los animales: el gato duerme, el perro ladra con un globo de “¡Guau!”, la
  vaca y el caballo bajan la cabeza a comer pasto y el pollo picotea granos de
  maíz. Los personajes eligen al azar uno de sus movimientos propios cuando les
  toca el gesto. El Pato no camina ni se mueve solo: se queda donde lo dejaste,
  se balancea y parpadea en reposo, y cada 25-40 s hace su gesto en el lugar
  (inclinación de cabeza, saludo con la cabeza, acicalarse o una frase para
  pensar). Un clic sin arrastrar lo aplasta con un globo de “¡Cuac!”. El
  Arbolito tampoco camina: se queda en el piso con sus luces titilando (el
  patrón cambia cada 15 s) y un clic sin arrastrar lo hace temblar con las
  luces encendidas un momento.
- Podés arrastrar a tus mascotas con el mouse en cualquier momento.
- Si cambiás la barra de tareas (mostrarla u ocultarla automáticamente, moverla
  o cambiar su tamaño), la resolución, el DPI o los monitores mientras la app
  está abierta, las mascotas recalculan el piso al instante: las que quedan por
  debajo del nuevo borde del área de trabajo suben apoyadas sobre él, las que
  quedan elevadas caen con gravedad y las que estaban en un monitor que
  desapareció se acomodan en el más cercano. El Pato, que no cae, se acomoda
  dentro del área de trabajo sin cambiar de piso ni entrar en caída. Las
  mascotas se mantienen siempre por delante de la barra de tareas.

## Comportamientos de Luffy y Zoro

Luffy y Zoro nunca se sientan ni se duermen como los animales (igual que Sanji,
Tomoe, Law, Messi, Cristiano, Leclerc, Ace, Spiderman y Asta): cada uno tiene su
propio conjunto de comportamientos característicos, también elegidos al azar. Caminan hasta
20 s (normalmente entre 8 y 20 s), descansan 2-5 s y cada 25-40 s hacen uno
de sus gestos.

**Luffy**

- Reposo: sonríe con su gran sonrisa y de vez en cuando se acomoda el sombrero.
- Caminata saltarina.
- Come carne: sostiene un gran hueso con carne, mastica y hincha los cachetes.
- Gomu Gomu no Pistol: es uno de sus gestos característicos y aparece cuando
le toca el turno del gesto, como sus demás movimientos. Estira el brazo mucho
más lejos hacia el lado al que mira, con un puño grande y bien marcado y
líneas de velocidad, mantiene el puño extendido un instante y después lo
encoge de vuelta de golpe. Los pies quedan siempre apoyados en el piso.
- Se ríe a carcajadas con el cuerpo temblando y un globo de diálogo que dice
“Shishishi”.
- Salta de alegría con los brazos arriba y vuelve a quedar apoyado en el piso.

**Zoro**

- Reposo con los brazos cruzados.
- Caminata con una mano apoyada en las katanas, que descansan pegadas al
  haramaki y a la pierna.
- Entrenamiento con espada: desenvaina una katana y da un tajo con su arco de
filo.
- Se pierde: se detiene, mira a un lado y al otro con un globo de “?”, da la
vuelta y sigue caminando hacia el otro lado.
- Medita sentado con las piernas cruzadas, los ojos cerrados y un globo con
“…” (no se acuesta ni tiene “z”).
- Toma sake de una calabaza.

Ambos se pueden arrastrar y caer con gravedad como el resto: Luffy se ríe
mientras cuelga y Zoro queda gruñón con los brazos cruzados.

## Menú de la bandeja

Hacé clic en el ícono de la bandeja (con el botón derecho o izquierdo) para
abrir su menú:

- **Elegir mascotas…** — abre la ventana del selector de mascotas
- **Actualizar a vX.Y.Z** — aparece solamente cuando hay una versión nueva en
  GitHub: descarga el `.exe` de la release, verifica su SHA-256 y reinicia la
  app en la misma ruta conservando tus mascotas
- **Buscar actualizaciones** — vuelve a consultar GitHub ahora mismo y avisa si
  ya tenés la última versión o si hay una nueva
- **Iniciar con Windows** — activa o desactiva el inicio automático al
  iniciar sesión; muestra un tilde cuando está activo (también está disponible
  como casilla en el pie del selector)
- **Desinstalar** — aparece solamente cuando la app se abrió desde la copia
  instalada: pide confirmación y borra el programa, los accesos directos y el
  inicio con Windows sin tocar tus mascotas guardadas
- (separador)
- **Salir** — quita el ícono de la bandeja, cierra todas las ventanas de
  mascotas y termina la app limpiamente

El ícono de la bandeja se vuelve a agregar automáticamente si el Explorador de
Windows se reinicia.

## Iniciar con Windows

Podés activar o desactivar **Iniciar con Windows** desde el menú de la bandeja
o desde la casilla del pie del selector; ambas opciones leen y modifican el
mismo valor del registro. Al activarlo se crea el valor `MascotaVirtual` en
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` con la ruta completa
entre comillas del .exe actual más el argumento interno `--autostart`; al
iniciar sesión, la app restaura tus mascotas guardadas sin abrir el selector
(no requiere permisos de administrador).

El estado se lee del registro cada vez que se abre el menú y al abrir el
selector, y el selector lo vuelve a consultar cada pocos segundos y cuando la
ventana recupera el foco. Si la entrada guardada apunta a otra ruta (por
ejemplo, porque moviste el .exe a otra carpeta), la opción y la casilla
aparecen desmarcadas y al hacer clic se actualiza a la ruta actual. Para
desactivarlo, hacé clic cuando aparece marcado: se borra el valor del registro.
Si falla el cambio, el selector muestra el detalle del error en el pie y la
casilla refleja el estado real del registro.

## Llevarla a otra computadora

La compilación de release es un único `.exe` autocontenido: solo usa
bibliotecas que ya vienen con Windows (como `kernel32.dll`, `user32.dll`,
`gdi32.dll`, `msvcrt.dll` y `opengl32.dll`) y no necesita instalar nada extra.
OpenGL es parte de Windows, así que el selector también funciona en un Windows
limpio.

Para armar el paquete portátil, con Rust instalado en la máquina de
desarrollo:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package.ps1
```

El script compila en modo release, crea `dist/mascota-virtual/` con
`mascota-virtual.exe` y `LEEME.txt`, lo comprime en
`dist/mascota-virtual.zip`, y además deja `dist/mascota-virtual.exe` y
`dist/mascota-virtual.exe.sha256` (la suma SHA-256 del `.exe`) sueltos junto al
zip. Imprime las rutas de los tres archivos para subir a la Release (zip, exe y
sha256), el tamaño del zip y el hash. Es idempotente: en cada ejecución limpia
la salida anterior de `dist/`.

1. Copiá `dist/mascota-virtual.zip` a una memoria USB o a la otra PC.
2. En la otra computadora descomprimí el zip en una carpeta fija (por ejemplo,
   `C:\Users\<tu usuario>\MascotaVirtual`) y hacé doble clic en
   `mascota-virtual.exe`. No necesita permisos de administrador: la primera
   vez te ofrece instalarla en `%LOCALAPPDATA%\Programs\MascotaVirtual` con
   accesos directos, o podés elegir **No** para usarla portátil desde esa
   carpeta.
3. Si Windows SmartScreen muestra un aviso porque el .exe no tiene firma
   digital, elegí **Más información** → **Ejecutar de todas formas**.

La configuración (tu selección de mascotas) se guarda por usuario en
`%APPDATA%\mascota-virtual\config.json`; en una PC nueva se crea al aplicar
una selección en el selector. Si activás **Iniciar con Windows** en la otra PC,
se registra la ruta donde hayas copiado el .exe en esa computadora.

## Actualizar

La app se actualiza sola desde las Releases de
[github.com/AdrianZarate/desktop-pets](https://github.com/AdrianZarate/desktop-pets/releases):

- Al arrancar (unos 30 segundos después) y cada 24 horas consulta la última
  Release publicada. Al abrir el selector se consulta GitHub en el momento
  (si falla por falta de conexión o límite de la API, se usa el último
  resultado guardado). Si la etiqueta `vX.Y.Z` es más nueva que la versión de la
  app, avisa con una notificación en la bandeja, agrega la opción
  **Actualizar a vX.Y.Z** en el menú y muestra el aviso **Hay una nueva versión** con el
  botón **Actualizar** en el selector. Nunca actualiza sin que hagas clic.
- Al hacer clic descarga el asset `mascota-virtual.exe` de la Release,
  verifica su SHA-256 contra el asset `mascota-virtual.exe.sha256` y que sea
  un ejecutable de Windows válido (empieza con `MZ`), reemplaza el `.exe` en la
  misma carpeta y se reinicia conservando tus mascotas y la entrada de
  **Iniciar con Windows**. Si la app está instalada, se actualiza la copia de
  `%LOCALAPPDATA%\Programs\MascotaVirtual` y los accesos directos siguen
  funcionando. El proceso anterior espera que el nuevo avise que
  arrancó bien: si se cierra o no avisa a tiempo, lo termina, restaura la
  versión anterior y sigue funcionando. Si el nuevo falla después de arrancar,
  restaura la versión anterior y la vuelve a abrir sin mostrar el selector. Si
  la actualización se inició con el botón **Actualizar** del selector, la
  versión nueva vuelve a abrir el selector automáticamente una vez confirmado
  el reinicio (mostrando la versión nueva en el pie); si se inició desde la
  bandeja, el selector no se abre solo.
- Solo descarga por HTTPS desde `github.com`, `api.github.com`,
  `objects.githubusercontent.com` y `release-assets.githubusercontent.com`,
  con un tope de 64 MiB y siguiendo únicamente redirecciones a esos hosts.
  Si no hay conexión o la API falla, la app sigue funcionando normal y no
  muestra errores (salvo cuando pedís **Buscar actualizaciones** a mano, que
  avisa "No se pudo buscar actualizaciones").
- **Buscar actualizaciones** en el menú de la bandeja consulta en el momento y
  avisa "Ya tenés la última versión (vX.Y.Z)" si estás al día.

Para que una Release se pueda instalar automáticamente tiene que tener los
assets `mascota-virtual.exe` y `mascota-virtual.exe.sha256` (los genera
`scripts/package.ps1`). Si faltan, la app avisa que hay una versión nueva pero
no ofrece el botón de actualizar e indica la página de la Release.

También se puede actualizar a mano:

1. En el menú de la bandeja elegí **Salir** para cerrar la app y todas las
   mascotas.
2. Reemplazá `mascota-virtual.exe` en la misma carpeta por la versión nueva.
3. Volvé a abrirla. Tu selección guardada en
   `%APPDATA%\mascota-virtual\config.json` se conserva y **Iniciar con
   Windows** sigue funcionando sin cambios mientras el .exe quede en la misma
   ruta. Si lo movés a otra carpeta, volvé a activar **Iniciar con Windows**
   desde la bandeja para actualizar la ruta.

## Plataforma

Solo Windows 10/11 x64. La compilación usa el toolchain
`stable-x86_64-pc-windows-gnu`; no hace falta instalar las herramientas de
compilación de MSVC ni redistribuibles de Visual C++. El `.exe` de release solo
usa bibliotecas que ya vienen con Windows (como `msvcrt.dll`, `kernel32.dll`,
`user32.dll`, `gdi32.dll` y `opengl32.dll`), así que se puede copiar y ejecutar
sin instalar nada extra. La configuración de compilación (`.cargo/config.toml` y
`[profile.release]` con LTO, un solo codegen unit, `strip` y optimización por
tamaño) mantiene el `.exe` portátil chico y sin dependencias extra.
