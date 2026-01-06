"""An installer for macOS (.pkg) with a greeting, the terms and first steps in 11 languages.

On a Mac the tools of Apple make it. Elsewhere it is written here: a xar archive with a list of
files (Bom), a compressed cpio archive (Payload) and two descriptions in XML.
"""

from __future__ import annotations

import gzip
import hashlib
import struct
import time
import zlib
from pathlib import Path
from xml.sax.saxutils import escape, quoteattr

from . import notice
from .common import CONFIG, NAME, VERSION

IDENTIFIER = CONFIG["identifier"]
FOLDER_MODE = 0o40755
# On which Macs the installer opens. Apple silicon also runs programs for Intel.
HOSTS = {
    "arm64": ["arm64"],
    "x86_64": ["x86_64", "arm64"],
    "universal": ["x86_64", "arm64"],
}
# macOS names Chinese by its script.
APPLE = {"zh": "zh-Hans"}


def resources() -> dict[str, str]:
    """Pages of the installer, one folder for every language."""
    pages = {}
    for language in notice.LANGUAGES:
        folder = f"{APPLE.get(language, language)}.lproj"
        pages[f"{folder}/welcome.txt"] = notice.part(language, "before")
        pages[f"{folder}/license.txt"] = notice.terms(language)
        pages[f"{folder}/conclusion.txt"] = notice.part(language, "after")
    return pages


def distribution(architectures: list[str], kilobytes: int) -> str:
    """What the installer asks and shows."""
    package = f'<pkg-ref id="{IDENTIFIER}"'
    return f"""<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
    <title>{NAME}</title>
    <welcome file="welcome.txt" mime-type="text/plain"/>
    <license file="license.txt" mime-type="text/plain"/>
    <conclusion file="conclusion.txt" mime-type="text/plain"/>
    <options customize="never" require-scripts="false" hostArchitectures="{",".join(architectures)}"/>
    <domains enable_anywhere="false" enable_currentUserHome="true" enable_localSystem="true"/>
    <volume-check><allowed-os-versions><os-version min="11.0"/></allowed-os-versions></volume-check>
    <choices-outline><line choice="default"><line choice="{IDENTIFIER}"/></line></choices-outline>
    <choice id="default"/>
    <choice id="{IDENTIFIER}" visible="false">{package}/></choice>
    {package} version="{VERSION}" onConclusion="none" installKBytes="{kilobytes}">#{NAME}.pkg</pkg-ref>
</installer-gui-script>
"""


def package_info(count: int, kilobytes: int) -> str:
    return f"""<?xml version="1.0" encoding="utf-8"?>
<pkg-info format-version="2" identifier="{IDENTIFIER}" version="{VERSION}" install-location="/Applications" auth="root" overwrite-permissions="true" relocatable="false">
    <payload numberOfFiles="{count}" installKBytes="{kilobytes}"/>
    <bundle path="./{NAME}.app" id="{IDENTIFIER}" CFBundleShortVersionString="{VERSION}" CFBundleVersion="{VERSION}"/>
    <bundle-version><bundle id="{IDENTIFIER}"/></bundle-version>
    <upgrade-bundle><bundle id="{IDENTIFIER}"/></upgrade-bundle>
    <update-bundle/>
    <atomic-update-bundle/>
    <strict-identifier><bundle id="{IDENTIFIER}"/></strict-identifier>
    <relocate/>
</pkg-info>
"""


def package(files: dict[str, tuple[bytes, int]], architectures: list[str]) -> bytes:
    """The installer for {path in the application: (content, mode)}."""
    entries = ordered({f"{NAME}.app/{name}": entry for name, entry in files.items()})
    kilobytes = sum(len(data) for _, data, _ in entries) // 1024
    inside = f"{NAME}.pkg"
    parts = {
        "Distribution": distribution(architectures, kilobytes).encode(),
        **{f"Resources/{name}": text.encode() for name, text in resources().items()},
        f"{inside}/Bom": bom(entries),
        f"{inside}/Payload": gzip.compress(cpio(entries), 9, mtime=0),
        f"{inside}/PackageInfo": package_info(len(entries), kilobytes).encode(),
    }
    return xar(parts)


