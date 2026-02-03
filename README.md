<div align="center">

<img src="app/assets/icons/pistream-512.png" width="120" alt="">

# PiStreamTerminal

🌐 **English** · [Español](docs/README.es.md) · [Português](docs/README.pt.md) · [Deutsch](docs/README.de.md) · [Français](docs/README.fr.md) · [한국어](docs/README.ko.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh.md) · [हिन्दी](docs/README.hi.md) · [Українська](docs/README.uk.md) · [Русский](docs/README.ru.md)

<img alt="Rust 1.94+" src="https://img.shields.io/badge/Rust%201.94%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white"> <img alt="egui" src="https://img.shields.io/badge/egui-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA0aDE4djE2SDN6TTMgOWgxOE02IDYuNTAwaC4xMDAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="OpenGL" src="https://img.shields.io/badge/OpenGL-5586A4?style=for-the-badge&amp;logo=opengl&amp;logoColor=white"> <img alt="GMP" src="https://img.shields.io/badge/GMP-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="MPFR" src="https://img.shields.io/badge/MPFR-7A2E8F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="Tokio" src="https://img.shields.io/badge/Tokio-2B5B84?style=for-the-badge&amp;logo=tokio&amp;logoColor=white"> <img alt="Noto fonts" src="https://img.shields.io/badge/Noto%20fonts-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Criterion" src="https://img.shields.io/badge/Criterion-3C6E71?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNSAyMHYtNU0xMCAyMFYxMU0xNSAyMFY4TTIwIDIwVjQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Clippy" src="https://img.shields.io/badge/Clippy-B7410E?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAxMmw1IDVMMjAgNiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="ureq + rustls" src="https://img.shields.io/badge/ureq%20%2B%20rustls-0B6B3F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSI4IiBjeT0iMTUiIHI9IjQiLz48cGF0aCBkPSJNMTEgMTJsOS05TTE2IDdsMyAzIi8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="SHA-256" src="https://img.shields.io/badge/SHA--256-4B5563?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDN2NmMwIDUtNCA4LTggOS00LTEtOC00LTgtOVY2ek04LjUwMCAxMmwyLjUwMCAyLjUwMCA0LjUwMC01Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="Python 3.11+" src="https://img.shields.io/badge/Python%203.11%2B-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white"> <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-264B99?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Zig" src="https://img.shields.io/badge/Zig-B8720A?style=for-the-badge&amp;logo=zig&amp;logoColor=white"> <img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> <img alt="SquashFS" src="https://img.shields.io/badge/SquashFS-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="GNU Make" src="https://img.shields.io/badge/GNU%20Make-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="GitHub Actions" src="https://img.shields.io/badge/GitHub%20Actions-1F6FD1?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white"> <img alt="Mermaid" src="https://img.shields.io/badge/Mermaid-C2255C?style=for-the-badge&amp;logo=mermaid&amp;logoColor=white"> <img alt="LaTeX" src="https://img.shields.io/badge/LaTeX-008080?style=for-the-badge&amp;logo=latex&amp;logoColor=white"> <img alt="Markdown" src="https://img.shields.io/badge/Markdown-000000?style=for-the-badge&amp;logo=markdown&amp;logoColor=white">

