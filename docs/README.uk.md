<div align="center">

<img src="../app/assets/icons/pistream-512.png" width="120" alt="">

# PiStreamTerminal

🌐 [English](../README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh.md) · [हिन्दी](README.hi.md) · **Українська** · [Русский](README.ru.md)

<img alt="Rust 1.94+" src="https://img.shields.io/badge/Rust%201.94%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white"> <img alt="egui" src="https://img.shields.io/badge/egui-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA0aDE4djE2SDN6TTMgOWgxOE02IDYuNTAwaC4xMDAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="OpenGL" src="https://img.shields.io/badge/OpenGL-5586A4?style=for-the-badge&amp;logo=opengl&amp;logoColor=white"> <img alt="GMP" src="https://img.shields.io/badge/GMP-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="MPFR" src="https://img.shields.io/badge/MPFR-7A2E8F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="Tokio" src="https://img.shields.io/badge/Tokio-2B5B84?style=for-the-badge&amp;logo=tokio&amp;logoColor=white"> <img alt="Noto fonts" src="https://img.shields.io/badge/Noto%20fonts-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Criterion" src="https://img.shields.io/badge/Criterion-3C6E71?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNSAyMHYtNU0xMCAyMFYxMU0xNSAyMFY4TTIwIDIwVjQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Clippy" src="https://img.shields.io/badge/Clippy-B7410E?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAxMmw1IDVMMjAgNiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="ureq + rustls" src="https://img.shields.io/badge/ureq%20%2B%20rustls-0B6B3F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSI4IiBjeT0iMTUiIHI9IjQiLz48cGF0aCBkPSJNMTEgMTJsOS05TTE2IDdsMyAzIi8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="SHA-256" src="https://img.shields.io/badge/SHA--256-4B5563?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDN2NmMwIDUtNCA4LTggOS00LTEtOC00LTgtOVY2ek04LjUwMCAxMmwyLjUwMCAyLjUwMCA0LjUwMC01Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="Python 3.11+" src="https://img.shields.io/badge/Python%203.11%2B-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white"> <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-264B99?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Zig" src="https://img.shields.io/badge/Zig-B8720A?style=for-the-badge&amp;logo=zig&amp;logoColor=white"> <img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> <img alt="SquashFS" src="https://img.shields.io/badge/SquashFS-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="GNU Make" src="https://img.shields.io/badge/GNU%20Make-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="GitHub Actions" src="https://img.shields.io/badge/GitHub%20Actions-1F6FD1?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white"> <img alt="Mermaid" src="https://img.shields.io/badge/Mermaid-C2255C?style=for-the-badge&amp;logo=mermaid&amp;logoColor=white"> <img alt="LaTeX" src="https://img.shields.io/badge/LaTeX-008080?style=for-the-badge&amp;logo=latex&amp;logoColor=white"> <img alt="Markdown" src="https://img.shields.io/badge/Markdown-000000?style=for-the-badge&amp;logo=markdown&amp;logoColor=white">

