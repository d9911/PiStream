<div align="center">

<img src="../app/assets/icons/pistream-512.png" width="120" alt="">

# PiStreamTerminal

🌐 [English](../README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh.md) · [हिन्दी](README.hi.md) · [Українська](README.uk.md) · **Русский**

<img alt="Rust 1.94+" src="https://img.shields.io/badge/Rust%201.94%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white"> <img alt="egui" src="https://img.shields.io/badge/egui-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA0aDE4djE2SDN6TTMgOWgxOE02IDYuNTAwaC4xMDAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="OpenGL" src="https://img.shields.io/badge/OpenGL-5586A4?style=for-the-badge&amp;logo=opengl&amp;logoColor=white"> <img alt="GMP" src="https://img.shields.io/badge/GMP-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="MPFR" src="https://img.shields.io/badge/MPFR-7A2E8F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="Tokio" src="https://img.shields.io/badge/Tokio-2B5B84?style=for-the-badge&amp;logo=tokio&amp;logoColor=white"> <img alt="Noto fonts" src="https://img.shields.io/badge/Noto%20fonts-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Criterion" src="https://img.shields.io/badge/Criterion-3C6E71?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNSAyMHYtNU0xMCAyMFYxMU0xNSAyMFY4TTIwIDIwVjQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Clippy" src="https://img.shields.io/badge/Clippy-B7410E?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAxMmw1IDVMMjAgNiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="ureq + rustls" src="https://img.shields.io/badge/ureq%20%2B%20rustls-0B6B3F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSI4IiBjeT0iMTUiIHI9IjQiLz48cGF0aCBkPSJNMTEgMTJsOS05TTE2IDdsMyAzIi8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="SHA-256" src="https://img.shields.io/badge/SHA--256-4B5563?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDN2NmMwIDUtNCA4LTggOS00LTEtOC00LTgtOVY2ek04LjUwMCAxMmwyLjUwMCAyLjUwMCA0LjUwMC01Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="Python 3.11+" src="https://img.shields.io/badge/Python%203.11%2B-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white"> <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-264B99?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Zig" src="https://img.shields.io/badge/Zig-B8720A?style=for-the-badge&amp;logo=zig&amp;logoColor=white"> <img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> <img alt="SquashFS" src="https://img.shields.io/badge/SquashFS-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="GNU Make" src="https://img.shields.io/badge/GNU%20Make-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="GitHub Actions" src="https://img.shields.io/badge/GitHub%20Actions-1F6FD1?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white"> <img alt="Mermaid" src="https://img.shields.io/badge/Mermaid-C2255C?style=for-the-badge&amp;logo=mermaid&amp;logoColor=white"> <img alt="LaTeX" src="https://img.shields.io/badge/LaTeX-008080?style=for-the-badge&amp;logo=latex&amp;logoColor=white"> <img alt="Markdown" src="https://img.shields.io/badge/Markdown-000000?style=for-the-badge&amp;logo=markdown&amp;logoColor=white">

