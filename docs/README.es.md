<div align="center">

<img src="../app/assets/icons/pistream-512.png" width="120" alt="">

# PiStreamTerminal

🌐 [English](../README.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh.md) · [हिन्दी](README.hi.md) · [Українська](README.uk.md) · [Русский](README.ru.md)

<img alt="Rust 1.94+" src="https://img.shields.io/badge/Rust%201.94%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white"> <img alt="egui" src="https://img.shields.io/badge/egui-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA0aDE4djE2SDN6TTMgOWgxOE02IDYuNTAwaC4xMDAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="OpenGL" src="https://img.shields.io/badge/OpenGL-5586A4?style=for-the-badge&amp;logo=opengl&amp;logoColor=white"> <img alt="GMP" src="https://img.shields.io/badge/GMP-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="MPFR" src="https://img.shields.io/badge/MPFR-7A2E8F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="Tokio" src="https://img.shields.io/badge/Tokio-2B5B84?style=for-the-badge&amp;logo=tokio&amp;logoColor=white"> <img alt="Noto fonts" src="https://img.shields.io/badge/Noto%20fonts-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Criterion" src="https://img.shields.io/badge/Criterion-3C6E71?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNSAyMHYtNU0xMCAyMFYxMU0xNSAyMFY4TTIwIDIwVjQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Clippy" src="https://img.shields.io/badge/Clippy-B7410E?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAxMmw1IDVMMjAgNiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="ureq + rustls" src="https://img.shields.io/badge/ureq%20%2B%20rustls-0B6B3F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSI4IiBjeT0iMTUiIHI9IjQiLz48cGF0aCBkPSJNMTEgMTJsOS05TTE2IDdsMyAzIi8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="SHA-256" src="https://img.shields.io/badge/SHA--256-4B5563?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDN2NmMwIDUtNCA4LTggOS00LTEtOC00LTgtOVY2ek04LjUwMCAxMmwyLjUwMCAyLjUwMCA0LjUwMC01Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="Python 3.11+" src="https://img.shields.io/badge/Python%203.11%2B-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white"> <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-264B99?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Zig" src="https://img.shields.io/badge/Zig-B8720A?style=for-the-badge&amp;logo=zig&amp;logoColor=white"> <img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> <img alt="SquashFS" src="https://img.shields.io/badge/SquashFS-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="GNU Make" src="https://img.shields.io/badge/GNU%20Make-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="GitHub Actions" src="https://img.shields.io/badge/GitHub%20Actions-1F6FD1?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white"> <img alt="Mermaid" src="https://img.shields.io/badge/Mermaid-C2255C?style=for-the-badge&amp;logo=mermaid&amp;logoColor=white"> <img alt="LaTeX" src="https://img.shields.io/badge/LaTeX-008080?style=for-the-badge&amp;logo=latex&amp;logoColor=white"> <img alt="Markdown" src="https://img.shields.io/badge/Markdown-000000?style=for-the-badge&amp;logo=markdown&amp;logoColor=white">