Entry = tuple[str, bytes, int]


def ordered(files: dict[str, tuple[bytes, int]]) -> list[Entry]:
    """The root, then level by level; inside a folder by name, as the list of files needs it."""
    folders = {"."}
    for name in files:
        parts = name.split("/")
        folders.update("/".join(parts[:number]) for number in range(1, len(parts)))
    result: list[Entry] = []
    level = ["."]
    while level:
        deeper = []
        for name in level:
            if name in files:
                data, mode = files[name]
                result.append((name, data, 0o100000 | mode))
                continue
            result.append((name, b"", FOLDER_MODE))
            start = "" if name == "." else name + "/"
            inside = {
                path[len(start) :].split("/")[0]
                for path in (*files, *folders)
                if path != "." and path.startswith(start) and path != name
            }
            deeper += [start + child for child in sorted(inside)]
        level = deeper
    return result


def cpio(entries: list[Entry]) -> bytes:
    """The old portable format, the one that pkgbuild writes."""
    out = bytearray()
    now = int(time.time())
    for number, (name, data, mode) in enumerate([*entries, ("TRAILER!!!", b"", 0)], 1):
        path = name if name in (".", "TRAILER!!!") else "./" + name
        text = path.encode() + b"\0"
        links = 2 if mode == FOLDER_MODE else 1
        out += b"070707" + b"".join(
            b"%06o" % field for field in (0, number & 0o777777, mode, 0, 0, links, 0)
        )
        out += b"%011o%06o%011o" % (now, len(text), len(data)) + text + data
    return bytes(out)


def checksum_table() -> list[int]:
    table = []
    for index in range(256):
        value = index << 24
        for _ in range(8):
            value = (value << 1) ^ (0x04C11DB7 if value & 0x80000000 else 0)
        table.append(value & 0xFFFFFFFF)
    return table


TABLE = checksum_table()
MIRROR = bytes(int(f"{number:08b}"[::-1], 2) for number in range(256))


