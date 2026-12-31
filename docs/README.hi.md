<div align="center">

<img src="../app/assets/icons/pistream-512.png" width="120" alt="">

# PiStreamTerminal

🌐 [English](../README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh.md) · **हिन्दी** · [Українська](README.uk.md) · [Русский](README.ru.md)

<img alt="Rust 1.94+" src="https://img.shields.io/badge/Rust%201.94%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white"> <img alt="egui" src="https://img.shields.io/badge/egui-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA0aDE4djE2SDN6TTMgOWgxOE02IDYuNTAwaC4xMDAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="OpenGL" src="https://img.shields.io/badge/OpenGL-5586A4?style=for-the-badge&amp;logo=opengl&amp;logoColor=white"> <img alt="GMP" src="https://img.shields.io/badge/GMP-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="MPFR" src="https://img.shields.io/badge/MPFR-7A2E8F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="Tokio" src="https://img.shields.io/badge/Tokio-2B5B84?style=for-the-badge&amp;logo=tokio&amp;logoColor=white"> <img alt="Noto fonts" src="https://img.shields.io/badge/Noto%20fonts-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Criterion" src="https://img.shields.io/badge/Criterion-3C6E71?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNSAyMHYtNU0xMCAyMFYxMU0xNSAyMFY4TTIwIDIwVjQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Clippy" src="https://img.shields.io/badge/Clippy-B7410E?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAxMmw1IDVMMjAgNiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="ureq + rustls" src="https://img.shields.io/badge/ureq%20%2B%20rustls-0B6B3F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSI4IiBjeT0iMTUiIHI9IjQiLz48cGF0aCBkPSJNMTEgMTJsOS05TTE2IDdsMyAzIi8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="SHA-256" src="https://img.shields.io/badge/SHA--256-4B5563?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDN2NmMwIDUtNCA4LTggOS00LTEtOC00LTgtOVY2ek04LjUwMCAxMmwyLjUwMCAyLjUwMCA0LjUwMC01Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="Python 3.11+" src="https://img.shields.io/badge/Python%203.11%2B-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white"> <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-264B99?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="Zig" src="https://img.shields.io/badge/Zig-B8720A?style=for-the-badge&amp;logo=zig&amp;logoColor=white"> <img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> <img alt="SquashFS" src="https://img.shields.io/badge/SquashFS-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="GNU Make" src="https://img.shields.io/badge/GNU%20Make-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="GitHub Actions" src="https://img.shields.io/badge/GitHub%20Actions-1F6FD1?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white"> <img alt="Mermaid" src="https://img.shields.io/badge/Mermaid-C2255C?style=for-the-badge&amp;logo=mermaid&amp;logoColor=white"> <img alt="LaTeX" src="https://img.shields.io/badge/LaTeX-008080?style=for-the-badge&amp;logo=latex&amp;logoColor=white"> <img alt="Markdown" src="https://img.shields.io/badge/Markdown-000000?style=for-the-badge&amp;logo=markdown&amp;logoColor=white">

