"""Independently verify all ten installers after downloading the build artifacts."""
import hashlib
from pathlib import Path
import sys

root = Path(sys.argv[1])
expected = {
    'test-pro-win': {'PowerSlidePro-0.1.21-win-x64.exe'},
    'test-pro-mac': {'PowerSlidePro-0.1.21-mac-arm64.dmg', 'PowerSlidePro-0.1.21-mac-x64.dmg'},
    'test-super-win': {'PowerSlideSuper-1.0.18-win-x64.exe'},
    'test-super-mac': {'PowerSlideSuper-1.0.18-mac-arm64.dmg', 'PowerSlideSuper-1.0.18-mac-x64.dmg'},
    'test-bible-win': {'BibleApp-0.1.1-win-x64.exe', 'BibleApp-0.1.1-win-x64.msi'},
    'test-bible-mac-arm64': {'BibleApp-0.1.1-mac-arm64.dmg'},
    'test-bible-mac-x64': {'BibleApp-0.1.1-mac-x64.dmg'},
}
assert {p.name for p in root.iterdir()} == set(expected), 'Unexpected or missing artifact directories'
count = 0
for artifact, names in expected.items():
    folder = root / artifact
    manifest = folder / 'SHA256SUMS.txt'
    entries = {}
    for line in manifest.read_text(encoding='utf-8').splitlines():
        digest, name = line.split(None, 1)
        name = name.strip()
        assert Path(name).name == name and name not in entries and name != manifest.name, name
        assert len(digest) == 64 and all(c in '0123456789abcdef' for c in digest), digest
        entries[name] = digest
    files = {p.name for p in folder.iterdir() if p.is_file() and p != manifest}
    assert files == set(entries), (artifact, 'manifest coverage mismatch')
    assert {n for n in files if Path(n).suffix.lower() in {'.exe', '.msi', '.dmg'}} == names, artifact
    for name, digest in sorted(entries.items()):
        p = folder / name
        assert not p.is_symlink() and p.stat().st_size > 0, name
        h = hashlib.sha256()
        with p.open('rb') as f:
            for block in iter(lambda: f.read(1024 * 1024), b''):
                h.update(block)
        assert h.hexdigest() == digest, (artifact, name, 'SHA-256 mismatch')
        print(f'VERIFIED {artifact}/{name} {p.stat().st_size} {digest}')
        if name in names:
            assert p.stat().st_size > 100000, name
            count += 1
assert count == 10, count
print(f'All {count} installers across {len(expected)} downloaded artifacts verified.')