<img alt="От 1 до 10 000 000 знаков" src="https://img.shields.io/badge/%D0%9E%D1%82%201%20%D0%B4%D0%BE%2010%20000%20000%20%D0%B7%D0%BD%D0%B0%D0%BA%D0%BE%D0%B2-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="4 алгоритма" src="https://img.shields.io/badge/4%20%D0%B0%D0%BB%D0%B3%D0%BE%D1%80%D0%B8%D1%82%D0%BC%D0%B0-8E2DE2?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA3YzEtMiAyLTIgNC0yaDEyTTkgNWMwIDYtMSAxMS00IDE0TTE1IDV2MTFjMCAyIDEgMyA0IDIiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Чудновские" src="https://img.shields.io/badge/%D0%A7%D1%83%D0%B4%D0%BD%D0%BE%D0%B2%D1%81%D0%BA%D0%B8%D0%B5-8E2DE2?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgNHY0TTEyIDhMNiAxNE0xMiA4bDYgNk02IDE0bC0zIDZNNiAxNGwzIDZNMTggMTRsLTMgNk0xOCAxNGwzIDYiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Гаусс — Лежандр" src="https://img.shields.io/badge/%D0%93%D0%B0%D1%83%D1%81%D1%81%20%E2%80%94%20%D0%9B%D0%B5%D0%B6%D0%B0%D0%BD%D0%B4%D1%80-5F2EEA?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMjAgMTJhOCA4IDAgMSAxLTMtNk0xNyAydjRoLTQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Мачин, 1706" src="https://img.shields.io/badge/%D0%9C%D0%B0%D1%87%D0%B8%D0%BD%2C%201706-B8860B?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAyMEwyMCA2TTQgMjBoMTdNMTEgMjBjMC0zLTEtNC0yLTUiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Сверено с MPFR" src="https://img.shields.io/badge/%D0%A1%D0%B2%D0%B5%D1%80%D0%B5%D0%BD%D0%BE%20%D1%81%20MPFR-0B7A75?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAxMmw1IDVMMjAgNiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="Светлая и тёмная" src="https://img.shields.io/badge/%D0%A1%D0%B2%D0%B5%D1%82%D0%BB%D0%B0%D1%8F%20%D0%B8%20%D1%82%D1%91%D0%BC%D0%BD%D0%B0%D1%8F-444B5A?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSI4Ii8%2BPHBhdGggZD0iTTEyIDR2MTZNMTUgNnYxMk0xOCA4djgiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Работает без сети" src="https://img.shields.io/badge/%D0%A0%D0%B0%D0%B1%D0%BE%D1%82%D0%B0%D0%B5%D1%82%20%D0%B1%D0%B5%D0%B7%20%D1%81%D0%B5%D1%82%D0%B8-2E8B57?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA5YzUtNSAxMy01IDE4IDBNNyAxM2MzLTMgNy0zIDEwIDBNMTIgMThoLjEwME00IDIwTDIwIDQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Без телеметрии" src="https://img.shields.io/badge/%D0%91%D0%B5%D0%B7%20%D1%82%D0%B5%D0%BB%D0%B5%D0%BC%D0%B5%D1%82%D1%80%D0%B8%D0%B8-2E8B57?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyAxMmM0LTggMTQtOCAxOCAwLTQgOC0xNCA4LTE4IDB6TTQgMjBMMjAgNCIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="11 языков" src="https://img.shields.io/badge/11%20%D1%8F%D0%B7%D1%8B%D0%BA%D0%BE%D0%B2-3557B0?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSI5Ii8%2BPHBhdGggZD0iTTMgMTJoMThNMTIgM2MtNiA2LTYgMTIgMCAxOE0xMiAzYzYgNiA2IDEyIDAgMTgiLz48L3N2Zz4%3D&amp;logoColor=white">

**Сколько знаков π вам нужно?** Выберите любое количество от одного до десяти миллионов: PiStreamTerminal посчитает их в отдельном окне, на вашем компьютере и без интернета. 🥧

<a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="macOS 11+" src="https://img.shields.io/badge/macOS%2011%2B-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Debian" src="https://img.shields.io/badge/Debian-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Fedora" src="https://img.shields.io/badge/Fedora-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Arch Linux" src="https://img.shields.io/badge/Arch%20Linux-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a>

<a href="https://github.com/d9911/PiStream/releases/latest"><b>Скачать</b></a> · <a href="CHANGELOG.md">История версий</a> · <a href="https://github.com/d9911/PiStream/issues">Обратная связь</a> · <a href="https://d9911.org/">Сайт автора</a>

