"""Build a small variable Chinese UI font from an OFL Noto Sans SC source.

Usage: python tools/subset_ui_font.py /path/to/NotoSansSC-wght.ttf
Requires fonttools[woff]; this is asset generation, not an application runtime.
"""
import argparse
from pathlib import Path
from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    args = parser.parse_args()
    inputs = [*sorted((ROOT / "dist").glob("*.js")), ROOT / "dist/index.html", *sorted((ROOT / "src-tauri/src").glob("*.rs"))]
    text = ''.join(path.read_text(encoding="utf-8") for path in inputs)
    # Keep the actual UI's glyphs, punctuation and numerals. User-entered names
    # outside the subset use the normal platform font fallback.
    options = subset.Options()
    options.name_IDs = ["*"]
    options.layout_features = ["*"]
    font = TTFont(args.source)
    sub = subset.Subsetter(options=options)
    sub.populate(text=text)
    sub.subset(font)
    names = {1:"Lunivra UI SC", 4:"Lunivra UI SC", 6:"LunivraUISc", 16:"Lunivra UI SC"}
    for record in font["name"].names:
        if record.nameID in names:
            record.string = names[record.nameID].encode(record.getEncoding())
    font.flavor = "woff2"
    output = ROOT / "dist/assets/fonts/LunivraUI-SC.woff2"
    font.save(output)
    print(f"{output}: {output.stat().st_size:,} bytes, {len(font.getBestCmap())} codepoints")


if __name__ == "__main__":
    main()
