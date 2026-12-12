"""Rebuild the bundled Chinese face from Google Fonts (fonttools==4.69.1)."""
import hashlib
from io import BytesIO
from pathlib import Path
from urllib.request import urlopen
import sys

from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ("https://fonts.gstatic.com/l/font?"
          "kit=H4cyBXePl9DZ0Xe7gG9cyOj7uK2-n-D2rd4FY7RcrCWu&skey=37fe335b8fd815cc&v=v36")
SHA256 = "ced21c4c65c4a32147d257ec7eaeeba5197d6b04df55c4cbe450a2d02b431fdc"

data = Path(sys.argv[1]).read_bytes() if len(sys.argv) > 1 else urlopen(SOURCE).read()
if data[:4] != b"\x00\x01\x00\x00":  # unwrap an uncompressed EOT
    data = data[-int.from_bytes(data[4:8], "little"):]
if hashlib.sha256(data).hexdigest() != SHA256:
    raise ValueError("Expected Noto Serif SC SemiBold 2.003")
font = TTFont(BytesIO(data), recalcTimestamp=False)
# GB 2312, kana, punctuation and every character used by the app itself.
letters = "".join(p.read_text() for p in (ROOT / "src").glob("*.rs"))
letters += "".join(chr(i) for i in range(0x10000) if
                   i < 0x300 or 0x2000 <= i < 0x3100 or 0xff00 <= i < 0xfff0 or
                   chr(i).encode("gb2312", "ignore"))
opt = subset.Options()
opt.layout_features = []
opt.hinting = False
opt.name_IDs = ["*"]
opt.drop_tables += ["BASE", "STAT", "vhea", "vmtx", "GSUB", "GPOS", "GDEF"]
job = subset.Subsetter(options=opt)
job.populate(text=letters)
job.subset(font)
for record in font["name"].names:
    name = {1: "Palinode SC", 3: "PalinodeSC:1.0", 4: "Palinode SC",
            6: "PalinodeSC", 16: "Palinode SC"}.get(record.nameID)
    if name:
        record.string = name.encode(record.getEncoding())
font.save(ROOT / "assets" / "PalinodeSC.ttf")