<img alt="1 से 10,000,000 अंक" src="https://img.shields.io/badge/1%20%E0%A4%B8%E0%A5%87%2010%2C000%2C000%20%E0%A4%85%E0%A4%82%E0%A4%95-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> <img alt="4 एल्गोरिदम" src="https://img.shields.io/badge/4%20%E0%A4%8F%E0%A4%B2%E0%A5%8D%E0%A4%97%E0%A5%8B%E0%A4%B0%E0%A4%BF%E0%A4%A6%E0%A4%AE-8E2DE2?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA3YzEtMiAyLTIgNC0yaDEyTTkgNWMwIDYtMSAxMS00IDE0TTE1IDV2MTFjMCAyIDEgMyA0IDIiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="चुडनोव्स्की" src="https://img.shields.io/badge/%E0%A4%9A%E0%A5%81%E0%A4%A1%E0%A4%A8%E0%A5%8B%E0%A4%B5%E0%A5%8D%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%80-8E2DE2?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgNHY0TTEyIDhMNiAxNE0xMiA4bDYgNk02IDE0bC0zIDZNNiAxNGwzIDZNMTggMTRsLTMgNk0xOCAxNGwzIDYiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="गाउस–लजांद्र" src="https://img.shields.io/badge/%E0%A4%97%E0%A4%BE%E0%A4%89%E0%A4%B8%E2%80%93%E0%A4%B2%E0%A4%9C%E0%A4%BE%E0%A4%82%E0%A4%A6%E0%A5%8D%E0%A4%B0-5F2EEA?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMjAgMTJhOCA4IDAgMSAxLTMtNk0xNyAydjRoLTQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="मैचिन, 1706" src="https://img.shields.io/badge/%E0%A4%AE%E0%A5%88%E0%A4%9A%E0%A4%BF%E0%A4%A8%2C%201706-B8860B?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAyMEwyMCA2TTQgMjBoMTdNMTEgMjBjMC0zLTEtNC0yLTUiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="MPFR से मिलान" src="https://img.shields.io/badge/MPFR%20%E0%A4%B8%E0%A5%87%20%E0%A4%AE%E0%A4%BF%E0%A4%B2%E0%A4%BE%E0%A4%A8-0B7A75?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCAxMmw1IDVMMjAgNiIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="हल्का और गहरा" src="https://img.shields.io/badge/%E0%A4%B9%E0%A4%B2%E0%A5%8D%E0%A4%95%E0%A4%BE%20%E0%A4%94%E0%A4%B0%20%E0%A4%97%E0%A4%B9%E0%A4%B0%E0%A4%BE-444B5A?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSI4Ii8%2BPHBhdGggZD0iTTEyIDR2MTZNMTUgNnYxMk0xOCA4djgiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="इंटरनेट के बिना" src="https://img.shields.io/badge/%E0%A4%87%E0%A4%82%E0%A4%9F%E0%A4%B0%E0%A4%A8%E0%A5%87%E0%A4%9F%20%E0%A4%95%E0%A5%87%20%E0%A4%AC%E0%A4%BF%E0%A4%A8%E0%A4%BE-2E8B57?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA5YzUtNSAxMy01IDE4IDBNNyAxM2MzLTMgNy0zIDEwIDBNMTIgMThoLjEwME00IDIwTDIwIDQiLz48L3N2Zz4%3D&amp;logoColor=white"> <img alt="कोई टेलीमेट्री नहीं" src="https://img.shields.io/badge/%E0%A4%95%E0%A5%8B%E0%A4%88%20%E0%A4%9F%E0%A5%87%E0%A4%B2%E0%A5%80%E0%A4%AE%E0%A5%87%E0%A4%9F%E0%A5%8D%E0%A4%B0%E0%A5%80%20%E0%A4%A8%E0%A4%B9%E0%A5%80%E0%A4%82-2E8B57?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyAxMmM0LTggMTQtOCAxOCAwLTQgOC0xNCA4LTE4IDB6TTQgMjBMMjAgNCIvPjwvc3ZnPg%3D%3D&amp;logoColor=white"> <img alt="11 भाषाएँ" src="https://img.shields.io/badge/11%20%E0%A4%AD%E0%A4%BE%E0%A4%B7%E0%A4%BE%E0%A4%8F%E0%A4%81-3557B0?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSI5Ii8%2BPHBhdGggZD0iTTMgMTJoMThNMTIgM2MtNiA2LTYgMTIgMCAxOE0xMiAzYzYgNiA2IDEyIDAgMTgiLz48L3N2Zz4%3D&amp;logoColor=white">

**आपको π के कितने अंक चाहिए?** एक से एक करोड़ तक कोई भी संख्या चुनें: PiStreamTerminal उन्हें अपनी विंडो में, आपके कंप्यूटर पर, इंटरनेट के बिना निकालता है। 🥧

<a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="macOS 11+" src="https://img.shields.io/badge/macOS%2011%2B-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Debian" src="https://img.shields.io/badge/Debian-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Fedora" src="https://img.shields.io/badge/Fedora-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="Arch Linux" src="https://img.shields.io/badge/Arch%20Linux-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a>

<a href="https://github.com/d9911/PiStream/releases/latest"><b>डाउनलोड</b></a> · <a href="CHANGELOG.md">संस्करणों का इतिहास</a> · <a href="https://github.com/d9911/PiStream/issues">सुझाव</a> · <a href="https://d9911.org/">लेखक की साइट</a>

