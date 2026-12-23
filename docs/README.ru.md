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

**Сколько знаков π вам нужно?** Выберите любое количество от одного до миллиона: PiStreamTerminal посчитает их в отдельном окне, на вашем компьютере и без интернета.

![100 000 знаков в светлой теме, потом миллион знаков другим алгоритмом в тёмной теме, потом история](demo.gif)

## Установка

Возьмите установщик для своей системы из [последнего выпуска](https://github.com/d9911/PiStream/releases/latest):

| Система | Файл |
| --- | --- |
| macOS 11+, Apple silicon | `PiStreamTerminal-…-macos-arm64.dmg` |
| macOS 11+, Intel | `PiStreamTerminal-…-macos-x86_64.dmg` |
| Windows x64 | `PiStreamTerminal-…-windows-x86_64-setup.exe` |
| Ubuntu 22.04 и новее | `pistreamterminal_…_amd64.deb` или `…_arm64.deb` |
| Другой Linux | `PiStreamTerminal-…-linux-….tar.gz` |

Перед первым расчётом программа попросит принять [условия и отказ от ответственности](../packaging/terms/ru.txt); на Windows об этом спрашивает установщик.

У установщиков нет платной подписи, поэтому система предупредит о неизвестном разработчике. На macOS разрешите программу в **Системные настройки → Конфиденциальность и безопасность → Всё равно открыть**. Проверить файл можно по `SHA256SUMS` из выпуска.

**Обновление:** нажмите в программе **«Проверить обновления»**. Она найдёт новую версию на GitHub, скачает установщик, сверит SHA-256 и откроет его; на Linux покажет команду для установки. Без этого нажатия программа в сеть не выходит.

## Запуск из исходного кода

Скачайте проект и откройте файл для своей системы. Он открывает программу, а если готовой сборки нет, сначала собирает её.

| Система | Файл | Как открыть |
| --- | --- | --- |
| macOS | [`PiStream-macOS.command`](../PiStream-macOS.command) | двойной щелчок |
| Windows | [`PiStream-Windows.bat`](../PiStream-Windows.bat) | двойной щелчок |
| Linux | [`PiStream-Linux.sh`](../PiStream-Linux.sh) | `./PiStream-Linux.sh` в терминале или **«Запустить как программу»** в файловом менеджере |

При первом запуске собираются GMP и сама программа, это занимает несколько минут. Дальше запуск быстрый.

До первого запуска нужны [Rust](https://rustup.rs) 1.94 или новее и инструменты C:

- **macOS:** `xcode-select --install`
- **Windows:** [MSYS2](https://www.msys2.org), затем в его окне MINGW64 `pacman -S --needed diffutils m4 make mingw-w64-x86_64-gcc`
- **Ubuntu:** `sudo apt-get install build-essential m4 diffutils`; если не хватит библиотеки, полный список есть в [INSTALLERS.md](INSTALLERS.md)

Если чего-то не хватает, файл напишет, что установить. Системные программы он сам не ставит; на Windows только добавляет цель Rust `x86_64-pc-windows-gnu`.

Если macOS блокирует файл из скачанного ZIP, разрешите его в **Системные настройки → Конфиденциальность и безопасность** или получите проект через `git clone`.

Нужна консоль? Добавьте `--cli`: `./PiStream-Linux.sh --cli`, `./PiStream-macOS.command --cli` или `PiStream-Windows.bat --cli`.

## Возможности

- Считает от 1 до 1 000 000 знаков после запятой и округляет последний.
- Предлагает четыре алгоритма: их можно сравнить на одном и том же числе.
- Окно не зависает: расчёт идёт в отдельном потоке, остановить его можно кнопкой или Esc.
- Копирует число целиком или сохраняет в `.txt`. В самом окне видны первые 2 000 знаков.
- Помнит последние 12 результатов, пока программа открыта.
- Есть светлая и тёмная темы. Интерфейс на русском языке.
- Расчёт запускается по Cmd+Enter или Ctrl+Enter.

## Скриншоты

| Светлая тема | Тёмная тема |
| --- | --- |
| ![Светлая тема](screenshots/light.png) | ![Тёмная тема](screenshots/dark.png) |

| Четыре алгоритма | Миллион знаков считается |
| --- | --- |
| ![Четыре алгоритма](screenshots/algorithms.png) | ![Миллион знаков считается](screenshots/running.png) |

| Миллион знаков готов | История сессии |
| --- | --- |
| ![Миллион знаков готов](screenshots/million.png) | ![История сессии](screenshots/history.png) |

| Условия перед первым запуском | Вышла новая версия |
| --- | --- |
| ![Условия перед первым запуском](screenshots/terms.png) | ![Вышла новая версия](screenshots/update.png) |

## Математика

**Ряд Чудновских** добавляет около 14 знаков с каждым членом. *Binary splitting* считает ту же сумму деревом целых чисел, а прямой вариант складывает члены по одному.

$$\frac{1}{\pi}=12\sum_{k=0}^{\infty}\frac{(-1)^k\,(6k)!\,(13591409+545140134k)}{(3k)!\,(k!)^3\,640320^{3k+3/2}}$$

**Гаусс—Лежандр (AGM)** начинает с $a_0=1,\ b_0=\tfrac{1}{\sqrt2},\ t_0=\tfrac14,\ p_0=1$ и на каждом шаге примерно удваивает число верных знаков. В консольной версии он называется «алгоритм Борвейна».

$$\pi\approx\frac{(a_n+b_n)^2}{4t_n}$$

**Формуле Мачина** 1706 года хватает двух арктангенсов.

$$\frac{\pi}{4}=4\arctan\frac{1}{5}-\arctan\frac{1}{239}$$

## Скорость

| Алгоритм | 1 000 | 10 000 | 100 000 | 1 000 000 |
| --- | ---: | ---: | ---: | ---: |
| Чудновский, binary splitting | 0,0001 с | 0,0009 с | 0,022 с | 0,69 с |
| Гаусс—Лежандр, AGM | 0,0001 с | 0,0020 с | 0,076 с | 1,40 с |
| Мачин | 0,0026 с | 0,74 с | 92,9 с | — |
| Чудновский, прямой | 0,0003 с | 0,070 с | — | — |

Медиана трёх запусков 23 декабря 2026 года: облачная машина с двумя ядрами Intel Xeon 2,10 ГГц, Linux, Rust 1.97, release-сборка. Прочерк значит, что замера не было. На вашем компьютере время будет другим.

## Разработка

| Команда | Что делает |
| --- | --- |
| `make dev` | собрать и открыть окно |
| `make cli` | консольная версия |
| `make check` | форматирование, строгий Clippy и тесты |
| `make build` | установщик для текущей системы |
| `cargo bench` | замеры скорости |

На Windows используйте `./package.ps1 dev`, `cli`, `check` или `build`. Установщики, требования и что было проверено: [INSTALLERS.md](INSTALLERS.md). В консольной версии есть ещё режим Ultra Scale, который пишет знаки в файл по ходу расчёта.

Тесты сравнивают все четыре алгоритма с константой π из библиотеки MPFR на 1, 5, 10, 50, 100 и 1 000 знаков.

### Выпуск новой версии

`make release VERSION=0.4.0` записывает версию во все файлы и печатает команды Git. После отправки тега `v0.4.0` GitHub собирает установщики для всех систем, проверяет их и публикует выпуск, а уже установленные программы видят обновление. Чтобы проверить сборку без публикации, запустите **Release** вручную на вкладке Actions.

## Структура

```text
PiStream-macOS.command   запуск на macOS
PiStream-Windows.bat     запуск на Windows
PiStream-Linux.sh        запуск на Linux
src/
  calculation.rs         четыре алгоритма, расчёт можно отменить
  desktop/               окно, темы, история
  bin/pistream-cli.rs    консольная версия
  domain/ ports/ adapters/   гексагональное ядро консольной версии
tests/ benches/          интеграционные тесты и замеры
scripts/                 запуск, упаковка, вспомогательные скрипты
packaging/ assets/       настройки установщиков и иконки
resources/               заметки об архитектуре и тестах
docs/                    переводы, скриншоты, установщики, архив
```

## Автор и лицензия

Denis Gutsuliak · [d9911.org](https://d9911.org/) · 2025–2026

Лицензия: [GNU GPL v3](../LICENSE). GMP и MPFR подключены через пакет [gmp-mpfr-sys](https://crates.io/crates/gmp-mpfr-sys) со своими лицензиями; в установщики входят тексты лицензий библиотек.
