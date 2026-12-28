"""Run an extracted Windows release without developer Qt paths or personal data."""
import hashlib, os, subprocess, tempfile, zipfile, sys
from pathlib import Path
root = Path(__file__).resolve().parents[1]
archive = Path(sys.argv[1]).resolve()
assert hashlib.sha256(archive.read_bytes()).hexdigest() == Path(str(archive)+'.sha256').read_text().split()[0]
with tempfile.TemporaryDirectory(dir=root/'.local') as temp:
    with zipfile.ZipFile(archive) as z:
        assert z.testzip() is None
        z.extractall(temp)
    exe, = Path(temp).glob('*/sentrix-app.exe')
    assert exe.read_bytes() == (root/'target/release/sentrix-app.exe').read_bytes()
    for backend in ('software', 'default'):
        env = {k:v for k,v in os.environ.items() if not k.upper().startswith(('QT','QML','SENTRIX_','QSG_'))}
        profile = Path(temp)/backend
        system = env['SystemRoot'] if 'SystemRoot' in env else env['SYSTEMROOT']
        env.update(PATH=os.pathsep.join([system+'\\System32',system]), SENTRIX_DATA_DIR=str(profile),
                   QT_FORCE_STDERR_LOGGING='1', QSG_INFO='1')
        if backend=='software':env['QT_QUICK_BACKEND']=backend
        p = subprocess.run([str(exe),'--smoke'],cwd=exe.parent,env=env,timeout=45,capture_output=True)
        log = p.stderr.decode('utf8','replace')
        (root/'.local'/('smoke-'+backend+'.log')).write_text(log,encoding='utf8')
        assert p.returncode == 0 and list(profile.glob('*.sqlite')), (p.returncode,log[-1500:])
        assert not any(s in log for s in ('qrc:/ui/', 'failed to load component','TypeError','ReferenceError')), log[-1500:]
        print(backend,'OK',exe.name)