<img alt="Від 1 до 10 000 000 знаків" src="https://img.shields.io/badge/%D0%92%D1%96%D0%B4%201%20%D0%B4%D0%BE%2010%20000%20000%20%D0%B7%D0%BD%D0%B0%D0%BA%D1%96%D0%B2-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="4 алгоритми" src="https://img.shields.io/badge/4%20%D0%B0%D0%BB%D0%B3%D0%BE%D1%80%D0%B8%D1%82%D0%BC%D0%B8-8E2DE2?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA3YzEtMiAyLTIgNC0yaDEyTTkgNWMwIDYtMSAxMS00IDE0TTE1IDV2MTFjMCAyIDEgMyA0IDIiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Чудновські" src="https://img.shields.io/badge/%D0%A7%D1%83%D0%B4%D0%BD%D0%BE%D0%B2%D1%81%D1%8C%D0%BA%D1%96-8E2DE2?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgNHY0TTEyIDhMNiAxNE0xMiA4bDYgNk02IDE0bC0zIDZNNiAxNGwzIDZNMTggMTRsLTMgNk0xOCAxNGwzIDYiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Гаусс — Лежандр" src="https://img.shields.io/badge/%D0%93%D0%B0%D1%83%D1%81%D1%81%20%E2%80%94%20%D0%9B%D0%B5%D0%B6%D0%B0%D0%BD%D0%B4%D1%80-5F2EEA?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMjAgMTJhOCA4IDAgMSAxLTMtNk0xNyAydjRoLTQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Мечин, 1706" src="https://img.shields.io/badge/%D0%9C%D0%B5%D1%87%D0%B8%D0%BD%2C%201706-B8860B?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAyMEwyMCA2TTQgMjBoMTdNMTEgMjBjMC0zLTEtNC0yLTUiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Звірено з MPFR" src="https://img.shields.io/badge/%D0%97%D0%B2%D1%96%D1%80%D0%B5%D0%BD%D0%BE%20%D0%B7%20MPFR-0B7A75?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAxMmw1IDVMMjAgNiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="Світла і темна" src="https://img.shields.io/badge/%D0%A1%D0%B2%D1%96%D1%82%D0%BB%D0%B0%20%D1%96%20%D1%82%D0%B5%D0%BC%D0%BD%D0%B0-444B5A?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSI4Ii8%2BPHBhdGggZD0iTTEyIDR2MTZNMTUgNnYxMk0xOCA4djgiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Працює без мережі" src="https://img.shields.io/badge/%D0%9F%D1%80%D0%B0%D1%86%D1%8E%D1%94%20%D0%B1%D0%B5%D0%B7%20%D0%BC%D0%B5%D1%80%D0%B5%D0%B6%D1%96-2E8B57?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA5YzUtNSAxMy01IDE4IDBNNyAxM2MzLTMgNy0zIDEwIDBNMTIgMThoLjEwME00IDIwTDIwIDQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Без телеметрії" src="https://img.shields.io/badge/%D0%91%D0%B5%D0%B7%20%D1%82%D0%B5%D0%BB%D0%B5%D0%BC%D0%B5%D1%82%D1%80%D1%96%D1%97-2E8B57?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyAxMmM0LTggMTQtOCAxOCAwLTQgOC0xNCA4LTE4IDB6TTQgMjBMMjAgNCIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="11 мов" src="https://img.shields.io/badge/11%20%D0%BC%D0%BE%D0%B2-3557B0?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSI5Ii8%2BPHBhdGggZD0iTTMgMTJoMThNMTIgM2MtNiA2LTYgMTIgMCAxOE0xMiAzYzYgNiA2IDEyIDAgMTgiLz48L3N2Zz4%3D&amp;logoColor=white">

**Скільки знаків π вам потрібно?** Виберіть будь-яку кількість від одного до десяти мільйонів: PiStreamTerminal обчислить їх в окремому вікні, на вашому комп’ютері й без інтернету. 🥧

<a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="macOS 11+" src="https://img.shields.io/badge/macOS%2011%2B-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Debian" src="https://img.shields.io/badge/Debian-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Fedora" src="https://img.shields.io/badge/Fedora-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Arch Linux" src="https://img.shields.io/badge/Arch%20Linux-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a>

<a href="https://github.com/d9911/PiStream/releases/latest"><b>Завантажити</b></a> · <a href="CHANGELOG.md">Історія версій</a> · <a href="https://github.com/d9911/PiStream/issues">Зворотний зв’язок</a> · <a href="https://d9911.org/">Сайт автора</a>

