"""Export Cargo's declared dependency licenses for release review.

This is a metadata inventory, not a determination of distribution obligations.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--offline", action="store_true", help="use only locally cached dependencies")
    parser.add_argument("--notices-dir", type=Path, help="copy upstream license/notice files to a new directory")
    args = parser.parse_args()
    command = [
        "cargo", "metadata", "--locked", "--format-version", "1",
        "--filter-platform", "x86_64-pc-windows-msvc",
        "--manifest-path", str(ROOT / "src-tauri" / "Cargo.toml"),
    ]
    if args.offline:
        command.append("--offline")
    result = subprocess.run(command, check=False, capture_output=True, text=True, encoding='utf-8')
    if result.returncode:
        raise SystemExit('Cargo metadata failed:\n' + result.stderr)
    metadata = json.loads(result.stdout)
    notices = []
    if args.notices_dir:
        supplements = json.loads((ROOT / 'tools/license_supplements.json').read_text(encoding='utf-8'))
        destination = args.notices_dir.resolve()
        if destination.exists() and any(destination.iterdir()):
            raise SystemExit('The notices directory must be new or empty.')
        destination.mkdir(parents=True, exist_ok=True)
        for item in metadata['packages']:
            if item['name'] == 'openrgb-studio':
                continue
            folder = Path(item['manifest_path']).parent
            candidates = {p for p in folder.iterdir() if p.is_file() and p.name.lower().startswith(('license', 'licence', 'copying', 'notice', 'unlicense'))}
            if item.get('license_file'):
                candidates.add(folder / item['license_file'])
            for sub in ('licenses', 'license', 'licences'):
                if (folder / sub).is_dir():
                    candidates.update(p for p in (folder / sub).rglob('*') if p.is_file())
            copied = []
            supplement = supplements.get(f'{item["name"]}@{item["version"]}')
            if not candidates and supplement:
                source = ROOT / supplement['file']
                if supplement['license'] != item.get('license') or hashlib.sha256(source.read_bytes()).hexdigest() != supplement['sha256']:
                    raise SystemExit(f'License supplement mismatch for {item["name"]}')
                relative = Path(f'{item["name"]}-{item["version"]}') / source.name
                target = destination / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(source, target)
                copied.append(relative.as_posix())
            for source in sorted(candidates):
                if source.is_symlink() or not source.resolve().is_relative_to(folder.resolve()):
                    raise SystemExit(f'Unreviewed license path for {item["name"]}')
                relative = Path(f'{item["name"]}-{item["version"]}') / source.relative_to(folder)
                target = destination / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(source, target)
                copied.append(relative.as_posix())
            notices.append({'name': item['name'], 'version': item['version'], 'license': item.get('license'),
                            'source_url': f'https://crates.io/api/v1/crates/{item["name"]}/{item["version"]}/download' if str(item.get('source', '')).startswith('registry+') else item.get('repository'),
                            'license_text_source': supplement['source_url'] if supplement and not candidates else 'published crate package',
                            'files': copied})
        (destination / 'INDEX.json').write_text(json.dumps({'target': 'x86_64-pc-windows-msvc', 'packages': notices}, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
        missing = [f'{x["name"]}-{x["version"]}' for x in notices if not x['files'] or not x['license']]
        if missing:
            raise SystemExit('Review packages without license text/declaration: ' + ', '.join(missing))
    packages = [
        {"name": item["name"], "version": item["version"],
         "license": item.get("license"), "repository": item.get("repository")}
        for item in metadata["packages"] if item["name"] != "openrgb-studio"
    ]
    packages.sort(key=lambda item: (item["name"], item["version"]))
    print(json.dumps({"target": "x86_64-pc-windows-msvc", "packages": packages}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
