"""Collect only expected installer artifacts; no network or publishing."""
import hashlib, pathlib, shutil, sys
product, target, source, output = sys.argv[1:]
src, out = pathlib.Path(source), pathlib.Path(output)
out.mkdir(parents=True, exist_ok=True)
if product in ('pro','super'):
    name, version = {'pro':('PowerSlidePro','0.1.21'),'super':('PowerSlideSuper','1.0.18')}[product]
    suffixes = ['win-x64.exe'] if target=='win' else ['mac-arm64.dmg','mac-x64.dmg']
    for suffix in suffixes:
        filename = f'{name}-{version}-{suffix}'
        p = src / filename
        assert p.is_file() and p.stat().st_size > 100000, f'Missing or invalid {p}'
        shutil.copy2(p, out / filename)
    if target=='win':
        # Generic updater metadata is for the eventual independent channel.
        metadata=src/'latest.yml'
        assert metadata.is_file(), 'Missing Windows update metadata'
        text=metadata.read_text(encoding='utf-8')
        assert f'version: {version}' in text and 'sha512:' in text
        shutil.copy2(metadata,out/metadata.name)
        for p in src.glob('*.blockmap'):
            shutil.copy2(p,out/p.name)
else:
    specs = [('exe','win-x64'),('msi','win-x64')] if target=='win' else [('dmg',target)]
    for ext, arch in specs:
        matches=list(src.rglob('*.'+ext))
        assert len(matches)==1, f'Expected one {ext}: {matches}'
        p=matches[0]
        assert p.stat().st_size>100000, f'Invalid installer {p}'
        shutil.copy2(p,out/f'BibleApp-0.1.1-{arch}.{ext}')
def sha256(p):
    h=hashlib.sha256()
    with p.open('rb') as f:
        for b in iter(lambda:f.read(1024*1024),b''):
            h.update(b)
    return h.hexdigest()
files=sorted(out.iterdir())
(out/'SHA256SUMS.txt').write_text(''.join(f'{sha256(p)}  {p.name}\n' for p in files),encoding='utf-8')
print('Collected', ', '.join(p.name for p in files))
