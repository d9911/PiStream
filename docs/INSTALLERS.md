# 🏗️ Сборка PiStreamTerminal

Готовой программе не нужны Rust, Python и терминал. Всё, что ниже, нужно только тому, кто собирает её сам.

Проще всего собрать файлы на GitHub: отправьте изменения и откройте `command/Download`. Команда дождётся сборки и положит файлы для всех систем в `build`.

## 📦 Какие файлы получаются

| Система | Файлы | Где собираются |
| --- | --- | --- |
| 🪟 Windows x64 | установщик, один EXE, ZIP | на Windows или на GitHub |
| 🍎 macOS arm64, Intel | DMG, ZIP | на Mac с тем же процессором или на GitHub |
| 🍎 macOS, оба процессора | DMG, ZIP | на Mac из двух готовых ZIP или на GitHub |
| 🐧 Linux x86_64, aarch64 | AppImage, DEB, RPM, пакет Arch, TAR.GZ | на Ubuntu с тем же процессором или на GitHub |

Окно и консольная версия `pistream-cli` лежат в одном пакете. В отдельном EXE есть только окно. Полный список файлов выпуска хранится в `tools/release.py`.

## 🪟 Windows

```powershell
winget install Rustlang.Rustup Python.Python.3.13 JRSoftware.InnoSetup MSYS2.MSYS2
C:\msys64\usr\bin\pacman -S --needed diffutils m4 make mingw-w64-x86_64-gcc
```

Затем `command\Setup.cmd` и `command\Build.cmd`.

- GMP собирается только той версией Rust, которая сама сделана для GNU. Команды выбирают `stable-x86_64-pc-windows-gnu`, основная версия Rust на компьютере не меняется.
- Если MSYS2 стоит не в `C:\msys64`, задайте `MSYS2_ROOT`. Если не нашёлся Inno Setup, задайте в `ISCC` полный путь к `ISCC.exe`.
- MSYS2 [постепенно убирает набор MINGW64](https://www.msys2.org/news/). Поэтому GitHub собирает программы для Windows на Linux компилятором MinGW-w64, а на Windows только делает установщик и проверяет его.
- Программы проверяются на лишние DLL: нужны только те, что есть в самой Windows.
- Установщик работает без прав администратора и не заменяет открытую программу. Сохранённые результаты он не удаляет.

## 🍎 macOS

Нужны Rust, Python 3.11 или новее и `xcode-select --install`. Затем `sh command/Setup.command` и `sh command/Build.command`.

- Инструменты для DMG ставятся в `app/target/packaging/tools`, системный Python не меняется.
- Подпись по умолчанию локальная. Свой Developer ID можно задать в `PISTREAM_SIGNING_IDENTITY`. Нотаризации нет.
- Общая программа для двух процессоров: положите в `build` оба ZIP и запустите `make -C command universal`.

## 🐧 Linux

```sh
sudo sh tools/linux-packages.sh
sh command/Setup.command
sh command/Build.command
```

Скрипт рассчитан на Ubuntu 22.04 и новее. Пакеты работают там, где glibc не старее, чем на компьютере сборки. GitHub собирает их в Ubuntu 22.04, поэтому нужна glibc 2.35.

- DEB, RPM и пакет Arch ставят программу в `/opt/pistreamterminal`, команды `pistreamterminal` и `pistream-cli` в `/usr/bin`.
- Файл `package-kind` рядом с программой говорит кнопке обновления, какой пакет предложить. В DEB его нет.
- AppImage содержит библиотеки `libxkbcommon` и `libxcb-xkb`. Он берёт их, только если в системе их нет.
- Загрузчик AppImage скачивается один раз с GitHub, его контрольная сумма записана в `tools/builder/linux.py`.
- DEB не даёт обновить или удалить открытую программу.

## 🧮 GMP и пробелы в пути

GMP и MPFR собираются из исходного кода пакета `gmp-mpfr-sys`, это самая долгая часть. Они не умеют собираться в папке с пробелом в имени. На macOS и Linux скрипт сначала собирает их во временной папке, на Windows подключает папку сборки как временный диск.

При ошибке прежние файлы в `build` остаются на месте: новые заменяют их, только когда готовы все.

## 🏷️ Выпуск новой версии

1. `command/Release` записывает версию в `app/Cargo.toml`, `app/Cargo.lock` и три README. Команды Git он только печатает.
2. Опишите версию в [CHANGELOG.md](CHANGELOG.md): этот текст станет описанием выпуска.
3. Сделайте коммит и push в `master`. Тег GitHub создаст сам.

`release.yml` собирает 19 файлов, проверяет их и публикует выпуск. Если хоть одна сборка или проверка не удалась, ничего не публикуется: исправьте ошибку и отправьте ту же версию ещё раз. Чтобы собрать файлы без публикации, запустите **Release** вручную на вкладке Actions.

По файлу `latest.json` программа узнаёт о новой версии, но только после нажатия «Проверить обновления». Контрольная сумма защищает от повреждения файла. Она лежит там же, где сам файл, поэтому не заменяет платную подпись Apple или Windows.

## 📜 Согласие с условиями

Тексты: `app/assets/terms/ru.txt`, `en.txt`, `es.txt`. На Windows их показывает установщик, на macOS и Linux программа при первом запуске. Ответ хранится в файле `accepted-terms`: `%LOCALAPPDATA%\PiStreamTerminal`, `~/Library/Application Support/PiStreamTerminal` или `~/.config/pistreamterminal`. Если смысл условий изменился, увеличьте число в `app/assets/terms/version.txt`: программа спросит снова.

## 🧪 Что проверено

| Когда | Где | Что |
| --- | --- | --- |
| 30.12.2026 | Ubuntu 24.04 arm64 | все пять пакетов собраны; DEB установлен и удалён, его окно и окно AppImage открываются, DEB, AppImage и TAR.GZ считают 1 000 знаков |
| 30.12.2026 | Linux, компилятор MinGW-w64 | программы для Windows собираются, иконка внутри, чужих DLL нет; на самой Windows не запускались |
| 23.12.2026 | Ubuntu 24.04 amd64 | DEB собран, установлен и удалён, обновление найдено и скачано с проверкой суммы |
| 23.12.2026 | Inno Setup под Wine | установщик с заглушкой вместо программы: согласие, установка, удаление |
| 26.10.2026 | macOS arm64 | DMG собран, программа из него открывается, консольная версия считает верно |
| 26.10.2026 | Ubuntu 24.04 arm64 | DEB, обновление и удаление, отказ при открытой программе |

Ещё не проверено человеком: Mac с Intel, общая программа для двух процессоров, Fedora, Arch и полноценный Wayland. Проверки в `release.yml` ставят пакеты на Fedora и Arch и считают 1 000 знаков, но окно там не открывают.

## 🔗 Источники

- [gmp-mpfr-sys: сборка](https://docs.rs/gmp-mpfr-sys/1.7.1/gmp_mpfr_sys/index.html)
- [MSYS2: наборы инструментов](https://www.msys2.org/docs/environments/)
- [Inno Setup: AppMutex](https://jrsoftware.org/ishelp/topic_setup_appmutex.htm)
- [AppImage: загрузчик](https://github.com/AppImage/type2-runtime)