<img alt="1 to 10,000,000 digits" src="https://img.shields.io/badge/1%20to%2010%2C000%2C000%20digits-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="4 algorithms" src="https://img.shields.io/badge/4%20algorithms-8E2DE2?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA3YzEtMiAyLTIgNC0yaDEyTTkgNWMwIDYtMSAxMS00IDE0TTE1IDV2MTFjMCAyIDEgMyA0IDIiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Chudnovsky" src="https://img.shields.io/badge/Chudnovsky-8E2DE2?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgNHY0TTEyIDhMNiAxNE0xMiA4bDYgNk02IDE0bC0zIDZNNiAxNGwzIDZNMTggMTRsLTMgNk0xOCAxNGwzIDYiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Gauss–Legendre" src="https://img.shields.io/badge/Gauss%E2%80%93Legendre-5F2EEA?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMjAgMTJhOCA4IDAgMSAxLTMtNk0xNyAydjRoLTQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Machin, 1706" src="https://img.shields.io/badge/Machin%2C%201706-B8860B?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAyMEwyMCA2TTQgMjBoMTdNMTEgMjBjMC0zLTEtNC0yLTUiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Checked against MPFR" src="https://img.shields.io/badge/Checked%20against%20MPFR-0B7A75?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAxMmw1IDVMMjAgNiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="Light and dark" src="https://img.shields.io/badge/Light%20and%20dark-444B5A?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSI4Ii8%2BPHBhdGggZD0iTTEyIDR2MTZNMTUgNnYxMk0xOCA4djgiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Works offline" src="https://img.shields.io/badge/Works%20offline-2E8B57?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA5YzUtNSAxMy01IDE4IDBNNyAxM2MzLTMgNy0zIDEwIDBNMTIgMThoLjEwME00IDIwTDIwIDQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="No telemetry" src="https://img.shields.io/badge/No%20telemetry-2E8B57?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyAxMmM0LTggMTQtOCAxOCAwLTQgOC0xNCA4LTE4IDB6TTQgMjBMMjAgNCIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="11 languages" src="https://img.shields.io/badge/11%20languages-3557B0?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSI5Ii8%2BPHBhdGggZD0iTTMgMTJoMThNMTIgM2MtNiA2LTYgMTIgMCAxOE0xMiAzYzYgNiA2IDEyIDAgMTgiLz48L3N2Zz4%3D&amp;logoColor=white">

**How many digits of π do you need?** Pick any number from one to ten million: PiStreamTerminal computes it in its own window, on your computer, without the internet. 🥧

<a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="macOS 11+" src="https://img.shields.io/badge/macOS%2011%2B-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Debian" src="https://img.shields.io/badge/Debian-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Fedora" src="https://img.shields.io/badge/Fedora-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Arch Linux" src="https://img.shields.io/badge/Arch%20Linux-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a>

<a href="https://github.com/d9911/PiStream/releases/latest"><b>Download</b></a> · <a href="docs/CHANGELOG.md">Changelog</a> · <a href="https://github.com/d9911/PiStream/issues">Feedback</a> · <a href="https://d9911.org/">Author’s site</a>

