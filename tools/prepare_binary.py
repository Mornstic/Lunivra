"""Prepare a new portable Windows candidate with notices and per-file hashes."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output-dir', required=True, type=Path)
    parser.add_argument('--exe', type=Path, default=ROOT / 'src-tauri/target/release/openrgb-studio.exe')
    parser.add_argument('--offline', action='store_true')
    args = parser.parse_args()
    destination = args.output_dir.resolve()
    if destination.exists():
        raise SystemExit('Choose a new output directory; existing artifacts are never overwritten.')
    executable = args.exe.resolve()
    if not executable.is_file() or executable.read_bytes()[:2] != b'MZ':
        raise SystemExit('A built Windows executable is required.')
    destination.mkdir(parents=True)
    shutil.copy2(executable, destination / 'Lunivra.exe')
    for name in ('LICENSE', 'THIRD_PARTY_NOTICES.md', 'docs/BINARY-USAGE.md', 'docs/COLOR.md', 'docs/STARTUP.md', 'docs/SERVICE.md', 'docs/FAQ.md', 'docs/FAQ.en.md', 'docs/RELEASE_NOTES.md'):
        shutil.copy2(ROOT / name, destination / Path(name).name)
    for folder, patterns in (('fonts', ('OFL-*.txt',)), ('vendor', ('*LICENSE*', '*MIT*'))):
        target = destination / 'dist/assets' / folder
        target.mkdir(parents=True)
        for pattern in patterns:
            matches = sorted((ROOT / 'dist/assets' / folder).glob(pattern))
            if not matches:
                raise SystemExit(f'Missing asset notice: {folder}/{pattern}')
            for source in matches:
                shutil.copy2(source, target / source.name)
    command = [sys.executable, '-X', 'utf8', str(ROOT / 'tools/export_dependency_licenses.py'),
               '--notices-dir', str(destination / 'third-party-licenses')]
    if args.offline:
        command.append('--offline')
    collected = subprocess.run(command, cwd=ROOT, check=False, capture_output=True, text=True, encoding='utf-8')
    if collected.returncode:
        raise SystemExit('Dependency notice collection failed:\n' + collected.stdout + collected.stderr)
    dependency_manifest = json.loads(collected.stdout)
    (destination / 'dependency-licenses.json').write_text(
        json.dumps(dependency_manifest, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    config = json.loads((ROOT / 'src-tauri/tauri.conf.json').read_text(encoding='utf-8'))
    metadata = {'product': 'Lunivra', 'version': config['version'], 'platform': 'windows-x64',
                'distribution': 'unsigned-portable-beta', 'sdk_protocol': 6,
                'device_profiles': 'reference defaults; no private machine calibration included'}
    revision = os.environ.get('GITHUB_SHA', '')
    if re.fullmatch(r'[0-9a-fA-F]{40}', revision):
        metadata['source_commit'] = revision.lower()
    (destination / 'release.json').write_text(json.dumps(metadata, indent=2) + '\n', encoding='utf-8')
    lines = []
    for source in sorted(destination.rglob('*')):
        if source.is_file():
            lines.append(f'{hashlib.sha256(source.read_bytes()).hexdigest()}  {source.relative_to(destination).as_posix()}')
    (destination / 'SHA256SUMS.txt').write_text('\n'.join(lines) + '\n', encoding='utf-8')
    print(json.dumps({'version': config['version'], 'files': len(lines) + 1,
                      'dependency_packages': len(dependency_manifest['packages']),
                      'executable_sha256': hashlib.sha256((destination / 'Lunivra.exe').read_bytes()).hexdigest()}))


if __name__ == '__main__':
    main()
