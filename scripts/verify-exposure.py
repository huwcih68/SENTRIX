"""Exercise the debug Qt window and the real desktop actor in a disposable data directory."""
import os, sys, subprocess, uuid
from pathlib import Path
root=Path(__file__).resolve().parents[1]
base=root/"test_example"
for theme in sys.argv[1:] or ["dark","light"]:
    db=base/".qa"/str(uuid.uuid4())
    db.mkdir(parents=True)
    for run in [theme,theme+"-restart"]:
        shots=base/"screenshots"/("exposure-qa-"+run)
        env=dict(os.environ,SENTRIX_SCREENSHOTS=str(shots),SENTRIX_QA_SIZE="1510x930",SENTRIX_DATA_DIR=str(db),SENTRIX_EXPOSURE_QA="1",QT_QUICK_BACKEND="software",QT_FORCE_STDERR_LOGGING="1")
        env.pop("SENTRIX_TEST_IMPORT",None)
        log=base/".qa"/(run+".log")
        with log.open("wb") as out:
            p=subprocess.run([root/"target/debug/sentrix-app.exe"],cwd=root,env=env,stdout=out,stderr=subprocess.STDOUT,timeout=100)
        text=log.read_text(encoding="utf-8",errors="replace")
        print(text[-2500:],flush=True)
        if p.returncode or "EXPOSURE_QA_DONE" not in text or "FAIL" in text:
            raise SystemExit("Qt QA failed: "+str(log))