[![Release](https://img.shields.io/github/v/release/d9911/PiStream?label=release&color=e00b41)](https://github.com/d9911/PiStream/releases/latest) [![Downloads](https://img.shields.io/github/downloads/d9911/PiStream/total?color=ff385c)](https://github.com/d9911/PiStream/releases) [![Check](https://github.com/d9911/PiStream/actions/workflows/check.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/check.yml) [![Release build](https://github.com/d9911/PiStream/actions/workflows/release.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/release.yml) [![Last commit](https://img.shields.io/github/last-commit/d9911/PiStream?color=8e2de2)](https://github.com/d9911/PiStream/commits) [![Stars](https://img.shields.io/github/stars/d9911/PiStream?style=flat&color=f4b740)](https://github.com/d9911/PiStream/stargazers)
![version: 0.3.3](https://img.shields.io/badge/version-0.3.3-E00B41)

<img src="docs/demo.gif" width="900" alt="A birthday is found in π, then the digits become a path and a mosaic, in the light and the dark theme">

</div>

## ✨ What it can do

<table>
<tr>
<td width="33%" valign="top"><h3>🎂 Find yourself in π</h3>type a birthday or any number and see its place among the digits; a small picture is ready to share</td>
<td width="33%" valign="top"><h3>🎨 π as a picture</h3>a path or a mosaic made of up to a million digits, saved as wallpaper for a computer or a phone</td>
<td width="33%" valign="top"><h3>🔢 Up to ten million digits</h3>any number of digits after the decimal point from 1 to 10,000,000, the last one is rounded</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>📊 Statistics</h3>how often each digit appears and where the longest row of one digit is</td>
<td width="33%" valign="top"><h3>🧮 Four algorithms</h3>compute the same number in four ways and compare the time</td>
<td width="33%" valign="top"><h3>🪟 The window stays alive</h3>the computation runs in its own thread and stops with a button or <kbd>Esc</kbd></td>
</tr>
<tr>
<td width="33%" valign="top"><h3>📋 Copy or save</h3>the whole number goes to the clipboard or into a <code>.txt</code> file; the window shows the first 2,000 digits</td>
<td width="33%" valign="top"><h3>🌍 11 languages</h3>the program starts in the language of your system; choose another one at the top</td>
<td width="33%" valign="top"><h3>🌗 Two themes</h3>light and dark; the program remembers your choice</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>⌨️ From the keyboard</h3><kbd>Cmd</kbd> <kbd>Enter</kbd> or <kbd>Ctrl</kbd> <kbd>Enter</kbd> starts the computation</td>
<td width="33%" valign="top"><h3>🔄 Finds updates</h3>by a button or, if you turn it on, once a day; the checksum is compared before the file opens</td>
<td width="33%" valign="top"><h3>🖥️ Console version</h3>comes in the same package, for now in Russian; its Ultra Scale mode writes the digits to a file as it goes</td>
</tr>
</table>

The window speaks English, Spanish, Portuguese, German, French, Korean, Japanese, Chinese, Hindi, Ukrainian and Russian.

## 📸 Screens

<table>
<tr>
<td width="50%" valign="top"><img src="docs/screenshots/light.png" alt="Light theme"><br><b>☀️ Light theme</b></td>
<td width="50%" valign="top"><img src="docs/screenshots/dark.png" alt="Dark theme"><br><b>🌙 Dark theme</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/screenshots/algorithms.png" alt="Four algorithms"><br><b>🧮 Four algorithms</b></td>
<td width="50%" valign="top"><img src="docs/screenshots/find.png" alt="Find yourself in π"><br><b>🎂 Find yourself in π</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/screenshots/path.png" alt="A million digits as a path"><br><b>🎨 A million digits as a path</b></td>
<td width="50%" valign="top"><img src="docs/screenshots/history.png" alt="Race of the algorithms"><br><b>🕘 Race of the algorithms</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/screenshots/settings.png" alt="Settings"><br><b>⚙️ Settings</b></td>
<td width="50%" valign="top"><img src="docs/screenshots/update.png" alt="A new version is out"><br><b>🔄 A new version is out</b></td>
</tr>
</table>

## 📦 Install

Take the file for your system from the [latest release](https://github.com/d9911/PiStream/releases/latest). GitHub builds all of them from this source code. The installers first show what they will put into the system and the terms.

| System | File | How to install |
| --- | --- | --- |
| <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86_64-setup.exe` | run it; administrator rights are not needed |
| <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86_64.exe`, `.zip` | nothing to install; the ZIP also has the console version |
| <img alt="Windows ARM64" src="https://img.shields.io/badge/Windows%20ARM64-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-arm64-setup.exe`, `.exe`, `.zip` | Snapdragon |
| <img alt="Windows 10 32-bit" src="https://img.shields.io/badge/Windows%2010%2032--bit-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86-setup.exe`, `.exe`, `.zip` | 32-bit |
| <img alt="Apple silicon" src="https://img.shields.io/badge/Apple%20silicon-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-arm64.pkg`, `.dmg`, `.zip` | the PKG installs step by step; from the DMG you drag the program to Applications |
| <img alt="Mac Intel" src="https://img.shields.io/badge/Mac%20Intel-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-x86_64.pkg`, `.dmg`, `.zip` | the PKG installs step by step; from the DMG you drag the program to Applications |
| <img alt="Any Mac" src="https://img.shields.io/badge/Any%20Mac-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-universal.pkg`, `.dmg`, `.zip` | for both processors, if you are not sure which one you have |
| <img alt="Any Linux" src="https://img.shields.io/badge/Any%20Linux-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64-setup.run` | `sh PiStreamTerminal-*-setup.run` |
| <img alt="Any Linux" src="https://img.shields.io/badge/Any%20Linux-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.AppImage` | `chmod +x PiStreamTerminal-*.AppImage`, then open it |
| <img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white"> <img alt="Debian" src="https://img.shields.io/badge/Debian-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DEB" src="https://img.shields.io/badge/DEB-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"></a><br>`pistreamterminal_…_amd64.deb` | `sudo apt install ./pistreamterminal_*.deb` |
| <img alt="Fedora" src="https://img.shields.io/badge/Fedora-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="RPM" src="https://img.shields.io/badge/RPM-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.rpm` | `sudo dnf install ./PiStreamTerminal-*.rpm` |
| <img alt="Arch Linux" src="https://img.shields.io/badge/Arch%20Linux-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.pkg.tar.zst` | `sudo pacman -U PiStreamTerminal-*.pkg.tar.zst` |
| <img alt="Any Linux" src="https://img.shields.io/badge/Any%20Linux-55685C?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="TAR.GZ" src="https://img.shields.io/badge/TAR.GZ-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.tar.gz` | unpack it and start `PiStreamTerminal` |

🦾 Linux on ARM64 has the same six files: `aarch64` or `arm64` in the name instead of `x86_64` or `amd64`. The Linux files need glibc 2.35 or later, as in Ubuntu 22.04.

<details>
<summary><b>🛟 First start: warnings, terms and checksums</b></summary>

The files have no paid signature, so the system warns about an unknown developer.

- 🪟 **Windows:** in the SmartScreen window choose **More info**, then **Run anyway**
- 🍎 **macOS:** **System Settings → Privacy & Security → Open Anyway**
- 🐧 **AppImage without FUSE:** add `--appimage-extract-and-run`. The console version starts with `--cli`

Before the first computation the program asks you to accept the [terms and disclaimer](app/assets/terms/en.txt); the Windows installer asks this itself.

`SHA256SUMS.txt` in the release lets you check the file.

<img src="docs/screenshots/terms.png" width="600" alt="First start: warnings, terms and checksums">

</details>

🔄 **Updating:** install once, then update from the program: **⚙️ Settings → Updates → Check for updates**. It finds the new version on GitHub, downloads the file and compares its SHA-256.

| Your copy | What happens then |
| --- | --- |
| 🪟 Installed on Windows | the program closes, updates itself and opens again |
| 🐧 AppImage, SETUP | the file is replaced and the program opens again |
| 🍎 macOS | the disk image opens, drag the program to Applications |
| 🐧 DEB, RPM, Arch, TAR.GZ | the program shows the command for your kind of package |

🔕 **No requests by default.** In the same section you can turn on an automatic check: at every start, once a day or once a week. It only asks GitHub for the number of the latest version. The download starts with your click.

## 🧠 How it counts

```mermaid
flowchart LR
  A["Digits and algorithm"] --> B["GMP and MPFR numbers with spare digits"] --> C["The sum of the series"] --> D["Rounding"] --> E["π on the screen, in the clipboard or in a file"]
  C -. "Esc" .-> F["The computation stops"]
  classDef start fill:#ff385c,stroke:#7a0522,color:#ffffff
  classDef step fill:#ffe1e7,stroke:#e00b41,color:#3a0a16
  classDef done fill:#8e2de2,stroke:#4a1180,color:#ffffff
  class A start
  class B,C,D,F step
  class E done
```

**Chudnovsky** adds about 14 digits with every term. *Binary splitting* computes the same sum as a tree of whole numbers; the direct version adds the terms one by one. The halves of the tree are computed on several cores at once.

$$\frac{1}{\pi}=12\sum_{k=0}^{\infty}\frac{(-1)^k\,(6k)!\,(13591409+545140134k)}{(3k)!\,(k!)^3\,640320^{3k+3/2}}$$

**Gauss–Legendre (AGM)** starts from $a_0=1,\ b_0=\tfrac{1}{\sqrt2},\ t_0=\tfrac14,\ p_0=1$ and roughly doubles the number of correct digits at each step. The console version calls it “Borwein”.

$$\pi\approx\frac{(a_n+b_n)^2}{4t_n}$$

**Machin’s formula** of 1706 needs only two arctangents.

$$\frac{\pi}{4}=4\arctan\frac{1}{5}-\arctan\frac{1}{239}$$

## ⚡ Speed

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#e00b41"}}}}%%
xychart-beta horizontal
  title "10,000 digits, milliseconds: less is better"
  x-axis ["Chudnovsky, binary splitting", "Gauss–Legendre, AGM", "Chudnovsky, direct", "Machin"]
  y-axis "Milliseconds" 0 --> 400
  bar [0.9, 1.9, 69, 344]
```

| Algorithm | 1,000 | 10,000 | 100,000 | 1,000,000 | 10,000,000 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Chudnovsky, binary splitting | 0.0001 | 0.0009 | 0.014 | 0.26 | 4.89 |
| Gauss–Legendre, AGM | 0.0001 | 0.0019 | 0.057 | 1.10 | — |
| Chudnovsky, direct | 0.0003 | 0.069 | — | — | — |
| Machin | 0.0013 | 0.34 | 77.4 | — | — |

Seconds, median of three runs on 31 December 2026: a cloud machine with two cores of an ARM Cortex-A78, Linux, Rust 1.100, release build. A dash means it was not measured. Your computer will show different times.

## 🚀 Run from the source code

On Windows open `command\Start.cmd` with a double click. On macOS and Linux:

```bash
git clone https://github.com/d9911/PiStream.git
cd PiStream
sh command/Start.command
```

The first start compiles GMP and the program and takes several minutes. You need [Rust](https://rustup.rs) 1.94 or later, C tools and, for the packages, Python 3.11 or later. The commands find these tools and offer to install the missing ones; the [build notes](docs/INSTALLERS.md) (in Russian) explain each system.

| File in [command](command) | What it does |
| --- | --- |
| ▶️ `Start` | opens the program; the first start builds it |
| 🖥️ `Console` | the version for the terminal; its results go to `build` |
| 🧰 `Setup` | finds the tools for building and offers to install the missing ones |
| 📦 `Build` | prepares the computer if needed and builds the files for every system into `build`; a Mac builds its own files |
| ✅ `Check` | formatting, Clippy and tests |
| ☁️ `Download` | waits for GitHub and puts the files of all systems into `build` |
| 🏷️ `Release` | writes a new version and prints the Git commands |

Every command is a `.cmd` file for Windows and a `.command` file for macOS and Linux. `make -C command help` shows shorter steps.

## 🗂️ What is where

| | Folder | What is inside |
| :---: | --- | --- |
| 🦀 | [app](app) | the Rust project: `Cargo.toml`, sources, tests, benchmarks, icons, fonts, terms |
| 🪟 | [app/src/desktop](app/src/desktop) | window, search in π, pictures, themes, history, updates |
| 🌍 | [app/src/desktop/language](app/src/desktop/language) | translations of the window, one file for each language |
| 🧮 | [app/src/calculation.rs](app/src/calculation.rs) | the four algorithms; a computation can be cancelled |
| ⌨️ | [command](command) | everything you start by hand |
| 📦 | [tools/builder](tools/builder) | packages for Windows, macOS and Linux |
| 🚀 | [tools](tools) | build scripts, version, installer settings, tests of the packages |
| 📚 | [docs](docs) | translations, changelog, pictures, notes about the architecture |
| 🤖 | [.github/workflows](.github/workflows) | checks and releases |

Finished files appear in `build`, which is not stored in Git. The core of the console version is hexagonal: `domain`, `ports` and `adapters` inside `app/src`; the [notes](docs/architecture/HEXAGONAL_ARCHITECTURE.md) (in Russian) describe it.

## 🧩 Technologies

| Technology | What it does here | Where |
| --- | --- | --- |
| <img alt="Rust 1.94+" src="https://img.shields.io/badge/Rust%201.94%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white"> | the whole program, one file without a runtime | [app/src](app/src) |
| <img alt="egui" src="https://img.shields.io/badge/egui-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA0aDE4djE2SDN6TTMgOWgxOE02IDYuNTAwaC4xMDAiLz48L3N2Zz4%3D&amp;logoColor=white"> | the window, drawn by the program itself through OpenGL | [app/src/desktop](app/src/desktop) |
| <img alt="GMP" src="https://img.shields.io/badge/GMP-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> | whole numbers of any length | [app/src/calculation.rs](app/src/calculation.rs) |
| <img alt="MPFR" src="https://img.shields.io/badge/MPFR-7A2E8F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> | numbers with any precision, and the π that the tests compare with at up to 1,000 digits | [app/tests](app/tests) |
| <img alt="Tokio" src="https://img.shields.io/badge/Tokio-2B5B84?style=for-the-badge&amp;logo=tokio&amp;logoColor=white"> | runs the console version | [app/src/ports](app/src/ports) |
| <img alt="ureq + rustls" src="https://img.shields.io/badge/ureq%20%2B%20rustls-0B6B3F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSI4IiBjeT0iMTUiIHI9IjQiLz48cGF0aCBkPSJNMTEgMTJsOS05TTE2IDdsMyAzIi8%2BPC9zdmc%2B&amp;logoColor=white"> | asks GitHub for a new version over HTTPS | [app/src/desktop/update.rs](app/src/desktop/update.rs) |
| <img alt="SHA-256" src="https://img.shields.io/badge/SHA--256-4B5563?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDN2NmMwIDUtNCA4LTggOS00LTEtOC00LTgtOVY2ek04LjUwMCAxMmwyLjUwMCAyLjUwMCA0LjUwMC01Ii8%2BPC9zdmc%2B&amp;logoColor=white"> | compares the downloaded file with its checksum | [app/src/desktop/update.rs](app/src/desktop/update.rs) |
| <img alt="Noto fonts" src="https://img.shields.io/badge/Noto%20fonts-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white"> | Chinese, Japanese, Korean and Hindi letters, only those that the window uses | [app/assets/fonts](app/assets/fonts) |
| <img alt="Python 3.11+" src="https://img.shields.io/badge/Python%203.11%2B-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white"> | builds and checks the packages for every system | [tools/builder](tools/builder) |
| <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-264B99?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> | the Windows installer | [tools/packaging/installer.iss](tools/packaging/installer.iss) |
| <img alt="Zig" src="https://img.shields.io/badge/Zig-B8720A?style=for-the-badge&amp;logo=zig&amp;logoColor=white"> | C compiler and linker for other systems and processors | [tools/builder/cross.py](tools/builder/cross.py) |
| <img alt="GitHub Actions" src="https://img.shields.io/badge/GitHub%20Actions-1F6FD1?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white"> | checks every push and makes the releases | [.github/workflows](.github/workflows) |

## 🏗️ How a release is made

A new version in `app/Cargo.toml` on the `master` branch is enough. GitHub Actions does the rest and never releases the same version twice. If one file fails, nothing is published.

```mermaid
flowchart LR
  A["New version in master"] --> L["🐧 Linux x64, ARM64"] --> LT["Install, open the window, compute"]
  A --> M["🍎 macOS arm64, Intel"] --> U["One application for both"]
  A --> W["🪟 Windows x64, ARM64, x86"] --> WT["Install, compute, update, remove"]
  LT --> S["Checksums and the list of updates"]
  U --> S
  WT --> S
  S --> R["GitHub release: 30 files"] --> N["Updates in the program"]
  classDef start fill:#ff385c,stroke:#7a0522,color:#ffffff
  classDef done fill:#8e2de2,stroke:#4a1180,color:#ffffff
  class A start
  class R,N done
```

## 💡 Good to know

- 🥧 The window computes up to ten million digits. Machin’s formula and the direct Chudnovsky series are slow on long numbers, see the table above.
- 🧾 All four algorithms are compared with π from MPFR at 1, 5, 10, 50, 100 and 1,000 digits.
- 🦾 Which Windows file to take: `x86_64` for almost every computer, `arm64` for Snapdragon, `x86` only for the old 32-bit Windows 10.
- 💾 The history keeps the last 10 computations as text files. The button “Open the folder” shows them.
- 🌍 Found a mistake in a translation? The texts are in [app/src/desktop/language](app/src/desktop/language).

## 👤 Author and licences

Denis Gutsuliak · [d9911.org](https://d9911.org/) · 2025–2026

License: [GNU GPL v3](LICENSE). GMP and MPFR come through the crate [gmp-mpfr-sys](https://crates.io/crates/gmp-mpfr-sys) under their own licences; the packages include the licence texts of the libraries. The Noto fonts: [SIL OFL 1.1](app/assets/fonts/OFL.txt).

Found a problem or have an idea? [Write about it](https://github.com/d9911/PiStream/issues/new).

<img alt="GNU GPL v3" src="https://img.shields.io/badge/GNU%20GPL%20v3-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="GMP + MPFR: LGPL v3" src="https://img.shields.io/badge/GMP%20%2B%20MPFR%3A%20LGPL%20v3-4B5563?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="Noto: SIL OFL 1.1" src="https://img.shields.io/badge/Noto%3A%20SIL%20OFL%201.1-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white">