[![Release](https://img.shields.io/github/v/release/d9911/PiStream?label=release&color=e00b41)](https://github.com/d9911/PiStream/releases/latest) [![Downloads](https://img.shields.io/github/downloads/d9911/PiStream/total?color=ff385c)](https://github.com/d9911/PiStream/releases) [![Check](https://github.com/d9911/PiStream/actions/workflows/check.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/check.yml) [![Release build](https://github.com/d9911/PiStream/actions/workflows/release.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/release.yml) [![Last commit](https://img.shields.io/github/last-commit/d9911/PiStream?color=8e2de2)](https://github.com/d9911/PiStream/commits) [![Stars](https://img.shields.io/github/stars/d9911/PiStream?style=flat&color=f4b740)](https://github.com/d9911/PiStream/stargazers)
![version: 0.3.3](https://img.shields.io/badge/version-0.3.3-E00B41)

<img src="demo.gif" width="900" alt="День народження знайдено в π, потім цифри стають шляхом і мозаїкою, у світлій і темній темі">

</div>

## ✨ Що вміє

<table>
<tr>
<td width="33%" valign="top"><h3>🎂 Знайди себе в π</h3>введіть день народження або будь-яке число й побачите його місце серед знаків; маленька картинка вже готова, щоб поділитися</td>
<td width="33%" valign="top"><h3>🎨 π як малюнок</h3>шлях або мозаїка з щонайбільше мільйона знаків, які можна зберегти як шпалери для комп’ютера чи телефона</td>
<td width="33%" valign="top"><h3>🔢 До десяти мільйонів знаків</h3>будь-яка кількість знаків після коми від 1 до 10 000 000, останній округлюється</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>📊 Статистика</h3>як часто трапляється кожна цифра і де найдовший ряд однієї цифри</td>
<td width="33%" valign="top"><h3>🧮 Чотири алгоритми</h3>обчисліть одне й те саме число чотирма способами і порівняйте час</td>
<td width="33%" valign="top"><h3>🪟 Вікно не зависає</h3>обчислення йде в окремому потоці, зупинити його можна кнопкою або <kbd>Esc</kbd></td>
</tr>
<tr>
<td width="33%" valign="top"><h3>📋 Копіювання і файл</h3>число повністю потрапляє в буфер обміну або в <code>.txt</code>; у вікні видно перші 2 000 знаків</td>
<td width="33%" valign="top"><h3>🌍 11 мов</h3>програма відкривається мовою вашої системи; іншу можна вибрати вгорі вікна</td>
<td width="33%" valign="top"><h3>🌗 Дві теми</h3>світла й темна; програма пам’ятає ваш вибір</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>⌨️ З клавіатури</h3><kbd>Cmd</kbd> <kbd>Enter</kbd> або <kbd>Ctrl</kbd> <kbd>Enter</kbd> запускає обчислення</td>
<td width="33%" valign="top"><h3>🔄 Знаходить оновлення</h3>за кнопкою або, якщо ввімкнути, раз на день; перед відкриттям файлу звіряється контрольна сума</td>
<td width="33%" valign="top"><h3>🖥️ Консольна версія</h3>лежить у тому самому пакеті, поки російською; її режим Ultra Scale пише знаки у файл під час обчислення</td>
</tr>
</table>

Вікно говорить англійською, іспанською, португальською, німецькою, французькою, корейською, японською, китайською, гінді, українською та російською.

## 📸 Знімки екрана

<table>
<tr>
<td width="50%" valign="top"><img src="screenshots/uk/light.png" alt="Світла тема"><br><b>☀️ Світла тема</b></td>
<td width="50%" valign="top"><img src="screenshots/dark.png" alt="Темна тема"><br><b>🌙 Темна тема</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/algorithms.png" alt="Чотири алгоритми"><br><b>🧮 Чотири алгоритми</b></td>
<td width="50%" valign="top"><img src="screenshots/find.png" alt="Знайди себе в π"><br><b>🎂 Знайди себе в π</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/path.png" alt="Мільйон знаків як шлях"><br><b>🎨 Мільйон знаків як шлях</b></td>
<td width="50%" valign="top"><img src="screenshots/history.png" alt="Перегони алгоритмів"><br><b>🕘 Перегони алгоритмів</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/uk/settings.png" alt="Налаштування"><br><b>⚙️ Налаштування</b></td>
<td width="50%" valign="top"><img src="screenshots/update.png" alt="Вийшла нова версія"><br><b>🔄 Вийшла нова версія</b></td>
</tr>
</table>

## 📦 Встановлення

Візьміть файл для своєї системи з [останнього випуску](https://github.com/d9911/PiStream/releases/latest). Усі файли збирає GitHub із цього вихідного коду. Інсталятори спершу показують, що саме буде встановлено, і умови.

| Система | Файл | Як установити |
| --- | --- | --- |
| <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86_64-setup.exe` | запустіть; права адміністратора не потрібні |
| <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86_64.exe`, `.zip` | встановлення не потрібне; у ZIP є й консольна версія |
| <img alt="Windows ARM64" src="https://img.shields.io/badge/Windows%20ARM64-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-arm64-setup.exe`, `.exe`, `.zip` | Snapdragon |
| <img alt="Windows 10 32-bit" src="https://img.shields.io/badge/Windows%2010%2032--bit-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86-setup.exe`, `.exe`, `.zip` | 32-bit |
| <img alt="Apple silicon" src="https://img.shields.io/badge/Apple%20silicon-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-arm64.pkg`, `.dmg`, `.zip` | PKG встановлює крок за кроком; з DMG перетягніть програму до Applications |
| <img alt="Mac Intel" src="https://img.shields.io/badge/Mac%20Intel-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-x86_64.pkg`, `.dmg`, `.zip` | PKG встановлює крок за кроком; з DMG перетягніть програму до Applications |
| <img alt="Будь-який Mac" src="https://img.shields.io/badge/%D0%91%D1%83%D0%B4%D1%8C--%D1%8F%D0%BA%D0%B8%D0%B9%20Mac-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-universal.pkg`, `.dmg`, `.zip` | для обох процесорів, якщо не знаєте, який у вас |
| <img alt="Будь-який Linux" src="https://img.shields.io/badge/%D0%91%D1%83%D0%B4%D1%8C--%D1%8F%D0%BA%D0%B8%D0%B9%20Linux-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64-setup.run` | `sh PiStreamTerminal-*-setup.run` |
| <img alt="Будь-який Linux" src="https://img.shields.io/badge/%D0%91%D1%83%D0%B4%D1%8C--%D1%8F%D0%BA%D0%B8%D0%B9%20Linux-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.AppImage` | `chmod +x PiStreamTerminal-*.AppImage`, потім відкрийте |
| <img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white"> <img alt="Debian" src="https://img.shields.io/badge/Debian-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DEB" src="https://img.shields.io/badge/DEB-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"></a><br>`pistreamterminal_…_amd64.deb` | `sudo apt install ./pistreamterminal_*.deb` |
| <img alt="Fedora" src="https://img.shields.io/badge/Fedora-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="RPM" src="https://img.shields.io/badge/RPM-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.rpm` | `sudo dnf install ./PiStreamTerminal-*.rpm` |
| <img alt="Arch Linux" src="https://img.shields.io/badge/Arch%20Linux-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.pkg.tar.zst` | `sudo pacman -U PiStreamTerminal-*.pkg.tar.zst` |
| <img alt="Будь-який Linux" src="https://img.shields.io/badge/%D0%91%D1%83%D0%B4%D1%8C--%D1%8F%D0%BA%D0%B8%D0%B9%20Linux-55685C?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="TAR.GZ" src="https://img.shields.io/badge/TAR.GZ-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.tar.gz` | розпакуйте і запустіть `PiStreamTerminal` |

🦾 Для Linux на ARM64 є такі самі шість файлів: у назві `aarch64` або `arm64` замість `x86_64` або `amd64`. Файлам для Linux потрібна glibc 2.35 або новіша, як в Ubuntu 22.04.

<details>
<summary><b>🛟 Перший запуск: попередження, умови та контрольні суми</b></summary>

Файли не мають платного підпису, тому система попередить про невідомого розробника.

- 🪟 **Windows:** у вікні SmartScreen натисніть **«Докладніше»**, потім **«Усе одно виконати»**
- 🍎 **macOS:** **Системні параметри → Приватність і безпека → Усе одно відкрити**
- 🐧 **AppImage без FUSE:** додайте `--appimage-extract-and-run`. Консольна версія запускається з `--cli`

Перед першим обчисленням програма попросить прийняти [умови та відмову від відповідальності](../app/assets/terms/uk.txt); на Windows про це питає інсталятор.

Перевірити файл можна за `SHA256SUMS.txt` із випуску.

<img src="screenshots/terms.png" width="600" alt="Перший запуск: попередження, умови та контрольні суми">

</details>

🔄 **Оновлення:** встановіть один раз, далі оновлюйтеся з програми: **⚙️ «Налаштування» → «Оновлення» → «Перевірити оновлення»**. Вона знайде нову версію на GitHub, завантажить файл і звірить SHA-256.

| Ваша копія | Що буде далі |
| --- | --- |
| 🪟 Встановлена на Windows | програма закриється, оновиться і відкриється знову |
| 🐧 AppImage, SETUP | файл заміниться, і програма відкриється знову |
| 🍎 macOS | відкриється образ, перетягніть програму до Applications |
| 🐧 DEB, RPM, Arch, TAR.GZ | програма покаже команду для вашого виду пакета |

🔕 **Типово запитів немає.** У тому самому розділі можна ввімкнути автоматичну перевірку: під час кожного запуску, раз на день або раз на тиждень. Вона лише дізнається в GitHub номер останньої версії. Завантаження починається після вашого натискання.

## 🧠 Як рахує

```mermaid
flowchart LR
  A["Знаки та алгоритм"] --> B["Числа GMP і MPFR із запасом знаків"] --> C["Сума ряду"] --> D["Округлення"] --> E["π на екрані, у буфері обміну або у файлі"]
  C -. "Esc" .-> F["Обчислення зупинено"]
  classDef start fill:#ff385c,stroke:#7a0522,color:#ffffff
  classDef step fill:#ffe1e7,stroke:#e00b41,color:#3a0a16
  classDef done fill:#8e2de2,stroke:#4a1180,color:#ffffff
  class A start
  class B,C,D,F step
  class E done
```

**Ряд Чудновських** додає близько 14 знаків із кожним членом. *Binary splitting* обчислює ту саму суму деревом цілих чисел, а прямий варіант додає члени по одному. Половини дерева обчислюються одночасно на кількох ядрах.

$$\frac{1}{\pi}=12\sum_{k=0}^{\infty}\frac{(-1)^k\,(6k)!\,(13591409+545140134k)}{(3k)!\,(k!)^3\,640320^{3k+3/2}}$$

**Гаусс — Лежандр (AGM)** починає з $a_0=1,\ b_0=\tfrac{1}{\sqrt2},\ t_0=\tfrac14,\ p_0=1$ і на кожному кроці приблизно подвоює кількість правильних знаків. У консольній версії він називається Borwein.

$$\pi\approx\frac{(a_n+b_n)^2}{4t_n}$$

**Формулі Мечина** 1706 року вистачає двох арктангенсів.

$$\frac{\pi}{4}=4\arctan\frac{1}{5}-\arctan\frac{1}{239}$$

## ⚡ Швидкість

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#e00b41"}}}}%%
xychart-beta horizontal
  title "10 000 знаків, мілісекунди: менше — краще"
  x-axis ["Чудновські, binary splitting", "Гаусс — Лежандр, AGM", "Чудновські, прямий ряд", "Мечин"]
  y-axis "Мілісекунди" 0 --> 400
  bar [0.9, 1.9, 69, 344]
```

| Алгоритм | 1 000 | 10 000 | 100 000 | 1 000 000 | 10 000 000 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Чудновські, binary splitting | 0,0001 | 0,0009 | 0,014 | 0,26 | 4,89 |
| Гаусс — Лежандр, AGM | 0,0001 | 0,0019 | 0,057 | 1,10 | — |
| Чудновські, прямий ряд | 0,0003 | 0,069 | — | — | — |
| Мечин | 0,0013 | 0,34 | 77,4 | — | — |

Секунди, медіана трьох запусків 31 грудня 2026 року: хмарна машина з двома ядрами ARM Cortex-A78, Linux, Rust 1.100, release-збірка. Риска означає, що вимірювання не було. На вашому комп’ютері час буде іншим.

## 🚀 Запуск із вихідного коду

На Windows відкрийте `command\Start.cmd` подвійним клацанням. На macOS і Linux:

```bash
git clone https://github.com/d9911/PiStream.git
cd PiStream
sh command/Start.command
```

Під час першого запуску збираються GMP і сама програма, це триває кілька хвилин. Потрібні [Rust](https://rustup.rs) 1.94 або новіший, інструменти C і, для пакетів, Python 3.11 або новіший. Команди самі знаходять ці інструменти й пропонують установити відсутні; подробиці для кожної системи є в [описі збірки](INSTALLERS.md) (російською).

| Файл у папці [command](../command) | Що робить |
| --- | --- |
| ▶️ `Start` | відкриває програму; під час першого запуску збирає її |
| 🖥️ `Console` | версія для термінала; результати потрапляють у `build` |
| 🧰 `Setup` | знаходить інструменти для збірки і пропонує встановити відсутні |
| 📦 `Build` | за потреби готує комп’ютер і збирає в `build` файли для всіх систем; Mac збирає лише свої |
| ✅ `Check` | форматування, Clippy і тести |
| ☁️ `Download` | чекає на GitHub і кладе в `build` файли для всіх систем |
| 🏷️ `Release` | записує нову версію і друкує команди Git |

Кожна команда є у двох видах: `.cmd` для Windows і `.command` для macOS та Linux. Дрібніші кроки покаже `make -C command help`.

## 🗂️ Що де лежить

| | Папка | Що всередині |
| :---: | --- | --- |
| 🦀 | [app](../app) | проєкт на Rust: `Cargo.toml`, код, тести, вимірювання, іконки, шрифти, умови |
| 🪟 | [app/src/desktop](../app/src/desktop) | вікно, пошук у π, малюнки, теми, історія, оновлення |
| 🌍 | [app/src/desktop/language](../app/src/desktop/language) | переклади вікна, по файлу на мову |
| 🧮 | [app/src/calculation.rs](../app/src/calculation.rs) | чотири алгоритми; обчислення можна скасувати |
| ⌨️ | [command](../command) | усе, що запускають вручну |
| 📦 | [tools/builder](../tools/builder) | пакети для Windows, macOS і Linux |
| 🚀 | [tools](../tools) | скрипти збірки, версія, налаштування інсталятора, перевірки пакетів |
| 📚 | [docs](../docs) | переклади, історія версій, зображення, нотатки про архітектуру |
| 🤖 | [.github/workflows](../.github/workflows) | перевірки та випуски |

Готові файли з’являються в `build`, у Git ця папка не зберігається. Ядро консольної версії гексагональне: `domain`, `ports` і `adapters` усередині `app/src`, докладніше в [нотатках](architecture/HEXAGONAL_ARCHITECTURE.md) (російською).

## 🧩 Технології

| Технологія | Що тут робить | Де |
| --- | --- | --- |
| <img alt="Rust 1.94+" src="https://img.shields.io/badge/Rust%201.94%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white"> | уся програма, один файл без середовища виконання | [app/src](../app/src) |
| <img alt="egui" src="https://img.shields.io/badge/egui-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA0aDE4djE2SDN6TTMgOWgxOE02IDYuNTAwaC4xMDAiLz48L3N2Zz4%3D&amp;logoColor=white"> | вікно, яке програма малює сама через OpenGL | [app/src/desktop](../app/src/desktop) |
| <img alt="GMP" src="https://img.shields.io/badge/GMP-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> | цілі числа будь-якої довжини | [app/src/calculation.rs](../app/src/calculation.rs) |
| <img alt="MPFR" src="https://img.shields.io/badge/MPFR-7A2E8F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> | числа з будь-якою точністю і π, з яким тести звіряють до 1 000 знаків | [app/tests](../app/tests) |
| <img alt="Tokio" src="https://img.shields.io/badge/Tokio-2B5B84?style=for-the-badge&amp;logo=tokio&amp;logoColor=white"> | виконує консольну версію | [app/src/ports](../app/src/ports) |
| <img alt="ureq + rustls" src="https://img.shields.io/badge/ureq%20%2B%20rustls-0B6B3F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSI4IiBjeT0iMTUiIHI9IjQiLz48cGF0aCBkPSJNMTEgMTJsOS05TTE2IDdsMyAzIi8%2BPC9zdmc%2B&amp;logoColor=white"> | питає в GitHub про нову версію через HTTPS | [app/src/desktop/update.rs](../app/src/desktop/update.rs) |
| <img alt="SHA-256" src="https://img.shields.io/badge/SHA--256-4B5563?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDN2NmMwIDUtNCA4LTggOS00LTEtOC00LTgtOVY2ek04LjUwMCAxMmwyLjUwMCAyLjUwMCA0LjUwMC01Ii8%2BPC9zdmc%2B&amp;logoColor=white"> | звіряє завантажений файл із контрольною сумою | [app/src/desktop/update.rs](../app/src/desktop/update.rs) |
| <img alt="Noto fonts" src="https://img.shields.io/badge/Noto%20fonts-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white"> | китайські, японські, корейські літери та гінді, лише потрібні вікну | [app/assets/fonts](../app/assets/fonts) |
| <img alt="Python 3.11+" src="https://img.shields.io/badge/Python%203.11%2B-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white"> | збирає і перевіряє пакети для всіх систем | [tools/builder](../tools/builder) |
| <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-264B99?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> | інсталятор для Windows | [tools/packaging/installer.iss](../tools/packaging/installer.iss) |
| <img alt="Zig" src="https://img.shields.io/badge/Zig-B8720A?style=for-the-badge&amp;logo=zig&amp;logoColor=white"> | компілятор C і компонувальник для інших систем і процесорів | [tools/builder/cross.py](../tools/builder/cross.py) |
| <img alt="GitHub Actions" src="https://img.shields.io/badge/GitHub%20Actions-1F6FD1?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white"> | перевіряє кожен push і робить випуски | [.github/workflows](../.github/workflows) |

## 🏗️ Як виходить нова версія

Достатньо нової версії в `app/Cargo.toml` у гілці `master`. Решту робить GitHub Actions і не випускає одну версію двічі. Якщо хоч один файл не зібрався, нічого не публікується.

```mermaid
flowchart LR
  A["Нова версія в master"] --> L["🐧 Linux x64, ARM64"] --> LT["Встановлення, вікно, обчислення"]
  A --> M["🍎 macOS arm64, Intel"] --> U["Одна програма для обох"]
  A --> W["🪟 Windows x64, ARM64, x86"] --> WT["Встановлення, обчислення, оновлення, видалення"]
  LT --> S["Контрольні суми і список оновлень"]
  U --> S
  WT --> S
  S --> R["Випуск на GitHub: 30 файлів"] --> N["Оновлення в програмі"]
  classDef start fill:#ff385c,stroke:#7a0522,color:#ffffff
  classDef done fill:#8e2de2,stroke:#4a1180,color:#ffffff
  class A start
  class R,N done
```

## 💡 Корисно знати

- 🥧 У вікні можна обчислити до десяти мільйонів знаків. Формула Мечина і прямий ряд Чудновських на довгих числах повільні, це видно в таблиці вище.
- 🧾 Усі чотири алгоритми звіряються з π із MPFR на 1, 5, 10, 50, 100 і 1 000 знаків.
- 🦾 Який файл для Windows узяти: `x86_64` майже для всіх комп’ютерів, `arm64` для Snapdragon, `x86` лише для старої 32-бітної Windows 10.
- 💾 Історія зберігає останні 10 обчислень як текстові файли. Кнопка «Відкрити папку» показує їх.
- 🌍 Знайшли помилку в перекладі? Тексти лежать в [app/src/desktop/language](../app/src/desktop/language).

## 👤 Автор і ліцензії

Denis Gutsuliak · [d9911.org](https://d9911.org/) · 2025–2026

Ліцензія: [GNU GPL v3](../LICENSE). GMP і MPFR підключено через пакет [gmp-mpfr-sys](https://crates.io/crates/gmp-mpfr-sys) зі своїми ліцензіями; у пакети входять тексти ліцензій бібліотек. Шрифти Noto: [SIL OFL 1.1](../app/assets/fonts/OFL.txt).

Знайшли помилку або маєте ідею? [Напишіть про це](https://github.com/d9911/PiStream/issues/new).

<img alt="GNU GPL v3" src="https://img.shields.io/badge/GNU%20GPL%20v3-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="GMP + MPFR: LGPL v3" src="https://img.shields.io/badge/GMP%20%2B%20MPFR%3A%20LGPL%20v3-4B5563?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="Noto: SIL OFL 1.1" src="https://img.shields.io/badge/Noto%3A%20SIL%20OFL%201.1-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white">
