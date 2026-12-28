"""Isolated Qt graph frame intervals and send-to-visible SSE latency on loopback."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import threading
import time

root = Path(__file__).resolve().parents[1]
binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else root / "target/debug/sentrix-app.exe"
source = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else root


class Stream(BaseHTTPRequestHandler):
    def do_POST(self):
        assert self.path == "/v1/chat/completions"
        data = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        assert data["model"] == "local-test" and data["stream"] and "tools" not in data
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()
        for token in ["start", "visible", "end"]:
            entry = json.dumps({"choices": [{"delta": {"content": token}}]})
            self.wfile.write(f"data: {entry}\n\n".encode())
            self.wfile.flush()
            time.sleep(0.125)
        self.wfile.write(b"data: [DONE]\n\n")


with tempfile.TemporaryDirectory(dir=root / ".local") as folder, ThreadingHTTPServer(("127.0.0.1", 0), Stream) as server:
    work = Path(folder)
    shutil.copytree(source / "ui", work / "ui")
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        (work / "ui/QA.qml").write_text("""
import QtQuick
Item {
    property int phase: 0
    property var samples: []
    property double started: 0
    Timer {
        interval: 200
        running: desk.ready
        repeat: true
        onTriggered: {
            if (s.busy) return;
            if (phase === 0 && desk.frames && desk.stats.nodes?.length) {
                desk.go(13);
                console.log("graph nodes", desk.stats.nodes.length);
                phase = 1;
            } else if (phase === 2) {
                desk.go(12);
                s.provider = "Ollama";
                s.model_id = "local-test";
                s.endpoint = "http://127.0.0.1:PORT/v1";
                s.offline = false;
                s.live = true;
                desk.act("settings");
                phase = 3;
            } else if (phase === 3) {
                desk.go(1);
                s.role = "Network Analyst";
                phase = 4;
            } else if (phase === 4) {
                started = Date.now();
                desk.act("send", "Local timing check");
                phase = 5;
            } else if (phase === 6 && s.conversation.includes("startvisibleend")) {
                console.log("stream complete");
                Qt.quit();
            }
        }
    }
    Connections {
        target: s
        function onConversationChanged() {
            if (phase === 5 && s.conversation.includes("start")) {
                console.log("first UI text ms", Date.now() - started);
                phase = 6;
            }
        }
    }
    FrameAnimation {
        running: phase === 1
        onTriggered: {
            workspace.panSample(samples.length);
            samples.push(frameTime * 1000);
            if (samples.length === 130) {
                const a = samples.slice(10).sort((x,y) => x-y);
                console.log("graph p50", a[59], "p95", a[113]);
                phase = 2;
            }
        }
    }
}
""".replace("PORT", str(server.server_port)), encoding="utf-8")
        layout = work / "ui/workspace/WorkspaceLayout.qml"
        layout.write_text(layout.read_text(encoding="utf-8").replace(
            "id: area", "id: area\n    function panSample(i) { graphView.dx = Math.sin(i / 12) * 85; }", 1
        ), encoding="utf-8")
        for size in [10_000, 100_000, 500_000, 1_000_000]:
            fixture = root / ".local/bench-qt" / str(size) / "session.pcap"
            if not fixture.is_file():
                subprocess.run([sys.executable, root / "scripts/qt-fixtures.py", fixture.parent, str(size)], check=True)
            env = dict(os.environ, SENTRIX_DATA_DIR=str(work / str(size)),
                       SENTRIX_SCREENSHOTS=str(work / "shots"), SENTRIX_TEST_IMPORT=str(fixture),
                       QT_FORCE_STDERR_LOGGING="1", SENTRIX_QA_SIZE="1280x720")
            run = subprocess.run([binary], env=env, cwd=work, timeout=220, capture_output=True)
            log = run.stderr.decode("utf-8", "replace")
            print(size, log, flush=True)
            assert run.returncode == 0 and "graph p50" in log and "stream complete" in log and "Error:" not in log
    finally:
        server.shutdown()