def cksum(data: bytes) -> int:
    """The checksum of the Unix program cksum. zlib counts the same polynomial with mirrored bits."""
    length = len(data)
    tail = length.to_bytes((length.bit_length() + 7) // 8, "little")
    mirrored = zlib.crc32((data + tail).translate(MIRROR), 0xFFFFFFFF) ^ 0xFFFFFFFF
    return int(f"{mirrored:032b}"[::-1], 2) ^ 0xFFFFFFFF


def bom(entries: list[Entry]) -> bytes:
    """The list of installed files with their rights, sizes and checksums."""
    blocks = [b""]
    variables = {}
    now = int(time.time())

    def add(data: bytes) -> int:
        blocks.append(data)
        return len(blocks) - 1

    def tree(child: int, size: int, count: int) -> int:
        return add(struct.pack(">4s4IB", b"tree", 1, child, size, count, 0))

    def leaf(
        pairs: list[tuple[int, int]], forward: int = 0, backward: int = 0
    ) -> bytes:
        head = struct.pack(">HHII", 1, len(pairs), forward, backward)
        return head + b"".join(struct.pack(">II", *pair) for pair in pairs)

    # One line about the whole set: the number of paths; sizes by processor are not given.
    variables["BomInfo"] = add(struct.pack(">3I4I", 1, len(entries) + 1, 1, 0, 0, 0, 0))
    numbers = {"": 0}
    pairs = []
    for number, (path, data, mode) in enumerate(entries, 1):
        numbers[path] = number
        parent, _, name = path.rpartition("/")
        over = 0 if path == "." else numbers[parent or "."]
        kind = 2 if mode == FOLDER_MODE else 1
        about = struct.pack(
            *(">BBHHIIIIBII", kind, 1, 3, mode, 0, 0, now, len(data), 1),
            *(cksum(data) if kind == 1 else 0, 0),
        )
        first = add(struct.pack(">II", number, add(about)))
        pairs.append((first, add(struct.pack(">I", over) + name.encode() + b"\0")))
    groups = [pairs[at : at + 256] for at in range(0, len(pairs), 256)]
    first_leaf = len(blocks)
    for index, group in enumerate(groups):
        forward = first_leaf + index + 1 if index + 1 < len(groups) else 0
        backward = first_leaf + index - 1 if index else 0
        add(leaf(group, forward, backward))
    top = first_leaf
    if len(groups) > 1:
        head = struct.pack(">HHII", 0, len(groups), 0, 0)
        links = (
            struct.pack(">II", first_leaf + i, g[-1][1]) for i, g in enumerate(groups)
        )
        top = add(head + b"".join(links))
    variables["Paths"] = tree(top, 4096, len(pairs))
    empty = add(leaf([]))
    variables["HLIndex"] = tree(empty, 4096, 0)
    variables["VIndex"] = add(struct.pack(">3IB", 1, tree(add(leaf([])), 128, 0), 0, 0))
    variables["Size64"] = tree(add(leaf([])), 128, 0)

    names = struct.pack(">I", len(variables)) + b"".join(
        struct.pack(">IB", block, len(name)) + name.encode()
        for name, block in variables.items()
    )
    start = 512
    body, places = bytearray(), bytearray(struct.pack(">I", len(blocks)))
    for block in blocks:
        places += struct.pack(">II", start + len(body) if block else 0, len(block))
        body += block + bytes(-len(block) % 4)
    # The list of free places is empty.
    places += struct.pack(">I", 0) + bytes(16)
    names_at = start + len(body)
    places_at = names_at + len(names)
    head = struct.pack(
        *(
            ">8s6I",
            b"BOMStore",
            1,
            len(blocks) - 1,
            places_at,
            len(places),
            names_at,
            len(names),
        )
    )
    return head.ljust(start, b"\0") + body + names + places


def xar(parts: dict[str, bytes]) -> bytes:
    """The archive around the parts. The checksum of its table lies at the start of the heap."""
    heap = bytearray(20)
    root: dict[str, object] = {}
    for path, data in parts.items():
        *folders, leaf = path.split("/")
        folder = root
        for part in folders:
            folder = folder.setdefault(part, {})  # type: ignore[assignment]
        folder[leaf] = data
    count = 0

    def describe(folder: dict[str, object], indent: str) -> str:
        nonlocal count
        lines = []
        for name, value in folder.items():
            count += 1
            lines.append(
                f"{indent}<file id={quoteattr(str(count))}><name>{escape(name)}</name>"
            )
            if isinstance(value, dict):
                lines.append(f"{indent}<type>directory</type><mode>0755</mode>")
                lines.append(describe(value, indent + " "))
            else:
                assert isinstance(value, bytes)
                digest = hashlib.sha1(value).hexdigest()
                lines.append(
                    f"{indent}<type>file</type><mode>0644</mode><data>"
                    f"<length>{len(value)}</length><offset>{len(heap)}</offset><size>{len(value)}</size>"
                    '<encoding style="application/octet-stream"/>'
                    f'<extracted-checksum style="sha1">{digest}</extracted-checksum>'
                    f'<archived-checksum style="sha1">{digest}</archived-checksum></data>'
                )
                heap.extend(value)
            lines.append(f"{indent}</file>")
        return "\n".join(lines)

    made = time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime())
    listing = describe(root, "  ")
    text = (
        '<?xml version="1.0" encoding="UTF-8"?>\n<xar>\n <toc>\n'
        f"  <creation-time>{made}</creation-time>\n"
        '  <checksum style="sha1"><offset>0</offset><size>20</size></checksum>\n'
        f"{listing}\n </toc>\n</xar>\n"
    ).encode()
    table = zlib.compress(text, 9)
    heap[:20] = hashlib.sha1(table).digest()
    head = struct.pack(">4sHHQQI", b"xar!", 28, 1, len(table), len(text), 1)
    return head + table + heap


def write_resources(folder: Path) -> None:
    """The same pages as files, for productbuild on a Mac."""
    for name, text in resources().items():
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, "utf-8")
