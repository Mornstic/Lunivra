"""Create a reviewable source ZIP with an explicit allowlist. Never commits or pushes."""
from __future__ import annotations

import argparse
import hashlib
import json
import zipfile
from pathlib import Path

from check_release import ROOT, check


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', required=True, type=Path, help='a new ZIP path; existing files are never overwritten')
    args = parser.parse_args()
    destination = args.output.resolve()
    manifest_path = destination.with_suffix('.manifest.json')
    if destination.exists() or manifest_path.exists():
        raise SystemExit('Choose a new output path; an archive or manifest already exists.')
    files = check()
    if destination in files:
        raise SystemExit('The archive must not be part of its own source candidate.')
    destination.parent.mkdir(parents=True, exist_ok=True)
    manifest = []
    with zipfile.ZipFile(destination, 'x', compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for source in files:
            relative = source.relative_to(ROOT).as_posix()
            content = source.read_bytes()
            info = zipfile.ZipInfo(relative, (2026, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o100644 << 16
            archive.writestr(info, content)
            manifest.append({'path': relative, 'bytes': len(content), 'sha256': hashlib.sha256(content).hexdigest()})
    with zipfile.ZipFile(destination) as archive:
        assert archive.testzip() is None
        assert len(archive.namelist()) == len(files)
    metadata = {'archive': destination.name, 'sha256': hashlib.sha256(destination.read_bytes()).hexdigest(), 'files': manifest}
    manifest_path.write_text(json.dumps(metadata, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print(json.dumps({'archive': str(destination), 'files': len(files), 'bytes': destination.stat().st_size, 'sha256': metadata['sha256']}, ensure_ascii=False))


if __name__ == '__main__':
    main()
