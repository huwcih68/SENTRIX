"""Isolated provider integration test with an in-process loopback SSE fixture."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from uuid import uuid4

root=Path(__file__).resolve().parents[1]
work=root/'.local'/('provider-qa-'+uuid4().hex)
print(work,flush=True)
shutil.copytree(root/'ui',work/'ui')
calls=[]

class Fixture(BaseHTTPRequestHandler):
    def do_GET(self):
        assert self.path.endswith('/models')
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b'{"data":[{"id":"fixture-one"},{"id":"fixture-two"}]}')

    def do_POST(self):
        assert self.path.endswith('/chat/completions')
        body=json.loads(self.rfile.read(int(self.headers['Content-Length'])))
        assert body['stream'] and 'tools' not in body
        calls.append((self.path.split('/')[1],body['model']))
        self.send_response(200)
        self.send_header('Content-Type','text/event-stream')
        self.end_headers()
        for part in ['**Phản hồi thử nghiệm cục bộ**\n\n','Dữ liệu mẫu chưa đủ để kết luận.']:
            entry=json.dumps({'choices':[{'delta':{'content':part}}]})
            self.wfile.write(('data: '+entry+'\n\n').encode())
            self.wfile.flush()
        self.wfile.write(b'data: {"usage":{"prompt_tokens":50,"completion_tokens":20}}\n\ndata: [DONE]\n\n')

server=ThreadingHTTPServer(('127.0.0.1',0),Fixture)
threading.Thread(target=server.serve_forever,daemon=True).start()
(work/'ui/QA.qml').write_text(r'''
import QtQuick
Item {
    property int step: 0
    property string url: "http://127.0.0.1:PORT/"
    function check(flag) {
        if(!flag) {
            console.log("FAILED",step,s.notice)
            timer.stop()
            Qt.quit()
        }
    }
    Timer {
        id: timer
        interval: 850
        repeat: true
        running: desk.ready
        onTriggered: {
            if (s.busy) return
            switch(step++){
            case 0:
                desk.go(12)
                s.provider="Ollama";s.endpoint=url+"first/v1";s.model_id="fixture-one"
                s.offline=false;s.live=true;s.billing="0 / 2 / 6"
                desk.act("models")
                break
            case 1:
                check(s.models.includes("fixture-two"))
                s.provider="Custom";s.endpoint=url+"second/v1";s.model_id="fixture-two"
                desk.act("settings")
                break
            case 2:
                desk.go(2)
                s.agent_config={provider:"Ollama",avatar:"activity",permissions:"Read-only"}
                s.custom_model="fixture-one";s.base_role="Network Analyst"
                desk.act("profile","Reviewer QA")
                break
            case 3:
                check(s.roles.includes("Reviewer QA"))
                s.role="Reviewer QA"
                desk.go(1)
                desk.act("send","Giải thích dữ liệu mẫu. Không có gói tin đính kèm.")
                break
            case 4:
                check(s.route.provider==="Ollama" && s.route.model==="fixture-one" && s.conversation.includes("cục bộ") && s.agent_runs.length===1 && Math.abs(s.agent_runs[0].usd-0.00022)<1e-8)
                packetModel.snapshot(desk,0)
                desk.act("fallback","Custom")
                break
            case 5:
                check(s.dialog===7 && s.detail.includes("second/v1") && s.agent_runs.length===1)
                packetModel.snapshot(desk,1)
                desk.act("approve")
                break
            case 6:
                check(s.route.provider==="Ollama" && s.agent_runs[0].model==="fixture-two" && s.agent_runs.length===2 && s.agent_runs[0].provider==="Custom" && s.agent_runs[0].usage.output===20)
                console.log("PASS discovery, custom agent, SSE, usage, approved fallback")
                timer.stop()
                Qt.quit()
            }
        }
    }
}
'''.replace('PORT',str(server.server_port)),encoding='utf8')
env=dict(os.environ,SENTRIX_DATA_DIR=str(work/'data'),SENTRIX_SCREENSHOTS=str(work/'shots'),
         SENTRIX_QA_SIZE='1520x960',QT_QUICK_BACKEND='software',QT_FORCE_STDERR_LOGGING='1')
env.pop('SENTRIX_TEST_IMPORT',None)
try:
    p=subprocess.run([str(root/'target/debug/sentrix-app.exe')],cwd=work,env=env,capture_output=True,timeout=55)
    log=p.stderr.decode('utf8','replace')
    print(log,calls)
    assert p.returncode==0 and 'PASS discovery' in log and 'FAILED' not in log and 'Error:' not in log
    assert calls==[('first','fixture-one'),('second','fixture-two')]
finally:
    server.shutdown()
    server.server_close()