<img alt="De 1 a 10.000.000 decimales" src="https://img.shields.io/badge/De%201%20a%2010.000.000%20decimales-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="4 algoritmos" src="https://img.shields.io/badge/4%20algoritmos-8E2DE2?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA3YzEtMiAyLTIgNC0yaDEyTTkgNWMwIDYtMSAxMS00IDE0TTE1IDV2MTFjMCAyIDEgMyA0IDIiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Chudnovsky" src="https://img.shields.io/badge/Chudnovsky-8E2DE2?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgNHY0TTEyIDhMNiAxNE0xMiA4bDYgNk02IDE0bC0zIDZNNiAxNGwzIDZNMTggMTRsLTMgNk0xOCAxNGwzIDYiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Gauss–Legendre" src="https://img.shields.io/badge/Gauss%E2%80%93Legendre-5F2EEA?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMjAgMTJhOCA4IDAgMSAxLTMtNk0xNyAydjRoLTQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Machin, 1706" src="https://img.shields.io/badge/Machin%2C%201706-B8860B?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAyMEwyMCA2TTQgMjBoMTdNMTEgMjBjMC0zLTEtNC0yLTUiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Comparado con MPFR" src="https://img.shields.io/badge/Comparado%20con%20MPFR-0B7A75?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAxMmw1IDVMMjAgNiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="Claro y oscuro" src="https://img.shields.io/badge/Claro%20y%20oscuro-444B5A?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSI4Ii8%2BPHBhdGggZD0iTTEyIDR2MTZNMTUgNnYxMk0xOCA4djgiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Funciona sin internet" src="https://img.shields.io/badge/Funciona%20sin%20internet-2E8B57?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA5YzUtNSAxMy01IDE4IDBNNyAxM2MzLTMgNy0zIDEwIDBNMTIgMThoLjEwME00IDIwTDIwIDQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Sin telemetría" src="https://img.shields.io/badge/Sin%20telemetr%C3%ADa-2E8B57?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyAxMmM0LTggMTQtOCAxOCAwLTQgOC0xNCA4LTE4IDB6TTQgMjBMMjAgNCIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="11 idiomas" src="https://img.shields.io/badge/11%20idiomas-3557B0?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSI5Ii8%2BPHBhdGggZD0iTTMgMTJoMThNMTIgM2MtNiA2LTYgMTIgMCAxOE0xMiAzYzYgNiA2IDEyIDAgMTgiLz48L3N2Zz4%3D&amp;logoColor=white">

**¿Cuántos decimales de π necesitas?** Elige cualquier cantidad entre uno y diez millones: PiStreamTerminal los calcula en su propia ventana, en tu ordenador y sin internet. 🥧

<a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="macOS 11+" src="https://img.shields.io/badge/macOS%2011%2B-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Debian" src="https://img.shields.io/badge/Debian-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Fedora" src="https://img.shields.io/badge/Fedora-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Arch Linux" src="https://img.shields.io/badge/Arch%20Linux-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a>

<a href="https://github.com/d9911/PiStream/releases/latest"><b>Descargar</b></a> · <a href="CHANGELOG.md">Historial de versiones</a> · <a href="https://github.com/d9911/PiStream/issues">Comentarios</a> · <a href="https://d9911.org/">Web del autor</a>