[![Release](https://img.shields.io/github/v/release/d9911/PiStream?label=release&color=e00b41)](https://github.com/d9911/PiStream/releases/latest) [![Downloads](https://img.shields.io/github/downloads/d9911/PiStream/total?color=ff385c)](https://github.com/d9911/PiStream/releases) [![Check](https://github.com/d9911/PiStream/actions/workflows/check.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/check.yml) [![Release build](https://github.com/d9911/PiStream/actions/workflows/release.yml/badge.svg)](https://github.com/d9911/PiStream/actions/workflows/release.yml) [![Last commit](https://img.shields.io/github/last-commit/d9911/PiStream?color=8e2de2)](https://github.com/d9911/PiStream/commits) [![Stars](https://img.shields.io/github/stars/d9911/PiStream?style=flat&color=f4b740)](https://github.com/d9911/PiStream/stargazers)
![version: 0.3.3](https://img.shields.io/badge/version-0.3.3-E00B41)

<img src="demo.gif" width="900" alt="π में जन्मदिन मिलता है, फिर अंक रास्ता और मोज़ेक बनते हैं, हल्की और गहरी थीम में">

</div>

## ✨ यह क्या करता है

<table>
<tr>
<td width="33%" valign="top"><h3>🎂 π में ख़ुद को खोजें</h3>जन्मदिन या कोई भी संख्या लिखें और अंकों के बीच उसका स्थान देखें; साझा करने के लिए छोटा चित्र तैयार मिलता है</td>
<td width="33%" valign="top"><h3>🎨 π का चित्र</h3>दस लाख तक अंकों से बना रास्ता या मोज़ेक, जिसे कंप्यूटर या फ़ोन के वॉलपेपर के रूप में सहेजा जा सकता है</td>
<td width="33%" valign="top"><h3>🔢 एक करोड़ अंकों तक</h3>दशमलव के बाद 1 से 10,000,000 तक कितने भी अंक, आख़िरी अंक पूर्णांकित होता है</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>📊 आँकड़े</h3>हर अंक कितनी बार आता है और एक ही अंक की सबसे लंबी कतार कहाँ है</td>
<td width="33%" valign="top"><h3>🧮 चार एल्गोरिदम</h3>एक ही संख्या चार तरीकों से निकालें और समय की तुलना करें</td>
<td width="33%" valign="top"><h3>🪟 विंडो अटकती नहीं</h3>गणना अलग थ्रेड में चलती है और बटन या <kbd>Esc</kbd> से रुकती है</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>📋 कॉपी करें या सहेजें</h3>पूरी संख्या क्लिपबोर्ड या <code>.txt</code> फ़ाइल में जाती है; विंडो पहले 2,000 अंक दिखाती है</td>
<td width="33%" valign="top"><h3>🌍 11 भाषाएँ</h3>प्रोग्राम आपके सिस्टम की भाषा में खुलता है; ऊपर से दूसरी भाषा चुन सकते हैं</td>
<td width="33%" valign="top"><h3>🌗 दो थीम</h3>हल्की और गहरी; प्रोग्राम आपकी पसंद याद रखता है</td>
</tr>
<tr>
<td width="33%" valign="top"><h3>⌨️ कीबोर्ड से</h3><kbd>Cmd</kbd> <kbd>Enter</kbd> या <kbd>Ctrl</kbd> <kbd>Enter</kbd> गणना शुरू करता है</td>
<td width="33%" valign="top"><h3>🔄 अपडेट ढूँढता है</h3>बटन से या, चालू करने पर, दिन में एक बार; फ़ाइल खोलने से पहले चेकसम मिलाया जाता है</td>
<td width="33%" valign="top"><h3>🖥️ कंसोल संस्करण</h3>उसी पैकेज में है, अभी रूसी में; इसका Ultra Scale मोड गणना के साथ-साथ अंक फ़ाइल में लिखता है</td>
</tr>
</table>

विंडो अंग्रेज़ी, स्पेनिश, पुर्तगाली, जर्मन, फ़्रेंच, कोरियाई, जापानी, चीनी, हिन्दी, यूक्रेनी और रूसी में है।

## 📸 स्क्रीन

<table>
<tr>
<td width="50%" valign="top"><img src="screenshots/hi/light.png" alt="हल्की थीम"><br><b>☀️ हल्की थीम</b></td>
<td width="50%" valign="top"><img src="screenshots/dark.png" alt="गहरी थीम"><br><b>🌙 गहरी थीम</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/algorithms.png" alt="चार एल्गोरिदम"><br><b>🧮 चार एल्गोरिदम</b></td>
<td width="50%" valign="top"><img src="screenshots/find.png" alt="π में ख़ुद को खोजें"><br><b>🎂 π में ख़ुद को खोजें</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/path.png" alt="रास्ता बने दस लाख अंक"><br><b>🎨 रास्ता बने दस लाख अंक</b></td>
<td width="50%" valign="top"><img src="screenshots/history.png" alt="एल्गोरिद्म की दौड़"><br><b>🕘 एल्गोरिद्म की दौड़</b></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="screenshots/hi/settings.png" alt="सेटिंग्स"><br><b>⚙️ सेटिंग्स</b></td>
<td width="50%" valign="top"><img src="screenshots/update.png" alt="नया संस्करण आ गया"><br><b>🔄 नया संस्करण आ गया</b></td>
</tr>
</table>

## 📦 इंस्टॉल करें

अपने सिस्टम की फ़ाइल [नवीनतम संस्करण](https://github.com/d9911/PiStream/releases/latest) से लें। सभी फ़ाइलें GitHub इसी सोर्स कोड से बनाता है। इंस्टॉलर पहले दिखाते हैं कि क्या इंस्टॉल होगा, और शर्तें भी।

| सिस्टम | फ़ाइल | इंस्टॉल कैसे करें |
| --- | --- | --- |
| <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86_64-setup.exe` | चलाएँ; एडमिन अधिकार ज़रूरी नहीं |
| <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86_64.exe`, `.zip` | इंस्टॉल की ज़रूरत नहीं; ZIP में कंसोल संस्करण भी है |
| <img alt="Windows ARM64" src="https://img.shields.io/badge/Windows%20ARM64-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-arm64-setup.exe`, `.exe`, `.zip` | Snapdragon |
| <img alt="Windows 10 32-bit" src="https://img.shields.io/badge/Windows%2010%2032--bit-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="EXE" src="https://img.shields.io/badge/EXE-0078D4?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTIgMmg5LjV2OS41SDJ6TTEyLjUgMkgyMnY5LjVoLTkuNXpNMiAxMi41aDkuNVYyMkgyek0xMi41IDEyLjVIMjJWMjJoLTkuNXoiLz48L3N2Zz4%3D&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-windows-x86-setup.exe`, `.exe`, `.zip` | 32-bit |
| <img alt="Apple silicon" src="https://img.shields.io/badge/Apple%20silicon-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-arm64.pkg`, `.dmg`, `.zip` | PKG कदम-दर-कदम इंस्टॉल करता है; DMG से प्रोग्राम को Applications में खींचें |
| <img alt="Mac Intel" src="https://img.shields.io/badge/Mac%20Intel-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-x86_64.pkg`, `.dmg`, `.zip` | PKG कदम-दर-कदम इंस्टॉल करता है; DMG से प्रोग्राम को Applications में खींचें |
| <img alt="कोई भी Mac" src="https://img.shields.io/badge/%E0%A4%95%E0%A5%8B%E0%A4%88%20%E0%A4%AD%E0%A5%80%20Mac-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DMG" src="https://img.shields.io/badge/DMG-555555?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a> <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="ZIP" src="https://img.shields.io/badge/ZIP-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-macos-universal.pkg`, `.dmg`, `.zip` | दोनों प्रोसेसरों के लिए, अगर पता न हो कि आपका कौन-सा है |
| <img alt="कोई भी Linux" src="https://img.shields.io/badge/%E0%A4%95%E0%A5%8B%E0%A4%88%20%E0%A4%AD%E0%A5%80%20Linux-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="SETUP" src="https://img.shields.io/badge/SETUP-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64-setup.run` | `sh PiStreamTerminal-*-setup.run` |
| <img alt="कोई भी Linux" src="https://img.shields.io/badge/%E0%A4%95%E0%A5%8B%E0%A4%88%20%E0%A4%AD%E0%A5%80%20Linux-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="AppImage" src="https://img.shields.io/badge/AppImage-2A6E9E?style=for-the-badge&amp;logo=linux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.AppImage` | `chmod +x PiStreamTerminal-*.AppImage`, फिर खोलें |
| <img alt="Ubuntu" src="https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&amp;logo=ubuntu&amp;logoColor=white"> <img alt="Debian" src="https://img.shields.io/badge/Debian-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="DEB" src="https://img.shields.io/badge/DEB-A81D33?style=for-the-badge&amp;logo=debian&amp;logoColor=white"></a><br>`pistreamterminal_…_amd64.deb` | `sudo apt install ./pistreamterminal_*.deb` |
| <img alt="Fedora" src="https://img.shields.io/badge/Fedora-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="RPM" src="https://img.shields.io/badge/RPM-51A2DA?style=for-the-badge&amp;logo=fedora&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.rpm` | `sudo dnf install ./PiStreamTerminal-*.rpm` |
| <img alt="Arch Linux" src="https://img.shields.io/badge/Arch%20Linux-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="PKG" src="https://img.shields.io/badge/PKG-1793D1?style=for-the-badge&amp;logo=archlinux&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.pkg.tar.zst` | `sudo pacman -U PiStreamTerminal-*.pkg.tar.zst` |
| <img alt="कोई भी Linux" src="https://img.shields.io/badge/%E0%A4%95%E0%A5%8B%E0%A4%88%20%E0%A4%AD%E0%A5%80%20Linux-55685C?style=for-the-badge&amp;logo=linux&amp;logoColor=white"> | <a href="https://github.com/d9911/PiStream/releases/latest"><img alt="TAR.GZ" src="https://img.shields.io/badge/TAR.GZ-55685C?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"></a><br>`PiStreamTerminal-…-linux-x86_64.tar.gz` | खोलकर `PiStreamTerminal` चलाएँ |

🦾 ARM64 वाले Linux के लिए भी यही छह फ़ाइलें हैं: नाम में `x86_64` या `amd64` की जगह `aarch64` या `arm64`। Linux फ़ाइलों को glibc 2.35 या नया चाहिए, जैसे Ubuntu 22.04 में।

<details>
<summary><b>🛟 पहली बार: चेतावनियाँ, शर्तें और चेकसम</b></summary>

फ़ाइलों पर सशुल्क हस्ताक्षर नहीं है, इसलिए सिस्टम अज्ञात डेवलपर की चेतावनी देता है।

- 🪟 **Windows:** SmartScreen विंडो में **More info**, फिर **Run anyway** चुनें
- 🍎 **macOS:** **System Settings → Privacy & Security → Open Anyway**
- 🐧 **FUSE के बिना AppImage:** `--appimage-extract-and-run` जोड़ें। कंसोल संस्करण `--cli` से शुरू होता है

पहली गणना से पहले प्रोग्राम [शर्तें और दायित्व से इनकार](../app/assets/terms/hi.txt) स्वीकार करने को कहता है; Windows पर यह इंस्टॉलर पूछता है।

`SHA256SUMS.txt` से फ़ाइल जाँची जा सकती है।

<img src="screenshots/terms.png" width="600" alt="पहली बार: चेतावनियाँ, शर्तें और चेकसम">

</details>

🔄 **अपडेट:** एक बार इंस्टॉल करें, फिर प्रोग्राम से ही अपडेट करें: **⚙️ सेटिंग्स → अपडेट → अपडेट जाँचें**। यह GitHub पर नया संस्करण ढूँढता है, फ़ाइल डाउनलोड करता है और SHA-256 मिलाता है।

| आपकी प्रति | आगे क्या होगा |
| --- | --- |
| 🪟 Windows पर इंस्टॉल की हुई | प्रोग्राम बंद होगा, अपडेट होगा और फिर खुलेगा |
| 🐧 AppImage, SETUP | फ़ाइल बदल जाएगी और प्रोग्राम फिर खुलेगा |
| 🍎 macOS | डिस्क इमेज खुलेगी, प्रोग्राम को Applications में खींचें |
| 🐧 DEB, RPM, Arch, TAR.GZ | प्रोग्राम आपके पैकेज के लिए कमांड दिखाएगा |

🔕 **शुरू में कोई अनुरोध नहीं।** यहीं अपने-आप जाँच चालू की जा सकती है: हर बार शुरू होने पर, दिन में एक बार या हफ़्ते में एक बार। यह GitHub से केवल नवीनतम संस्करण की संख्या पूछती है। डाउनलोड आपके क्लिक से शुरू होता है।

## 🧠 गणना कैसे होती है

```mermaid
flowchart LR
  A["अंक और एल्गोरिदम"] --> B["अतिरिक्त अंकों वाली GMP और MPFR संख्याएँ"] --> C["श्रेणी का योग"] --> D["पूर्णांकन"] --> E["स्क्रीन, क्लिपबोर्ड या फ़ाइल में π"]
  C -. "Esc" .-> F["गणना रुकती है"]
  classDef start fill:#ff385c,stroke:#7a0522,color:#ffffff
  classDef step fill:#ffe1e7,stroke:#e00b41,color:#3a0a16
  classDef done fill:#8e2de2,stroke:#4a1180,color:#ffffff
  class A start
  class B,C,D,F step
  class E done
```

**चुडनोव्स्की श्रेणी** हर पद के साथ लगभग 14 अंक जोड़ती है। *बाइनरी स्प्लिटिंग* वही योग पूर्णांकों के पेड़ के रूप में निकालती है; सीधा तरीका पदों को एक-एक करके जोड़ता है। पेड़ के हिस्से कई कोर पर एक साथ निकाले जाते हैं।

$$\frac{1}{\pi}=12\sum_{k=0}^{\infty}\frac{(-1)^k\,(6k)!\,(13591409+545140134k)}{(3k)!\,(k!)^3\,640320^{3k+3/2}}$$

**गाउस–लजांद्र (AGM)** $a_0=1,\ b_0=\tfrac{1}{\sqrt2},\ t_0=\tfrac14,\ p_0=1$ से शुरू होता है और हर कदम पर सही अंक लगभग दोगुने कर देता है। कंसोल संस्करण में इसका नाम “Borwein” है।

$$\pi\approx\frac{(a_n+b_n)^2}{4t_n}$$

**मैचिन के सूत्र** (1706) को केवल दो आर्कटैन्जेंट चाहिए।

$$\frac{\pi}{4}=4\arctan\frac{1}{5}-\arctan\frac{1}{239}$$

## ⚡ गति

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#e00b41"}}}}%%
xychart-beta horizontal
  title "10,000 अंक, मिलीसेकंड: कम बेहतर है"
  x-axis ["चुडनोव्स्की, बाइनरी स्प्लिटिंग", "गाउस–लजांद्र, AGM", "चुडनोव्स्की, सीधा योग", "मैचिन"]
  y-axis "मिलीसेकंड" 0 --> 400
  bar [0.9, 1.9, 69, 344]
```

| एल्गोरिदम | 1,000 | 10,000 | 100,000 | 1,000,000 | 10,000,000 |
| --- | ---: | ---: | ---: | ---: | ---: |
| चुडनोव्स्की, बाइनरी स्प्लिटिंग | 0.0001 | 0.0009 | 0.014 | 0.26 | 4.89 |
| गाउस–लजांद्र, AGM | 0.0001 | 0.0019 | 0.057 | 1.10 | — |
| चुडनोव्स्की, सीधा योग | 0.0003 | 0.069 | — | — | — |
| मैचिन | 0.0013 | 0.34 | 77.4 | — | — |

सेकंड, 31 दिसंबर 2026 की तीन बार की माध्यिका: ARM Cortex-A78 के दो कोर वाली क्लाउड मशीन, Linux, Rust 1.100, release बिल्ड। डैश का मतलब है कि माप नहीं हुई। आपके कंप्यूटर पर समय अलग होगा।

## 🚀 सोर्स कोड से चलाएँ

Windows पर `command\Start.cmd` पर डबल-क्लिक करें। macOS और Linux पर:

```bash
git clone https://github.com/d9911/PiStream.git
cd PiStream
sh command/Start.command
```

पहली बार GMP और प्रोग्राम बनते हैं, इसमें कुछ मिनट लगते हैं। [Rust](https://rustup.rs) 1.94 या नया, C के टूल और पैकेज बनाने के लिए Python 3.11 या नया चाहिए। कमांड ये टूल ख़ुद ढूँढते हैं और न होने पर इंस्टॉल करने को पूछते हैं; हर सिस्टम की जानकारी [बिल्ड नोट्स](INSTALLERS.md) (रूसी में) में है।

| [command](../command) की फ़ाइल | क्या करती है |
| --- | --- |
| ▶️ `Start` | प्रोग्राम खोलती है; पहली बार उसे बनाती है |
| 🖥️ `Console` | टर्मिनल वाला संस्करण; परिणाम `build` में जाते हैं |
| 🧰 `Setup` | बिल्ड के टूल ढूँढती है और न होने पर इंस्टॉल करने को पूछती है |
| 📦 `Build` | ज़रूरत हो तो कंप्यूटर तैयार करती है और सभी सिस्टम की फ़ाइलें `build` में बनाती है; Mac केवल अपनी फ़ाइलें बनाता है |
| ✅ `Check` | फ़ॉर्मेटिंग, Clippy और टेस्ट |
| ☁️ `Download` | GitHub का इंतज़ार करती है और सभी सिस्टम की फ़ाइलें `build` में रखती है |
| 🏷️ `Release` | नया संस्करण लिखती है और Git के कमांड दिखाती है |

हर कमांड Windows के लिए `.cmd` और macOS व Linux के लिए `.command` फ़ाइल है। छोटे कदम `make -C command help` दिखाता है।

## 🗂️ कहाँ क्या है

| | फ़ोल्डर | अंदर क्या है |
| :---: | --- | --- |
| 🦀 | [app](../app) | Rust प्रोजेक्ट: `Cargo.toml`, कोड, टेस्ट, माप, आइकन, फ़ॉन्ट, शर्तें |
| 🪟 | [app/src/desktop](../app/src/desktop) | विंडो, π में खोज, चित्र, थीम, इतिहास, अपडेट |
| 🌍 | [app/src/desktop/language](../app/src/desktop/language) | विंडो के अनुवाद, हर भाषा की एक फ़ाइल |
| 🧮 | [app/src/calculation.rs](../app/src/calculation.rs) | चारों एल्गोरिदम; गणना रद्द की जा सकती है |
| ⌨️ | [command](../command) | हाथ से चलाई जाने वाली हर चीज़ |
| 📦 | [tools/builder](../tools/builder) | Windows, macOS और Linux के पैकेज |
| 🚀 | [tools](../tools) | बिल्ड स्क्रिप्ट, संस्करण, इंस्टॉलर की सेटिंग्स, पैकेजों के टेस्ट |
| 📚 | [docs](../docs) | अनुवाद, संस्करणों का इतिहास, चित्र, संरचना के नोट्स |
| 🤖 | [.github/workflows](../.github/workflows) | जाँच और रिलीज़ |

तैयार फ़ाइलें `build` में आती हैं, यह फ़ोल्डर Git में नहीं रखा जाता। कंसोल संस्करण की बनावट हेक्सागोनल है: `app/src` में `domain`, `ports` और `adapters`; विवरण [नोट्स](architecture/HEXAGONAL_ARCHITECTURE.md) (रूसी में) में है।

## 🧩 तकनीकें

| तकनीक | यहाँ क्या करती है | कहाँ |
| --- | --- | --- |
| <img alt="Rust 1.94+" src="https://img.shields.io/badge/Rust%201.94%2B-000000?style=for-the-badge&amp;logo=rust&amp;logoColor=white"> | पूरा प्रोग्राम, बिना रनटाइम की एक फ़ाइल | [app/src](../app/src) |
| <img alt="egui" src="https://img.shields.io/badge/egui-E00B41?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMyA0aDE4djE2SDN6TTMgOWgxOE02IDYuNTAwaC4xMDAiLz48L3N2Zz4%3D&amp;logoColor=white"> | विंडो, जिसे प्रोग्राम ख़ुद OpenGL से बनाता है | [app/src/desktop](../app/src/desktop) |
| <img alt="GMP" src="https://img.shields.io/badge/GMP-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> | कितनी भी लंबी पूर्णांक संख्याएँ | [app/src/calculation.rs](../app/src/calculation.rs) |
| <img alt="MPFR" src="https://img.shields.io/badge/MPFR-7A2E8F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA4bDQtM3YxNE0xMyAxOXYtOU0xMyAxM2MwLTQgNy00IDcgMHY2Ii8%2BPC9zdmc%2B&amp;logoColor=white"> | किसी भी सटीकता की संख्याएँ और वह π जिससे टेस्ट 1,000 अंकों तक मिलान करते हैं | [app/tests](../app/tests) |
| <img alt="Tokio" src="https://img.shields.io/badge/Tokio-2B5B84?style=for-the-badge&amp;logo=tokio&amp;logoColor=white"> | कंसोल संस्करण चलाती है | [app/src/ports](../app/src/ports) |
| <img alt="ureq + rustls" src="https://img.shields.io/badge/ureq%20%2B%20rustls-0B6B3F?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48Y2lyY2xlIGN4PSI4IiBjeT0iMTUiIHI9IjQiLz48cGF0aCBkPSJNMTEgMTJsOS05TTE2IDdsMyAzIi8%2BPC9zdmc%2B&amp;logoColor=white"> | HTTPS से GitHub पर नए संस्करण के बारे में पूछती है | [app/src/desktop/update.rs](../app/src/desktop/update.rs) |
| <img alt="SHA-256" src="https://img.shields.io/badge/SHA--256-4B5563?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDN2NmMwIDUtNCA4LTggOS00LTEtOC00LTgtOVY2ek04LjUwMCAxMmwyLjUwMCAyLjUwMCA0LjUwMC01Ii8%2BPC9zdmc%2B&amp;logoColor=white"> | डाउनलोड की गई फ़ाइल का चेकसम से मिलान | [app/src/desktop/update.rs](../app/src/desktop/update.rs) |
| <img alt="Noto fonts" src="https://img.shields.io/badge/Noto%20fonts-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white"> | चीनी, जापानी, कोरियाई और हिन्दी अक्षर, केवल वे जो विंडो में आते हैं | [app/assets/fonts](../app/assets/fonts) |
| <img alt="Python 3.11+" src="https://img.shields.io/badge/Python%203.11%2B-3776AB?style=for-the-badge&amp;logo=python&amp;logoColor=white"> | सभी सिस्टम के पैकेज बनाती और जाँचती है | [tools/builder](../tools/builder) |
| <img alt="Inno Setup" src="https://img.shields.io/badge/Inno%20Setup-264B99?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgM2w4IDR2MTBsLTggNC04LTRWN3pNNCA3bDggNCA4LTRNMTIgMTF2MTAiLz48L3N2Zz4%3D&amp;logoColor=white"> | Windows इंस्टॉलर | [tools/packaging/installer.iss](../tools/packaging/installer.iss) |
| <img alt="Zig" src="https://img.shields.io/badge/Zig-B8720A?style=for-the-badge&amp;logo=zig&amp;logoColor=white"> | दूसरे सिस्टम और प्रोसेसर के लिए C कंपाइलर और लिंकर | [tools/builder/cross.py](../tools/builder/cross.py) |
| <img alt="GitHub Actions" src="https://img.shields.io/badge/GitHub%20Actions-1F6FD1?style=for-the-badge&amp;logo=githubactions&amp;logoColor=white"> | हर push जाँचती है और रिलीज़ बनाती है | [.github/workflows](../.github/workflows) |

## 🏗️ नया संस्करण कैसे आता है

`master` ब्रांच की `app/Cargo.toml` में नया संस्करण लिखना काफ़ी है। बाकी GitHub Actions करता है और एक ही संस्करण दो बार जारी नहीं करता। एक भी फ़ाइल विफल हो तो कुछ प्रकाशित नहीं होता।

```mermaid
flowchart LR
  A["master में नया संस्करण"] --> L["🐧 Linux x64, ARM64"] --> LT["इंस्टॉल, विंडो, गणना"]
  A --> M["🍎 macOS arm64, Intel"] --> U["दोनों के लिए एक प्रोग्राम"]
  A --> W["🪟 Windows x64, ARM64, x86"] --> WT["इंस्टॉल, गणना, अपडेट, हटाना"]
  LT --> S["चेकसम और अपडेट की सूची"]
  U --> S
  WT --> S
  S --> R["GitHub रिलीज़: 30 फ़ाइलें"] --> N["प्रोग्राम में अपडेट"]
  classDef start fill:#ff385c,stroke:#7a0522,color:#ffffff
  classDef done fill:#8e2de2,stroke:#4a1180,color:#ffffff
  class A start
  class R,N done
```

## 💡 जानने योग्य बातें

- 🥧 विंडो एक करोड़ अंकों तक गणना करती है। मैचिन का सूत्र और चुडनोव्स्की का सीधा योग लंबी संख्याओं पर धीमे हैं, ऊपर की तालिका देखें।
- 🧾 चारों एल्गोरिदम 1, 5, 10, 50, 100 और 1,000 अंकों पर MPFR के π से मिलाए जाते हैं।
- 🦾 Windows की कौन-सी फ़ाइल लें: लगभग हर कंप्यूटर के लिए `x86_64`, Snapdragon के लिए `arm64`, और `x86` केवल पुराने 32-बिट Windows 10 के लिए।
- 💾 इतिहास में पिछली 10 गणनाएँ टेक्स्ट फ़ाइलों के रूप में रहती हैं। “फ़ोल्डर खोलें” बटन उन्हें दिखाता है।
- 🌍 अनुवाद में ग़लती मिली? पाठ [app/src/desktop/language](../app/src/desktop/language) में हैं।

## 👤 लेखक और लाइसेंस

Denis Gutsuliak · [d9911.org](https://d9911.org/) · 2025–2026

लाइसेंस: [GNU GPL v3](../LICENSE)। GMP और MPFR [gmp-mpfr-sys](https://crates.io/crates/gmp-mpfr-sys) के ज़रिए आते हैं और उनके अपने लाइसेंस हैं; पैकेजों में लाइब्रेरियों के लाइसेंस शामिल हैं। Noto फ़ॉन्ट: [SIL OFL 1.1](../app/assets/fonts/OFL.txt)।

कोई समस्या या सुझाव? [यहाँ लिखें](https://github.com/d9911/PiStream/issues/new)।

<img alt="GNU GPL v3" src="https://img.shields.io/badge/GNU%20GPL%20v3-A42E2B?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="GMP + MPFR: LGPL v3" src="https://img.shields.io/badge/GMP%20%2B%20MPFR%3A%20LGPL%20v3-4B5563?style=for-the-badge&amp;logo=gnu&amp;logoColor=white"> <img alt="Noto: SIL OFL 1.1" src="https://img.shields.io/badge/Noto%3A%20SIL%20OFL%201.1-5B4B00?style=for-the-badge&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNNCA2aDEwTTkgM3YzTTEyIDZjLTEgNC00IDctOCA4TTcgOWMxIDIgMyA0IDYgNU0xMiAyMWw0LTEwIDQgMTBNMTMuNTAwIDE4aDUiLz48L3N2Zz4%3D&amp;logoColor=white">
