# PiStreamTerminal

<img src="../assets/icons/pistream-512.png" alt="PiStreamTerminal" width="112">

[English](../README.md) · [Русский](README.ru.md) · [Español](README.es.md)

[![Check](https://github.com/d9911/PiStream/actions/workflows/check.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/check.yml)
[![Windows](https://github.com/d9911/PiStream/actions/workflows/windows.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/windows.yml)
![version: 0.3.0](https://img.shields.io/badge/version-0.3.0-E00B41)
[![License: GPL v3](https://img.shields.io/badge/license-GPL_v3-A42E2B?logo=gplv3&logoColor=white)](../LICENSE)
![Last commit](https://img.shields.io/github/last-commit/d9911/PiStream?color=FF385C)

![macOS: 11+](https://img.shields.io/badge/macOS-11%2B-000000?logo=apple&logoColor=white)
![Windows: x64](https://img.shields.io/badge/Windows-x64-0078D4)
![Linux: X11 | Wayland](https://img.shields.io/badge/Linux-X11_%7C_Wayland-FCC624?logo=linux&logoColor=black)

![Rust: 1.94+](https://img.shields.io/badge/Rust-1.94%2B-B7410E?logo=rust&logoColor=white)
![GUI: egui | eframe 0.35](https://img.shields.io/badge/GUI-egui_%7C_eframe_0.35-E00B41)
![OpenGL: glow](https://img.shields.io/badge/OpenGL-glow-5586A4?logo=opengl&logoColor=white)
![GMP | MPFR: rug 1.30](https://img.shields.io/badge/GMP_%7C_MPFR-rug_1.30-A42E2B?logo=gnu&logoColor=white)
![Tokio: 1.54](https://img.shields.io/badge/Tokio-1.54-2B5B84?logo=tokio&logoColor=white)
![architecture: hexagonal](https://img.shields.io/badge/architecture-hexagonal-3C6E71)

![π: 3.14159265358979…](https://img.shields.io/badge/%CF%80-3.14159265358979%E2%80%A6-FF385C)
![digits: 1 to 1,000,000](https://img.shields.io/badge/digits-1_to_1%2C000%2C000-E00B41)
![algorithms: 4](https://img.shields.io/badge/algorithms-4-FF385C)
![Chudnovsky: binary splitting](https://img.shields.io/badge/Chudnovsky-binary_splitting-8E2DE2?logo=latex&logoColor=white)
![Gauss–Legendre: AGM](https://img.shields.io/badge/Gauss%E2%80%93Legendre-AGM-5F2EEA?logo=latex&logoColor=white)
![Machin: 1706](https://img.shields.io/badge/Machin-1706-B8860B?logo=latex&logoColor=white)

![precision: arbitrary](https://img.shields.io/badge/precision-arbitrary-0B7A75)
![checked against: MPFR](https://img.shields.io/badge/checked_against-MPFR-0B7A75)
![Clippy: deny warnings](https://img.shields.io/badge/Clippy-deny_warnings-B7410E?logo=rust&logoColor=white)
![themes: light | dark](https://img.shields.io/badge/themes-light_%7C_dark-444B5A)
![works: offline](https://img.shields.io/badge/works-offline-2E8B57)
![telemetry: none](https://img.shields.io/badge/telemetry-none-2E8B57)

**¿Cuántos decimales de π necesitas?** Elige cualquier cantidad entre uno y un millón: PiStreamTerminal los calcula en su propia ventana, en tu ordenador y sin internet.

![100.000 decimales con el tema claro, luego un millón con otro algoritmo y el tema oscuro, luego el historial](demo.gif)

## Instalación

Descarga el instalador de tu sistema desde la [última versión](https://github.com/d9911/PiStream/releases/latest):

| Sistema | Archivo |
| --- | --- |
| macOS 11+, Apple silicon | `PiStreamTerminal-…-macos-arm64.dmg` |
| macOS 11+, Intel | `PiStreamTerminal-…-macos-x86_64.dmg` |
| Windows x64 | `PiStreamTerminal-…-windows-x86_64-setup.exe` |
| Ubuntu 22.04 y posteriores | `pistreamterminal_…_amd64.deb` o `…_arm64.deb` |
| Otro Linux | `PiStreamTerminal-…-linux-….tar.gz` |

Antes del primer cálculo el programa pide aceptar las [condiciones y la exención de responsabilidad](../packaging/terms/es.txt); en Windows lo pide el instalador.

Los instaladores no tienen firma de pago, así que el sistema avisa de un desarrollador desconocido. En macOS permite el programa en **Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente**. Puedes comprobar el archivo con `SHA256SUMS`.

**Actualización:** pulsa **Проверить обновления** (Buscar actualizaciones) en el programa. Encuentra la versión nueva en GitHub, descarga el instalador, comprueba su SHA-256 y lo abre; en Linux muestra el comando que debes ejecutar. Sin esa pulsación el programa no se conecta a internet.

## Ejecutar desde el código fuente

Descarga el proyecto y abre el archivo de tu sistema. Abre el programa y, si no hay una versión compilada, primero la compila.

| Sistema | Archivo | Cómo abrirlo |
| --- | --- | --- |
| macOS | [`PiStream-macOS.command`](../PiStream-macOS.command) | doble clic |
| Windows | [`PiStream-Windows.bat`](../PiStream-Windows.bat) | doble clic |
| Linux | [`PiStream-Linux.sh`](../PiStream-Linux.sh) | `./PiStream-Linux.sh` en un terminal o **Ejecutar como programa** en el gestor de archivos |

El primer inicio compila GMP y el programa y tarda varios minutos. Los siguientes son rápidos.

Antes del primer inicio necesitas [Rust](https://rustup.rs) 1.94 o posterior y herramientas de C:

- **macOS:** `xcode-select --install`
- **Windows:** [MSYS2](https://www.msys2.org) y, en su ventana MINGW64, `pacman -S --needed diffutils m4 make mingw-w64-x86_64-gcc`
- **Ubuntu:** `sudo apt-get install build-essential m4 diffutils`; si aún falta alguna biblioteca, la lista completa está en [INSTALLERS.md](INSTALLERS.md)

Si falta algo, el archivo indica qué instalar. No instala programas del sistema por su cuenta; en Windows solo añade el destino de Rust `x86_64-pc-windows-gnu`.

Si macOS bloquea un archivo de un ZIP descargado, permítelo en **Ajustes del Sistema → Privacidad y seguridad** u obtén el proyecto con `git clone`.

¿Prefieres la consola? Añade `--cli`: `./PiStream-Linux.sh --cli`, `./PiStream-macOS.command --cli` o `PiStream-Windows.bat --cli`.

## Funciones

- Calcula de 1 a 1.000.000 de decimales y redondea el último.
- Ofrece cuatro algoritmos para compararlos con el mismo número.
- La ventana no se bloquea: el cálculo va en su propio hilo y se detiene con un botón o con Esc.
- Copia el número completo o lo guarda como `.txt`. La ventana muestra los primeros 2.000 decimales.
- Recuerda los últimos 12 resultados hasta que cierras el programa.
- Tiene tema claro y oscuro. La interfaz está en ruso.
- Inicia el cálculo con Cmd+Enter o Ctrl+Enter.

## Capturas

| Tema claro | Tema oscuro |
| --- | --- |
| ![Tema claro](screenshots/light.png) | ![Tema oscuro](screenshots/dark.png) |

| Cuatro algoritmos | Un millón de decimales en camino |
| --- | --- |
| ![Cuatro algoritmos](screenshots/algorithms.png) | ![Un millón de decimales en camino](screenshots/running.png) |

| Un millón de decimales, listo | Historial de la sesión |
| --- | --- |
| ![Un millón de decimales, listo](screenshots/million.png) | ![Historial de la sesión](screenshots/history.png) |

| Condiciones antes del primer inicio | Hay una versión nueva |
| --- | --- |
| ![Condiciones antes del primer inicio](screenshots/terms.png) | ![Hay una versión nueva](screenshots/update.png) |

## Las matemáticas

**La serie de Chudnovsky** añade unos 14 decimales con cada término. *Binary splitting* calcula la misma suma como un árbol de números enteros; la versión directa suma los términos uno a uno.

$$\frac{1}{\pi}=12\sum_{k=0}^{\infty}\frac{(-1)^k\,(6k)!\,(13591409+545140134k)}{(3k)!\,(k!)^3\,640320^{3k+3/2}}$$

**Gauss–Legendre (AGM)** parte de $a_0=1,\ b_0=\tfrac{1}{\sqrt2},\ t_0=\tfrac14,\ p_0=1$ y en cada paso duplica aproximadamente los decimales correctos. La versión de consola lo llama «Borwein».

$$\pi\approx\frac{(a_n+b_n)^2}{4t_n}$$

**La fórmula de Machin**, de 1706, solo necesita dos arcotangentes.

$$\frac{\pi}{4}=4\arctan\frac{1}{5}-\arctan\frac{1}{239}$$

## Velocidad

| Algoritmo | 1.000 | 10.000 | 100.000 | 1.000.000 |
| --- | ---: | ---: | ---: | ---: |
| Chudnovsky, binary splitting | 0,0001 s | 0,0009 s | 0,022 s | 0,69 s |
| Gauss–Legendre, AGM | 0,0001 s | 0,0020 s | 0,076 s | 1,40 s |
| Machin | 0,0026 s | 0,74 s | 92,9 s | — |
| Chudnovsky, directo | 0,0003 s | 0,070 s | — | — |

Mediana de tres ejecuciones del 23 de diciembre de 2026: una máquina en la nube con dos núcleos de un Intel Xeon a 2,10 GHz, Linux, Rust 1.97, compilación release. El guion significa que no se midió. En tu ordenador los tiempos serán otros.

## Desarrollo

| Comando | Qué hace |
| --- | --- |
| `make dev` | compila y abre la ventana |
| `make cli` | versión de consola |
| `make check` | formato, Clippy estricto y pruebas |
| `make build` | instalador para el sistema actual |
| `cargo bench` | mediciones de velocidad |

En Windows usa `./package.ps1 dev`, `cli`, `check` o `build`. Instaladores, requisitos y qué se ha probado: [INSTALLERS.md](INSTALLERS.md) (en ruso). La versión de consola también tiene Ultra Scale, un modo que escribe los decimales en un archivo mientras calcula.

Las pruebas comparan los cuatro algoritmos con la constante π de la biblioteca MPFR con 1, 5, 10, 50, 100 y 1.000 decimales.

### Publicar una versión

`make release VERSION=0.4.0` escribe la versión en todos los archivos y muestra los comandos de Git. Después de enviar la etiqueta `v0.4.0`, GitHub compila los instaladores para todos los sistemas, los prueba y publica la versión; los programas ya instalados ven entonces la actualización. Para ensayar sin publicar, inicia **Release** a mano en la pestaña Actions.

## Estructura

```text
PiStream-macOS.command   inicio en macOS
PiStream-Windows.bat     inicio en Windows
PiStream-Linux.sh        inicio en Linux
src/
  calculation.rs         los cuatro algoritmos, se pueden cancelar
  desktop/               ventana, temas, historial
  bin/pistream-cli.rs    versión de consola
  domain/ ports/ adapters/   núcleo hexagonal de la versión de consola
tests/ benches/          pruebas de integración y mediciones
scripts/                 inicio, empaquetado y scripts auxiliares
packaging/ assets/       ajustes de los instaladores e iconos
resources/               notas sobre arquitectura y pruebas
docs/                    traducciones, capturas, instaladores, archivo
```

## Autor y licencia

Denis Gutsuliak · [d9911.org](https://d9911.org/) · 2025–2026

Licencia: [GNU GPL v3](../LICENSE). GMP y MPFR llegan con el paquete [gmp-mpfr-sys](https://crates.io/crates/gmp-mpfr-sys) bajo sus propias licencias; los instaladores incluyen los textos de las licencias de las bibliotecas.