[![Release](https://img.shields.io/github/v/release/d9911/PiStream?label=release&color=e00b41)](https://github.com/d9911/PiStream/releases/latest) [![Downloads](https://img.shields.io/github/downloads/d9911/PiStream/total?color=ff385c)](https://github.com/d9911/PiStream/releases) [![Check](https://github.com/d9911/PiStream/actions/workflows/check.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/check.yml) [![Release build](https://github.com/d9911/PiStream/actions/workflows/release.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/release.yml) [![Last commit](https://img.shields.io/github/last-commit/d9911/PiStream?color=8e2de2)](https://github.com/d9911/PiStream/commits) [![Stars](https://img.shields.io/github/stars/d9911/PiStream?style=flat&color=f4b740)](https://github.com/d9911/PiStream/stargazers)
![version: 0.3.3](https://img.shields.io/badge/version-0.3.3-E00B41)

<img src="demo.gif" width="900" alt="Un cumpleaños encontrado en π; después los decimales se convierten en un camino y en un mosaico, con el tema claro y el oscuro">

</div>

## ✨ Qué sabe hacer

<table>
<tr>
<td width="33%" valign="top"><h3>🎂 Encuéntrate en π</h3>escribe un cumpleaños o cualquier número y mira su lugar entre los decimales; hay una imagen lista para compartir</td>
<td width="33%" valign="top"><h3>🎨 π como imagen</h3>un camino o un mosaico de hasta un millón de decimales, que se guarda como fondo de ordenador o de móvil</td>
<td width="33%" valign="top"><h3>🔢 Hasta diez millones</h3>cualquier cantidad de decimales de 1 a 10.000.000; el último se redondea</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>📊 Estadísticas</h3>con qué frecuencia aparece cada cifra y dónde está la serie más larga de una misma cifra</td>
<td width="33%" valign="top"><h3>🧮 Cuatro algoritmos</h3>calcula el mismo número de cuatro maneras y compara el tiempo</td>
<td width="33%" valign="top"><h3>🪟 La ventana no se bloquea</h3>el cálculo va en su propio hilo y se detiene con un botón o con <kbd>Esc</kbd></td>
</tr>
<tr>
<td width="33%" valign="top"><h3>📋 Copiar o guardar</h3>el número completo va al portapapeles o a un archivo <code>.txt</code>; la ventana muestra los primeros 2.000 decimales</td>
<td width="33%" valign="top"><h3>🌍 11 idiomas</h3>el programa se abre en el idioma de tu sistema; arriba puedes elegir otro</td>
<td width="33%" valign="top"><h3>🌗 Dos temas</h3>claro y oscuro; el programa recuerda tu elección</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>⌨️ Con el teclado</h3><kbd>Cmd</kbd> <kbd>Enter</kbd> o <kbd>Ctrl</kbd> <kbd>Enter</kbd> inicia el cálculo</td>
<td width="33%" valign="top"><h3>🔄 Busca actualizaciones</h3>con un botón o, si lo activas, una vez al día; antes de abrir el archivo se compara su suma de control</td>
<td width="33%" valign="top"><h3>🖥️ Versión de consola</h3>viene en el mismo paquete, por ahora en ruso; su modo Ultra Scale escribe los decimales en un archivo mientras calcula</td>
</tr>
</table>

La ventana habla inglés, español, portugués, alemán, francés, coreano, japonés, chino, hindi, ucraniano y ruso.

## 📸 Capturas

<table>
<tr>
<td width="50%" valign="top"><img src="screenshots/es/light.png" alt="Tema claro"><br><b>☀️ Tema claro</b></td>
<td width="50%" valign="top"><img src="screenshots/dark.png" alt="Tema oscuro"><br><b>🌙 Tema oscuro</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/algorithms.png" alt="Cuatro algoritmos"><br><b>🧮 Cuatro algoritmos</b></td>
<td width="50%" valign="top"><img src="screenshots/find.png" alt="Encuéntrate en π"><br><b>🎂 Encuéntrate en π</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/path.png" alt="Un millón de decimales como camino"><br><b>🎨 Un millón de decimales como camino</b></td>
<td width="50%" valign="top"><img src="screenshots/history.png" alt="Carrera de algoritmos"><br><b>🕘 Carrera de algoritmos</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/es/settings.png" alt="Ajustes"><br><b>⚙️ Ajustes</b></td>
<td width="50%" valign="top"><img src="screenshots/update.png" alt="Hay una versión nueva"><br><b>🔄 Hay una versión nueva</b></td>
</tr>
</table>

## 📦 Instalación

Descarga el archivo de tu sistema desde la [última versión](https://github.com/d9911/PiStream/releases/latest). GitHub los compila todos a partir de este código. Los instaladores muestran primero qué van a instalar y las condiciones.

| Sistema | Archivo | Cómo instalarlo |
| --- | --- | --- |
| <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86_64-setup.exe` | ejecútalo; no hacen falta permisos de administrador |
| <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86_64.exe`, `.zip` | no hay que instalar nada; el ZIP incluye también la versión de consola |
| <img alt="Windows ARM64" src="https://img.shields.io/badge/Windows%20ARM64-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-arm64-setup.exe`, `.exe`, `.zip` | Snapdragon |
| <img alt="Windows 10 32-bit" src="https://img.shields.io/badge/Windows%2010%2032--bit-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86-setup.exe`, `.exe`, `.zip` | 32-bit |
| <img alt="Apple silicon" src="https://img.shields.io/badge/Apple%20silicon-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-arm64.pkg`, `.dmg`, `.zip` | el PKG instala paso a paso; desde el DMG arrastras el programa a Applications |
| <img alt="Mac Intel" src="https://img.shields.io/badge/Mac%20Intel-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-x86_64.pkg`, `.dmg`, `.zip` | el PKG instala paso a paso; desde el DMG arrastras el programa a Applications |
| <img alt="Cualquier Mac" src="https://img.shields.io/badge/Cualquier%20Mac-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-universal.pkg`, `.dmg`, `.zip` | para los dos procesadores, si no sabes cuál tienes |
| <img alt="Cualquier Linux" src="https://img.shields.io/badge/Cualquier%20Linux-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64-setup.run` | `sh PiStreamTerminal-*-setup.run` |
| <img alt="Cualquier Linux" src="https://img.shields.io/badge/Cualquier%20Linux-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.AppImage` | `chmod +x PiStreamTerminal-*.AppImage`, después ábrelo |
| <img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white"> <img alt="Debian" src="https://img.shields.io/badge/Debian-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DEB" src="https://img.shields.io/badge/DEB-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"></a><br>`pistreamterminal_…_amd64.deb` | `sudo apt install ./pistreamterminal_*.deb` |
| <img alt="Fedora" src="https://img.shields.io/badge/Fedora-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="RPM" src="https://img.shields.io/badge/RPM-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.rpm` | `sudo dnf install ./PiStreamTerminal-*.rpm` |
| <img alt="Arch Linux" src="https://img.shields.io/badge/Arch%20Linux-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.pkg.tar.zst` | `sudo pacman -U PiStreamTerminal-*.pkg.tar.zst` |
| <img alt="Cualquier Linux" src="https://img.shields.io/badge/Cualquier%20Linux-55685C?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="TAR.GZ" src="https://img.shields.io/badge/TAR.GZ-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.tar.gz` | descomprímelo e inicia `PiStreamTerminal` |

🦾 Linux en ARM64 tiene los mismos seis archivos: `aarch64` o `arm64` en el nombre en lugar de `x86_64` o `amd64`. Los archivos de Linux necesitan glibc 2.35 o posterior, como en Ubuntu 22.04.

<details>
<summary><b>🛟 Primer inicio: avisos, condiciones y sumas de control</b></summary>

Los archivos no tienen firma de pago, así que el sistema avisa de un desarrollador desconocido.

- 🪟 **Windows:** en la ventana de SmartScreen elige **Más información** y luego **Ejecutar de todas formas**
- 🍎 **macOS:** **Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente**
- 🐧 **AppImage sin FUSE:** añade `--appimage-extract-and-run`. La versión de consola se inicia con `--cli`

Antes del primer cálculo el programa pide aceptar las [condiciones y la exención de responsabilidad](../app/assets/terms/es.txt); en Windows lo pide el instalador.

Puedes comprobar el archivo con `SHA256SUMS.txt`.

<img src="screenshots/terms.png" width="600" alt="Primer inicio: avisos, condiciones y sumas de control">

</details>

🔄 **Actualización:** instala una vez y actualiza desde el programa: **⚙️ Ajustes → Actualizaciones → Buscar actualizaciones**. Encuentra la versión nueva en GitHub, descarga el archivo y compara su SHA-256.

| Tu copia | Qué pasa después |
| --- | --- |
| 🪟 Instalada en Windows | el programa se cierra, se actualiza y se abre de nuevo |
| 🐧 AppImage, SETUP | el archivo se reemplaza y el programa se abre de nuevo |
| 🍎 macOS | se abre la imagen de disco; arrastra el programa a Applications |
| 🐧 DEB, RPM, Arch, TAR.GZ | el programa muestra el comando para tu tipo de paquete |

🔕 **Por defecto no hace peticiones.** En la misma sección puedes activar la búsqueda automática: en cada inicio, una vez al día o una vez a la semana. Solo pregunta a GitHub el número de la última versión. La descarga empieza cuando pulsas el botón.

## 🧠 Cómo calcula

```mermaid
flowchart LR
  A["Decimales y algoritmo"] --> B["Números de GMP y MPFR con decimales de reserva"] --> C["Suma de la serie"] --> D["Redondeo"] --> E["π en la pantalla, en el portapapeles o en un archivo"]
  C -. "Esc" .-> F["El cálculo se detiene"]
  classDef start fill:#ff385c,stroke:#7a0522,color:#ffffff
  classDef step fill:#ffe1e7,stroke:#e00b41,color:#3a0a16
  classDef done fill:#8e2de2,stroke:#4a1180,color:#ffffff
  class A start
  class B,C,D,F step
  class E done
```

**La serie de Chudnovsky** añade unos 14 decimales con cada término. *Binary splitting* calcula la misma suma como un árbol de números enteros; la versión directa suma los términos uno a uno. Las mitades del árbol se calculan a la vez en varios núcleos.

$$\frac{1}{\pi}=12\sum_{k=0}^{\infty}\frac{(-1)^k\,(6k)!\,(13591409+545140134k)}{(3k)!\,(k!)^3\,640320^{3k+3/2}}$$

**Gauss–Legendre (AGM)** parte de $a_0=1,\ b_0=\tfrac{1}{\sqrt2},\ t_0=\tfrac14,\ p_0=1$ y en cada paso duplica aproximadamente los decimales correctos. La versión de consola lo llama «Borwein».

$$\pi\approx\frac{(a_n+b_n)^2}{4t_n}$$

**La fórmula de Machin**, de 1706, solo necesita dos arcotangentes.

$$\frac{\pi}{4}=4\arctan\frac{1}{5}-\arctan\frac{1}{239}$$

## ⚡ Velocidad

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#e00b41"}}}}%%
xychart-beta horizontal
  title "10.000 decimales, milisegundos: menos es mejor"
  x-axis ["Chudnovsky, binary splitting", "Gauss–Legendre, AGM", "Chudnovsky, directo", "Machin"]
  y-axis "Milisegundos" 0 --> 400
  bar [0.9, 1.9, 69, 344]
```

| Algoritmo | 1.000 | 10.000 | 100.000 | 1.000.000 | 10.000.000 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Chudnovsky, binary splitting | 0,0001 | 0,0009 | 0,014 | 0,26 | 4,89 |
| Gauss–Legendre, AGM | 0,0001 | 0,0019 | 0,057 | 1,10 | — |
| Chudnovsky, directo | 0,0003 | 0,069 | — | — | — |
| Machin | 0,0013 | 0,34 | 77,4 | — | — |

Segundos, mediana de tres ejecuciones del 31 de diciembre de 2026: una máquina en la nube con dos núcleos de un ARM Cortex-A78, Linux, Rust 1.100, compilación release. El guion significa que no se midió. En tu ordenador los tiempos serán otros.

## 🚀 Ejecutar desde el código fuente

En Windows abre `command\Start.cmd` con doble clic. En macOS y Linux:

```bash
git clone https://github.com/d9911/PiStream.git
cd PiStream
sh command/Start.command
```

El primer inicio compila GMP y el programa y tarda varios minutos. Necesitas [Rust](https://rustup.rs) 1.94 o posterior, herramientas de C y, para los paquetes, Python 3.11 o posterior. Los comandos encuentran estas herramientas y ofrecen instalar las que faltan; las [notas de compilación](INSTALLERS.md) (en ruso) explican cada sistema.

| Archivo en [command](../command) | Qué hace |
| --- | --- |
| ▶️ `Start` | abre el programa; la primera vez lo compila |
| 🖥️ `Console` | la versión para el terminal; sus resultados van a `build` |
| 🧰 `Setup` | encuentra las herramientas para compilar y ofrece instalar las que faltan |
| 📦 `Build` | prepara el ordenador si hace falta y compila en `build` los archivos de todos los sistemas; un Mac compila los suyos |
| ✅ `Check` | formato, Clippy y pruebas |
| ☁️ `Download` | espera a GitHub y pone en `build` los archivos de todos los sistemas |
| 🏷️ `Release` | escribe una versión nueva y muestra los comandos de Git |

Cada comando es un archivo `.cmd` para Windows y un `.command` para macOS y Linux. `make -C command help` muestra pasos más pequeños.

## 🗂️ Qué hay en cada carpeta

| | Carpeta | Qué contiene |
| :---: | --- | --- |
| 🦀 | [app](../app) | el proyecto de Rust: `Cargo.toml`, código, pruebas, mediciones, iconos, fuentes, condiciones |
| 🪟 | [app/src/desktop](../app/src/desktop) | ventana, búsqueda en π, imágenes, temas, historial, actualizaciones |
| 🌍 | [app/src/desktop/language](../app/src/desktop/language) | traducciones de la ventana, un archivo por idioma |
| 🧮 | [app/src/calculation.rs](../app/src/calculation.rs) | los cuatro algoritmos; el cálculo se puede cancelar |
| ⌨️ | [command](../command) | todo lo que se inicia a mano |
| 📦 | [tools/builder](../tools/builder) | paquetes para Windows, macOS y Linux |
| 🚀 | [tools](../tools) | scripts de compilación, versión, ajustes del instalador, pruebas de los paquetes |
| 📚 | [docs](../docs) | traducciones, historial de versiones, imágenes, notas sobre la arquitectura |
| 🤖 | [.github/workflows](../.github/workflows) | comprobaciones y publicaciones |

Los archivos terminados aparecen en `build`, que no se guarda en Git. El núcleo de la versión de consola es hexagonal: `domain`, `ports` y `adapters` dentro de `app/src`; lo describen las [notas](architecture/HEXAGONAL_ARCHITECTURE.md) (en ruso).

## 🧩 Tecnologías

| Tecnología | Qué hace aquí | Dónde |
| --- | --- | --- |
| <img alt="Rust 1.94+" src="https://img.shields.io/badge/Rust%201.94%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white"> | todo el programa, un archivo sin entorno de ejecución | [app/src](../app/src) |
| <img alt="egui" src="https://img.shields.io/badge/egui-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA0aDE4djE2SDN6TTMgOWgxOE02IDYuNTAwaC4xMDAiLz48L3N2Zz4%3D&amp;logoColor=white"> | la ventana, que el programa dibuja con OpenGL | [app/src/desktop](../app/src/desktop) |
| <img alt="GMP" src="https://img.shields.io/badge/GMP-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> | números enteros de cualquier longitud | [app/src/calculation.rs](../app/src/calculation.rs) |
| <img alt="MPFR" src="https://img.shields.io/badge/MPFR-7A2E8F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> | números con cualquier precisión y el π con el que comparan las pruebas, hasta 1.000 decimales | [app/tests](../app/tests) |
| <img alt="Tokio" src="https://img.shields.io/badge/Tokio-2B5B84?style=for-the-badge&amp;logo=tokio&amp;logoColor=white"> | ejecuta la versión de consola | [app/src/ports](../app/src/ports) |
| <img alt="ureq + rustls" src="https://img.shields.io/badge/ureq%20%2B%20rustls-0B6B3F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSI4IiBjeT0iMTUiIHI9IjQiLz48cGF0aCBkPSJNMTEgMTJsOS05TTE2IDdsMyAzIi8%2BPC9zdmc%2B&amp;logoColor=white"> | pregunta a GitHub por una versión nueva mediante HTTPS | [app/src/desktop/update.rs](../app/src/desktop/update.rs) |
| <img alt="SHA-256" src="https://img.shields.io/badge/SHA--256-4B5563?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDN2NmMwIDUtNCA4LTggOS00LTEtOC00LTgtOVY2ek04LjUwMCAxMmwyLjUwMCAyLjUwMCA0LjUwMC01Ii8%2BPC9zdmc%2B&amp;logoColor=white"> | compara el archivo descargado con su suma de control | [app/src/desktop/update.rs](../app/src/desktop/update.rs) |
| <img alt="Noto fonts" src="https://img.shields.io/badge/Noto%20fonts-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white"> | letras chinas, japonesas, coreanas y del hindi, solo las que usa la ventana | [app/assets/fonts](../app/assets/fonts) |
| <img alt="Python 3.11+" src="https://img.shields.io/badge/Python%203.11%2B-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white"> | crea y comprueba los paquetes de todos los sistemas | [tools/builder](../tools/builder) |
| <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-264B99?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> | el instalador de Windows | [tools/packaging/installer.iss](../tools/packaging/installer.iss) |
| <img alt="Zig" src="https://img.shields.io/badge/Zig-B8720A?style=for-the-badge&amp;logo=zig&amp;logoColor=white"> | compilador de C y enlazador para otros sistemas y procesadores | [tools/builder/cross.py](../tools/builder/cross.py) |
| <img alt="GitHub Actions" src="https://img.shields.io/badge/GitHub%20Actions-1F6FD1?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white"> | comprueba cada push y publica las versiones | [.github/workflows](../.github/workflows) |

## 🏗️ Cómo se publica una versión

Basta con una versión nueva en `app/Cargo.toml` en la rama `master`. GitHub Actions hace el resto y nunca publica la misma versión dos veces. Si falla un archivo, no se publica nada.

```mermaid
flowchart LR
  A["Versión nueva en master"] --> L["🐧 Linux x64, ARM64"] --> LT["Instalar, abrir la ventana, calcular"]
  A --> M["🍎 macOS arm64, Intel"] --> U["Un programa para los dos"]
  A --> W["🪟 Windows x64, ARM64, x86"] --> WT["Instalar, calcular, actualizar, quitar"]
  LT --> S["Sumas de control y lista de actualizaciones"]
  U --> S
  WT --> S
  S --> R["Versión en GitHub: 30 archivos"] --> N["Actualización en el programa"]
  classDef start fill:#ff385c,stroke:#7a0522,color:#ffffff
  classDef done fill:#8e2de2,stroke:#4a1180,color:#ffffff
  class A start
  class R,N done
```

## 💡 Conviene saber

- 🥧 La ventana calcula hasta diez millones de decimales. La fórmula de Machin y la serie directa de Chudnovsky son lentas con números largos, como muestra la tabla.
- 🧾 Los cuatro algoritmos se comparan con el π de MPFR en 1, 5, 10, 50, 100 y 1.000 decimales.
- 🦾 Qué archivo de Windows elegir: `x86_64` para casi todos los ordenadores, `arm64` para Snapdragon y `x86` solo para el antiguo Windows 10 de 32 bits.
- 💾 El historial guarda los últimos 10 cálculos como archivos de texto. El botón «Abrir la carpeta» los muestra.
- 🌍 ¿Has visto un error en la traducción? Los textos están en [app/src/desktop/language](../app/src/desktop/language).

## 👤 Autor y licencias

Denis Gutsuliak · [d9911.org](https://d9911.org/) · 2025–2026

Licencia: [GNU GPL v3](../LICENSE). GMP y MPFR llegan con el paquete [gmp-mpfr-sys](https://crates.io/crates/gmp-mpfr-sys) y tienen sus propias licencias; los paquetes incluyen los textos de las licencias de las bibliotecas. Fuentes Noto: [SIL OFL 1.1](../app/assets/fonts/OFL.txt).

¿Has encontrado un error o tienes una idea? [Escríbelo aquí](https://github.com/d9911/PiStream/issues/new).

<img alt="GNU GPL v3" src="https://img.shields.io/badge/GNU%20GPL%20v3-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="GMP + MPFR: LGPL v3" src="https://img.shields.io/badge/GMP%20%2B%20MPFR%3A%20LGPL%20v3-4B5563?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="Noto: SIL OFL 1.1" src="https://img.shields.io/badge/Noto%3A%20SIL%20OFL%201.1-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white">
