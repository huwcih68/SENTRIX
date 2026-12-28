"""Run the real debug GUI in an isolated workspace, with one input size at a time."""
from pathlib import Path
from uuid import uuid4
import os,sys,subprocess,ctypes

root=Path(__file__).resolve().parents[1]
os.chdir(root)
ctypes.windll.user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
dpi=ctypes.windll.user32.GetDpiForSystem()/96
for size in (10000,100000,500000,1000000):
    folder=root/'.local/bench-qt'/str(size)
    fixture=folder/'session.pcap'
    if not fixture.exists():
        subprocess.run([sys.executable,'scripts/qt-fixtures.py',str(folder),str(size)],check=True)
    shots=folder/'qt-stress'
    env=dict(os.environ,SENTRIX_DATA_DIR=str(folder/str(uuid4())),SENTRIX_SCREENSHOTS=str(shots),
        SENTRIX_QA_SIZE='1280x720',QT_SCALE_FACTOR=str(1/dpi),QT_FORCE_STDERR_LOGGING='1',
        SENTRIX_TEST_IMPORT=str(fixture))
    run=subprocess.run([str(root/'target/debug/sentrix-app.exe')],env=env,capture_output=True,timeout=420)
    log=run.stderr.decode('utf8','replace')
    print(log,flush=True)
    assert run.returncode==0 and f'viewport {size} p50' in log and 'snapshot true' in log
