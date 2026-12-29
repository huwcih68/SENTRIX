"""Measure the release harness separately from compilation. Requires psutil."""
import json, subprocess, time, psutil
from pathlib import Path
root=Path(__file__).resolve().parents[1]
build=subprocess.run(["cargo","bench","--bench","exposure","--no-run","--message-format=json"],cwd=root,check=True,stdout=subprocess.PIPE,text=True)
exe=next(m["executable"] for m in map(json.loads,build.stdout.splitlines()) if m.get("target",{}).get("name")=="exposure" and m.get("executable"))
runs=[]
for _ in range(3):
    start=time.monotonic()
    p=subprocess.Popen([exe],cwd=root,stdout=subprocess.PIPE,text=True)
    proc=psutil.Process(p.pid)
    peak=cpu=0
    while p.poll() is None:
        try:
            mem=proc.memory_info()
            peak=max(peak,getattr(mem,"peak_wset",mem.rss))
            times=proc.cpu_times()
            cpu=times.user+times.system
        except psutil.NoSuchProcess:
            break
        time.sleep(.02)
    wall=time.monotonic()-start
    output=p.communicate()[0]
    assert p.returncode==0 and "EXPOSURE small" in output, output
    rows={}
    for line in output.splitlines():
        if not line.startswith("EXPOSURE "):continue
        _,name,*cells=line.split()
        rows[name]={k:float(v) for k,v in (c.split("=") for c in cells)}
    runs.append(dict(wall_s=wall,cpu_seconds=cpu,one_core_pct=cpu*100/wall,peak_mib=peak/1048576,measurements=rows))
    print(output,flush=True)
(root/"test_example/generated_reports/benchmark.json").write_text(json.dumps(runs,indent=2),encoding="utf-8")
