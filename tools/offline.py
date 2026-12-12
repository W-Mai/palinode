"""Reassemble a verified single-file copy from the exact GitHub Pages build."""
import base64
import gzip
import hashlib
import json
from pathlib import Path
import re
import sys


def assemble(site):
    html = (site / "index.html").read_text(encoding="utf-8")
    marker = re.search(r"const parts=(\[\[.*?\]\]);", html)
    empty = 'const encoded="";'
    if marker is None or html.count(empty) != 1:
        raise ValueError("Expected the Pages version of Palinode")
    payload = bytearray()
    for name, size in json.loads(marker.group(1)):
        if not re.fullmatch(r"payload/[a-f0-9]{20}\.bin", name):
            raise ValueError("Invalid chunk name")
        block = (site / name).read_bytes()
        digest = hashlib.sha256(block).hexdigest()[:20]
        if name != f"payload/{digest}.bin" or len(block) != size:
            raise ValueError(f"Bad app data in {name}")
        payload.extend(block)
    if not gzip.decompress(payload).startswith(b"\0asm\x01\0\0\0"):
        raise ValueError("Expected a WebAssembly module")
    html = html.replace(marker.group(0), "const parts=[];")
    return html.replace(empty, 'const encoded="' + base64.b64encode(payload).decode("ascii") + '";')


if __name__ == "__main__":
    source, output = map(Path, sys.argv[1:])
    output.write_bytes(assemble(source).encode("utf-8"))
