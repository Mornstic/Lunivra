"""Check public documentation and the source-distribution boundary; no dependencies."""
from __future__ import annotations

import html
import re
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parent.parent
ROOT_FILES = {
    '.editorconfig', '.gitattributes', '.gitignore', 'README.md', 'README.en.md',
    'LICENSE', 'THIRD_PARTY_NOTICES.md', 'CONTRIBUTING.md', 'SECURITY.md',
    'CHANGELOG.md', 'deploy.ps1',
}
SOURCE_DIRS = ('.github', 'dist', 'docs', 'tools', 'src-tauri/src', 'src-tauri/icons', 'src-tauri/capabilities', 'src-tauri/gen/schemas')
RUST_FILES = ('src-tauri/Cargo.toml', 'src-tauri/Cargo.lock', 'src-tauri/build.rs', 'src-tauri/tauri.conf.json')
TEXT_SUFFIXES = {'.md', '.py', '.rs', '.toml', '.json', '.html', '.css', '.js', '.yml', '.yaml', '.svg', '.ps1', '.txt'}


def public_files() -> list[Path]:
    files = {ROOT / name for name in ROOT_FILES | set(RUST_FILES)}
    for directory in SOURCE_DIRS:
        files.update(p for p in (ROOT / directory).rglob('*') if p.is_file())
    return sorted(p for p in files if '__pycache__' not in p.parts and p.suffix != '.pyc' and p.name not in {'__mock.js', '__preview.html'})


def check() -> list[Path]:
    files = public_files()
    errors = []
    private_path = re.compile(r'\b[A-Za-z]:[\\/](?:Users|BennieZhong)[\\/]', re.I)
    secret = re.compile(r'-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----|ghp_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,}|AKIA[A-Z0-9]{16}')
    for p in files:
        rel = p.relative_to(ROOT).as_posix()
        if not p.is_file():
            errors.append(f'Missing source file: {rel}')
            continue
        if p.is_symlink() or not p.resolve().is_relative_to(ROOT):
            errors.append(f'Unreviewed link: {rel}')
            continue
        if p.suffix.lower() not in TEXT_SUFFIXES and p.name not in ROOT_FILES:
            continue
        try:
            text = p.read_text(encoding='utf-8')
        except UnicodeError:
            errors.append(f'Non-UTF-8 text: {rel}')
            continue
        if private_path.search(text):
            errors.append(f'Private machine path: {rel}')
        if secret.search(text):
            errors.append(f'Potential credential: {rel}')
        if p.suffix != '.md':
            continue
        links = re.findall(r'!?\[[^\]]*\]\(<?([^\s)>]+)>?\)', text)
        links += re.findall(r'(?:href|src)=["\']([^"\']+)["\']', text)
        for link in links:
            parsed = urlsplit(html.unescape(link))
            if parsed.scheme or parsed.netloc or not parsed.path:
                continue
            target = (p.parent / unquote(parsed.path)).resolve()
            if not target.is_relative_to(ROOT) or not target.exists():
                errors.append(f'Broken local link in {rel}: {link}')
            elif target.is_file() and target not in files:
                errors.append(f'Link leaves source candidate in {rel}: {link}')
    for required in ('docs/images/brand.svg', 'docs/images/light.png', 'docs/images/dark.png', 'dist/assets/vendor/lucide-LICENSE.txt', 'dist/assets/vendor/liquid-glass-react-MIT.txt'):
        if ROOT / required not in files:
            errors.append(f'Missing public asset: {required}')
    if errors:
        raise SystemExit('\n'.join(errors))
    return files


if __name__ == '__main__':
    files = check()
    print(f'Public-source check passed: {len(files)} files; local documentation links and text scan passed.')