[![Release](https://img.shields.io/github/v/release/d9911/PiStream?label=release&color=e00b41)](https://github.com/d9911/PiStream/releases/latest) [![Downloads](https://img.shields.io/github/downloads/d9911/PiStream/total?color=ff385c)](https://github.com/d9911/PiStream/releases) [![Check](https://github.com/d9911/PiStream/actions/workflows/check.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/check.yml) [![Release build](https://github.com/d9911/PiStream/actions/workflows/release.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/release.yml) [![Last commit](https://img.shields.io/github/last-commit/d9911/PiStream?color=8e2de2)](https://github.com/d9911/PiStream/commits) [![Stars](https://img.shields.io/github/stars/d9911/PiStream?style=flat&color=f4b740)](https://github.com/d9911/PiStream/stargazers)
![version: 0.3.3](https://img.shields.io/badge/version-0.3.3-E00B41)

<img src="demo.gif" width="900" alt="День рождения найден в π, потом цифры становятся путём и мозаикой, в светлой и тёмной теме">

</div>

## ✨ Что умеет

<table>
<tr>
<td width="33%" valign="top"><h3>🎂 Найди себя в π</h3>введите день рождения или любое число и увидите его место среди знаков; маленькая картинка уже готова, чтобы поделиться</td>
<td width="33%" valign="top"><h3>🎨 π как рисунок</h3>путь или мозаика из миллиона знаков и меньше, можно сохранить как обои для компьютера или телефона</td>
<td width="33%" valign="top"><h3>🔢 До десяти миллионов знаков</h3>любое количество знаков после запятой от 1 до 10 000 000, последний округляется</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>📊 Статистика</h3>как часто встречается каждая цифра и где самый длинный ряд одной цифры</td>
<td width="33%" valign="top"><h3>🧮 Четыре алгоритма</h3>посчитайте одно и то же число четырьмя способами и сравните время</td>
<td width="33%" valign="top"><h3>🪟 Окно не зависает</h3>расчёт идёт в отдельном потоке, остановить его можно кнопкой или <kbd>Esc</kbd></td>
</tr>
<tr>
<td width="33%" valign="top"><h3>📋 Копирование и файл</h3>число целиком попадает в буфер обмена или в <code>.txt</code>; в окне видны первые 2 000 знаков</td>
<td width="33%" valign="top"><h3>🌍 11 языков</h3>программа открывается на языке вашей системы; другой можно выбрать вверху окна</td>
<td width="33%" valign="top"><h3>🌗 Две темы</h3>светлая и тёмная; программа помнит ваш выбор</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>⌨️ С клавиатуры</h3><kbd>Cmd</kbd> <kbd>Enter</kbd> или <kbd>Ctrl</kbd> <kbd>Enter</kbd> запускает расчёт</td>
<td width="33%" valign="top"><h3>🔄 Находит обновления</h3>по кнопке или, если включить, раз в день; перед открытием файла сверяется контрольная сумма</td>
<td width="33%" valign="top"><h3>🖥️ Консольная версия</h3>лежит в том же пакете, пока на русском; её режим Ultra Scale пишет знаки в файл по ходу расчёта</td>
</tr>
</table>

Окно говорит на английском, испанском, португальском, немецком, французском, корейском, японском, китайском, хинди, украинском и русском.

## 📸 Скриншоты

<table>
<tr>
<td width="50%" valign="top"><img src="screenshots/ru/light.png" alt="Светлая тема"><br><b>☀️ Светлая тема</b></td>
<td width="50%" valign="top"><img src="screenshots/dark.png" alt="Тёмная тема"><br><b>🌙 Тёмная тема</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/algorithms.png" alt="Четыре алгоритма"><br><b>🧮 Четыре алгоритма</b></td>
<td width="50%" valign="top"><img src="screenshots/find.png" alt="Найди себя в π"><br><b>🎂 Найди себя в π</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/path.png" alt="Миллион знаков как путь"><br><b>🎨 Миллион знаков как путь</b></td>
<td width="50%" valign="top"><img src="screenshots/history.png" alt="Гонка алгоритмов"><br><b>🕘 Гонка алгоритмов</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/ru/settings.png" alt="Настройки"><br><b>⚙️ Настройки</b></td>
<td width="50%" valign="top"><img src="screenshots/update.png" alt="Вышла новая версия"><br><b>🔄 Вышла новая версия</b></td>
</tr>
</table>

## 📦 Установка

Возьмите файл для своей системы из [последнего выпуска](https://github.com/d9911/PiStream/releases/latest). Все файлы собирает GitHub из этого исходного кода. Установщики сначала показывают, что именно будет установлено, и условия.

| Система | Файл | Как установить |
| --- | --- | --- |
| <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86_64-setup.exe` | запустите; права администратора не нужны |
| <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86_64.exe`, `.zip` | установка не нужна; в ZIP есть и консольная версия |
| <img alt="Windows ARM64" src="https://img.shields.io/badge/Windows%20ARM64-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-arm64-setup.exe`, `.exe`, `.zip` | Snapdragon |
| <img alt="Windows 10 32-bit" src="https://img.shields.io/badge/Windows%2010%2032--bit-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86-setup.exe`, `.exe`, `.zip` | 32-bit |
| <img alt="Apple silicon" src="https://img.shields.io/badge/Apple%20silicon-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-arm64.pkg`, `.dmg`, `.zip` | PKG ставит программу по шагам; из DMG перетащите её в Applications |
| <img alt="Mac Intel" src="https://img.shields.io/badge/Mac%20Intel-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-x86_64.pkg`, `.dmg`, `.zip` | PKG ставит программу по шагам; из DMG перетащите её в Applications |
| <img alt="Любой Mac" src="https://img.shields.io/badge/%D0%9B%D1%8E%D0%B1%D0%BE%D0%B9%20Mac-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-universal.pkg`, `.dmg`, `.zip` | для обоих процессоров, если не знаете, какой у вас |
| <img alt="Любой Linux" src="https://img.shields.io/badge/%D0%9B%D1%8E%D0%B1%D0%BE%D0%B9%20Linux-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64-setup.run` | `sh PiStreamTerminal-*-setup.run` |
| <img alt="Любой Linux" src="https://img.shields.io/badge/%D0%9B%D1%8E%D0%B1%D0%BE%D0%B9%20Linux-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.AppImage` | `chmod +x PiStreamTerminal-*.AppImage`, затем откройте |
| <img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white"> <img alt="Debian" src="https://img.shields.io/badge/Debian-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DEB" src="https://img.shields.io/badge/DEB-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"></a><br>`pistreamterminal_…_amd64.deb` | `sudo apt install ./pistreamterminal_*.deb` |
| <img alt="Fedora" src="https://img.shields.io/badge/Fedora-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="RPM" src="https://img.shields.io/badge/RPM-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.rpm` | `sudo dnf install ./PiStreamTerminal-*.rpm` |
| <img alt="Arch Linux" src="https://img.shields.io/badge/Arch%20Linux-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.pkg.tar.zst` | `sudo pacman -U PiStreamTerminal-*.pkg.tar.zst` |
| <img alt="Любой Linux" src="https://img.shields.io/badge/%D0%9B%D1%8E%D0%B1%D0%BE%D0%B9%20Linux-55685C?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="TAR.GZ" src="https://img.shields.io/badge/TAR.GZ-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.tar.gz` | распакуйте и запустите `PiStreamTerminal` |

🦾 Для Linux на ARM64 есть такие же шесть файлов: в имени `aarch64` или `arm64` вместо `x86_64` или `amd64`. Файлам для Linux нужна glibc 2.35 или новее, как в Ubuntu 22.04.

<details>
<summary><b>🛟 Первый запуск: предупреждения, условия и контрольные суммы</b></summary>

У файлов нет платной подписи, поэтому система предупредит о неизвестном разработчике.

- 🪟 **Windows:** в окне SmartScreen нажмите **«Подробнее»**, затем **«Выполнить в любом случае»**
- 🍎 **macOS:** **Системные настройки → Конфиденциальность и безопасность → Всё равно открыть**
- 🐧 **AppImage без FUSE:** добавьте `--appimage-extract-and-run`. Консольная версия запускается с `--cli`

Перед первым расчётом программа попросит принять [условия и отказ от ответственности](../app/assets/terms/ru.txt); на Windows об этом спрашивает установщик.

Проверить файл можно по `SHA256SUMS.txt` из выпуска.

<img src="screenshots/terms.png" width="600" alt="Первый запуск: предупреждения, условия и контрольные суммы">

</details>

🔄 **Обновление:** установите один раз, дальше обновляйтесь из программы: **⚙️ «Настройки» → «Обновления» → «Проверить обновления»**. Она найдёт новую версию на GitHub, скачает файл и сверит SHA-256.

| Ваша копия | Что будет дальше |
| --- | --- |
| 🪟 Установлена на Windows | программа закроется, обновится и откроется снова |
| 🐧 AppImage, SETUP | файл заменится, и программа откроется снова |
| 🍎 macOS | откроется образ, перетащите программу в Applications |
| 🐧 DEB, RPM, Arch, TAR.GZ | программа покажет команду для вашего вида пакета |

🔕 **По умолчанию запросов нет.** В том же разделе можно включить автоматическую проверку: при каждом запуске, раз в день или раз в неделю. Она только узнаёт у GitHub номер последней версии. Скачивание начинается по вашей кнопке.

## 🧠 Как считает

```mermaid
flowchart LR
  A["Знаки и алгоритм"] --> B["Числа GMP и MPFR с запасом знаков"] --> C["Сумма ряда"] --> D["Округление"] --> E["π на экране, в буфере обмена или в файле"]
  C -. "Esc" .-> F["Расчёт остановлен"]
  classDef start fill:#ff385c,stroke:#7a0522,color:#ffffff
  classDef step fill:#ffe1e7,stroke:#e00b41,color:#3a0a16
  classDef done fill:#8e2de2,stroke:#4a1180,color:#ffffff
  class A start
  class B,C,D,F step
  class E done
```

**Ряд Чудновских** добавляет около 14 знаков с каждым членом. *Binary splitting* считает ту же сумму деревом целых чисел, а прямой вариант складывает члены по одному. Половины дерева считаются одновременно на нескольких ядрах.

$$\frac{1}{\pi}=12\sum_{k=0}^{\infty}\frac{(-1)^k\,(6k)!\,(13591409+545140134k)}{(3k)!\,(k!)^3\,640320^{3k+3/2}}$$

**Гаусс — Лежандр (AGM)** начинает с $a_0=1,\ b_0=\tfrac{1}{\sqrt2},\ t_0=\tfrac14,\ p_0=1$ и на каждом шаге примерно удваивает число верных знаков. В консольной версии он называется «алгоритм Борвейна».

$$\pi\approx\frac{(a_n+b_n)^2}{4t_n}$$

**Формуле Мачина** 1706 года хватает двух арктангенсов.

$$\frac{\pi}{4}=4\arctan\frac{1}{5}-\arctan\frac{1}{239}$$

## ⚡ Скорость

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#e00b41"}}}}%%
xychart-beta horizontal
  title "10 000 знаков, миллисекунды: меньше — лучше"
  x-axis ["Чудновские, binary splitting", "Гаусс — Лежандр, AGM", "Чудновские, прямой ряд", "Мачин"]
  y-axis "Миллисекунды" 0 --> 400
  bar [0.9, 1.9, 69, 344]
```

| Алгоритм | 1 000 | 10 000 | 100 000 | 1 000 000 | 10 000 000 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Чудновские, binary splitting | 0,0001 | 0,0009 | 0,014 | 0,26 | 4,89 |
| Гаусс — Лежандр, AGM | 0,0001 | 0,0019 | 0,057 | 1,10 | — |
| Чудновские, прямой ряд | 0,0003 | 0,069 | — | — | — |
| Мачин | 0,0013 | 0,34 | 77,4 | — | — |

Секунды, медиана трёх запусков 31 декабря 2026 года: облачная машина с двумя ядрами ARM Cortex-A78, Linux, Rust 1.100, release-сборка. Прочерк значит, что замера не было. На вашем компьютере время будет другим.

## 🚀 Запуск из исходного кода

На Windows откройте `command\Start.cmd` двойным щелчком. На macOS и Linux:

```bash
git clone https://github.com/d9911/PiStream.git
cd PiStream
sh command/Start.command
```

При первом запуске собираются GMP и сама программа, это занимает несколько минут. Нужны [Rust](https://rustup.rs) 1.94 или новее, инструменты C и, для сборки пакетов, Python 3.11 или новее. Команды сами находят эти инструменты и предлагают поставить недостающие; подробности для каждой системы есть в [описании сборки](INSTALLERS.md).

| Файл в папке [command](../command) | Что делает |
| --- | --- |
| ▶️ `Start` | открывает программу; при первом запуске собирает её |
| 🖥️ `Console` | версия для терминала; результаты попадают в `build` |
| 🧰 `Setup` | находит инструменты для сборки и предлагает поставить недостающие |
| 📦 `Build` | при необходимости готовит компьютер и собирает в `build` файлы для всех систем; Mac собирает только свои |
| ✅ `Check` | форматирование, Clippy и тесты |
| ☁️ `Download` | ждёт GitHub и кладёт в `build` файлы для всех систем |
| 🏷️ `Release` | записывает новую версию и печатает команды Git |

Каждая команда есть в двух видах: `.cmd` для Windows и `.command` для macOS и Linux. Более мелкие шаги покажет `make -C command help`.

## 🗂️ Что где лежит

| | Папка | Что внутри |
| :---: | --- | --- |
| 🦀 | [app](../app) | проект на Rust: `Cargo.toml`, исходный код, тесты, замеры, иконки, шрифты, условия |
| 🪟 | [app/src/desktop](../app/src/desktop) | окно, поиск в π, рисунки, темы, история, обновления |
| 🌍 | [app/src/desktop/language](../app/src/desktop/language) | переводы окна, по файлу на язык |
| 🧮 | [app/src/calculation.rs](../app/src/calculation.rs) | четыре алгоритма; расчёт можно отменить |
| ⌨️ | [command](../command) | всё, что запускают вручную |
| 📦 | [tools/builder](../tools/builder) | пакеты для Windows, macOS и Linux |
| 🚀 | [tools](../tools) | скрипты сборки, версия, настройки установщика, проверки пакетов |
| 📚 | [docs](../docs) | переводы, история версий, картинки, заметки об архитектуре |
| 🤖 | [.github/workflows](../.github/workflows) | проверки и выпуски |

Готовые файлы появляются в `build`, в Git эта папка не хранится. Ядро консольной версии гексагональное: `domain`, `ports` и `adapters` внутри `app/src`, подробнее в [заметках](architecture/HEXAGONAL_ARCHITECTURE.md).

## 🧩 Технологии

| Технология | Что здесь делает | Где |
| --- | --- | --- |
| <img alt="Rust 1.94+" src="https://img.shields.io/badge/Rust%201.94%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white"> | вся программа, один файл без среды выполнения | [app/src](../app/src) |
| <img alt="egui" src="https://img.shields.io/badge/egui-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA0aDE4djE2SDN6TTMgOWgxOE02IDYuNTAwaC4xMDAiLz48L3N2Zz4%3D&amp;logoColor=white"> | окно, которое программа рисует сама через OpenGL | [app/src/desktop](../app/src/desktop) |
| <img alt="GMP" src="https://img.shields.io/badge/GMP-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> | целые числа любой длины | [app/src/calculation.rs](../app/src/calculation.rs) |
| <img alt="MPFR" src="https://img.shields.io/badge/MPFR-7A2E8F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> | числа с любой точностью и π, с которым тесты сверяют до 1 000 знаков | [app/tests](../app/tests) |
| <img alt="Tokio" src="https://img.shields.io/badge/Tokio-2B5B84?style=for-the-badge&amp;logo=tokio&amp;logoColor=white"> | выполняет консольную версию | [app/src/ports](../app/src/ports) |
| <img alt="ureq + rustls" src="https://img.shields.io/badge/ureq%20%2B%20rustls-0B6B3F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSI4IiBjeT0iMTUiIHI9IjQiLz48cGF0aCBkPSJNMTEgMTJsOS05TTE2IDdsMyAzIi8%2BPC9zdmc%2B&amp;logoColor=white"> | спрашивает у GitHub о новой версии по HTTPS | [app/src/desktop/update.rs](../app/src/desktop/update.rs) |
| <img alt="SHA-256" src="https://img.shields.io/badge/SHA--256-4B5563?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDN2NmMwIDUtNCA4LTggOS00LTEtOC00LTgtOVY2ek04LjUwMCAxMmwyLjUwMCAyLjUwMCA0LjUwMC01Ii8%2BPC9zdmc%2B&amp;logoColor=white"> | сверяет скачанный файл с контрольной суммой | [app/src/desktop/update.rs](../app/src/desktop/update.rs) |
| <img alt="Noto fonts" src="https://img.shields.io/badge/Noto%20fonts-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white"> | китайские, японские, корейские буквы и хинди, только те, что нужны окну | [app/assets/fonts](../app/assets/fonts) |
| <img alt="Python 3.11+" src="https://img.shields.io/badge/Python%203.11%2B-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white"> | собирает и проверяет пакеты для всех систем | [tools/builder](../tools/builder) |
| <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-264B99?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> | установщик для Windows | [tools/packaging/installer.iss](../tools/packaging/installer.iss) |
| <img alt="Zig" src="https://img.shields.io/badge/Zig-B8720A?style=for-the-badge&amp;logo=zig&amp;logoColor=white"> | компилятор C и компоновщик для других систем и процессоров | [tools/builder/cross.py](../tools/builder/cross.py) |
| <img alt="GitHub Actions" src="https://img.shields.io/badge/GitHub%20Actions-1F6FD1?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white"> | проверяет каждый push и делает выпуски | [.github/workflows](../.github/workflows) |

## 🏗️ Как выходит новая версия

Достаточно новой версии в `app/Cargo.toml` в ветке `master`. Остальное делает GitHub Actions и не выпускает одну версию дважды. Если хоть один файл не собрался, ничего не публикуется.

```mermaid
flowchart LR
  A["Новая версия в master"] --> L["🐧 Linux x64, ARM64"] --> LT["Установка, окно, расчёт"]
  A --> M["🍎 macOS arm64, Intel"] --> U["Одна программа для обоих"]
  A --> W["🪟 Windows x64, ARM64, x86"] --> WT["Установка, расчёт, обновление, удаление"]
  LT --> S["Контрольные суммы и список обновлений"]
  U --> S
  WT --> S
  S --> R["Выпуск на GitHub: 30 файлов"] --> N["Обновление в программе"]
  classDef start fill:#ff385c,stroke:#7a0522,color:#ffffff
  classDef done fill:#8e2de2,stroke:#4a1180,color:#ffffff
  class A start
  class R,N done
```

## 💡 Полезно знать

- 🥧 В окне можно посчитать до десяти миллионов знаков. Формула Мачина и прямой ряд Чудновских на длинных числах медленные, это видно в таблице выше.
- 🧾 Все четыре алгоритма сверяются с π из MPFR на 1, 5, 10, 50, 100 и 1 000 знаков.
- 🦾 Какой файл для Windows взять: `x86_64` почти для всех компьютеров, `arm64` для Snapdragon, `x86` только для старой 32-битной Windows 10.
- 💾 История хранит последние 10 вычислений в текстовых файлах. Кнопка «Открыть папку» показывает их.
- 🌍 Нашли ошибку в переводе? Тексты лежат в [app/src/desktop/language](../app/src/desktop/language).

## 👤 Автор и лицензии

Denis Gutsuliak · [d9911.org](https://d9911.org/) · 2025–2026

Лицензия: [GNU GPL v3](../LICENSE). GMP и MPFR подключены через пакет [gmp-mpfr-sys](https://crates.io/crates/gmp-mpfr-sys) со своими лицензиями; в пакеты входят тексты лицензий библиотек. Шрифты Noto: [SIL OFL 1.1](../app/assets/fonts/OFL.txt).

Нашли ошибку или есть идея? [Напишите об этом](https://github.com/d9911/PiStream/issues/new).

<img alt="GNU GPL v3" src="https://img.shields.io/badge/GNU%20GPL%20v3-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="GMP + MPFR: LGPL v3" src="https://img.shields.io/badge/GMP%20%2B%20MPFR%3A%20LGPL%20v3-4B5563?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="Noto: SIL OFL 1.1" src="https://img.shields.io/badge/Noto%3A%20SIL%20OFL%201.1-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white">
