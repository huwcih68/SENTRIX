"""Read synthetic files with TShark. No live interface or name resolution."""
import json, shutil, subprocess, hashlib
from pathlib import Path
from collections import Counter
root=Path(__file__).resolve().parents[1]/"test_example"
tshark=shutil.which("tshark") or r"C:\Program Files\Wireshark\tshark.exe"
report=[]
for item in json.loads((root/"manifest.json").read_text(encoding="utf-8"))["files"]:
    path=root/item["file"]
    assert hashlib.sha256(path.read_bytes()).hexdigest()==item["sha256"],path
    x=item["expected"]
    if "packets" not in x:continue
    cmd=[tshark,"-n","-r",str(path),"-o","tcp.check_checksum:TRUE","-o","ip.check_checksum:TRUE","-o","udp.check_checksum:TRUE","-T","fields"]
    for field in ("frame.number","frame.interface_id","frame.protocols","ip.checksum.status","tcp.checksum.status","udp.checksum.status","tcp.analysis.lost_segment","tcp.analysis.retransmission","tcp.stream","udp.stream"):
        cmd+=["-e",field]
    rows=subprocess.check_output(cmd,text=True).splitlines()
    assert len(rows)==x["packets"],path
    interfaces=set()
    stats=Counter()
    for row in rows:
        no,iface,stack,ip,tcp,udp,lost,retry,ts,us=row.split("\t")
        interfaces.add(iface)
        assert "_ws.malformed" not in stack and "0" not in (ip,tcp,udp) and not lost and not retry,(path,row)
        stats[next((p for p in ["dns","tls","http","arp","icmp","tcp","udp","wlan"] if p in stack.split(":")),"other")]+=1
    assert len(interfaces)==x["interfaces"],path
    normalized={("802.11" if p=="wlan" else p.upper()):v for p,v in stats.items()}
    assert normalized==x["protocols"],(path,normalized,x["protocols"])
    report.append(dict(file=item["file"],packets=len(rows),interfaces=len(interfaces),protocols=normalized))
    print(path.name,len(rows),dict(stats))
(root/"generated_reports/tshark.json").write_text(json.dumps(report,indent=2),encoding="utf-8")
