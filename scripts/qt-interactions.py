"""QtTest input inside the test process. Never sends global mouse or key events."""
import ctypes, os, shutil, subprocess, sys
from pathlib import Path
from uuid import uuid4

root = Path(__file__).resolve().parents[1]
work = root/'.local'/('qt-input-'+uuid4().hex)
print(work, flush=True)
subprocess.run([sys.executable,str(root/'scripts/qt-fixtures.py'),str(work)],check=True)
shutil.copytree(root/'ui',work/'ui')
# Keep the QtTest module out of production imports and deployment.
(work/'ui/QA.qml').write_text(r'''
import QtQuick
import QtTest
Item {
    id: probe
    property int step: 0
    property bool initialSidebar: false
    property string findingKey: ""
    TestEvent { id: input }
    function networkView(item) {
        if (item.objectName === "networkAnalysis") return item
        for (const child of item.children) {
            let result = networkView(child)
            if (result) return result
        }
        return null
    }
    function verify(label, actual) {
        console.log("check", label, actual ? "OK" : "FAILED")
        if (!actual) {
            t.stop()
            packetModel.snapshot(desk, 90)
            Qt.quit()
        }
    }
    Timer {
        id: t
        interval: 750
        repeat: true
        running: desk.ready && desk.frames > 0
        onTriggered: {
            if (s.busy) return
            switch(step++) {
            case 0:
                initialSidebar = s.slim
                input.keyClick(Qt.Key_K, Qt.ControlModifier, 10)
                break
            case 1:
                verify("Ctrl+K", paletteBox.opened)
                input.keyClick(Qt.Key_Escape, Qt.NoModifier, 10)
                break
            case 2:
                verify("Escape", !paletteBox.opened)
                input.keyClick(Qt.Key_B, Qt.ControlModifier, 10)
                break
            case 3:
                verify("Ctrl+B", s.slim !== initialSidebar)
                input.keyClick(Qt.Key_B, Qt.ControlModifier, 10)
                input.keyClick(Qt.Key_J, Qt.ControlModifier, 10)
                break
            case 4:
                verify("Ctrl+J", s.bottom)
                input.keyClick(Qt.Key_J, Qt.ControlModifier, 10)
                desk.go(3)
                break
            case 5:
                input.mouseClick(desk.contentItem, 450, 265, Qt.LeftButton, Qt.NoModifier, 20)
                break
            case 6:
                console.log("selected",desk.focusRow,desk.packet.no)
                verify("click", desk.focusRow > 0 && desk.packet.no === desk.focusRow+1)
                input.keyClick(Qt.Key_Home, Qt.NoModifier, 10)
                break
            case 7:
                verify("Home", desk.packet.no === 1)
                input.keyClick(Qt.Key_Down, Qt.ShiftModifier, 10)
                break
            case 8:
                verify("Shift+Down", desk.packet.no === 2)
                desk.width=1050
                desk.height=670
                break
            case 9:
                verify("resize",desk.width===1050 && desk.height===670)
                packetModel.snapshot(desk, 0)
                let link=s.related.find(x=>x.no===3)
                verify("link",!!link)
                if (link) {
                    findingKey = "f:" + link.id
                    desk.act("open",findingKey)
                }
                break
            case 10:
                verify("finding",s.dialog===5)
                desk.act("trace-source")
                break
            case 11:
                if (desk.count!==1||!desk.packet.no) {step--;return}
                verify("trace",desk.packet.no===3&&desk.packet.protocol==="HTTP"&&s.dialog===0)
                let net = networkView(desk.contentItem)
                verify("field", net && net.details && !net.traffic && net.field.name==="Start line"
                    && net.field.start===54 && net.field.len===14
                    && desk.packet.hex.slice(108,136)==="474554202F20485454502F312E31")
                packetModel.snapshot(desk, 1)
                desk.go(5)
                desk.act("open", findingKey)
                break
            case 12:
                if (s.dialog !== 5) {step--;return}
                verify("initial status", s.current_status === "Open")
                desk.act("status", "Investigating")
                break
            case 13:
                if (s.dialog !== 0) {step--;return}
                s.filter = "Low|Investigating"
                s.offset = 0
                desk.act("search", "")
                break
            case 14:
                if (s.rows.length !== 1) {step--;return}
                verify("combined filters", s.rows[0].key === findingKey && s.rows[0].tag === "Low")
                desk.act("open", findingKey)
                break
            case 15:
                if (s.dialog !== 5) {step--;return}
                verify("review history", s.current_status === "Investigating"
                    && s.detail.includes("Review history") && s.detail.includes("Investigating"))
                packetModel.snapshot(desk, 2)
                t.stop()
                Qt.quit()
            }
        }
    }
}
''',encoding='utf8')
ctypes.windll.user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
env=dict(os.environ, SENTRIX_DATA_DIR=str(work/'data'), SENTRIX_SCREENSHOTS=str(work/'shots'),
         SENTRIX_QA_SIZE='1520x960', QT_QUICK_BACKEND='software', QT_FORCE_STDERR_LOGGING='1',
         QT_SCALE_FACTOR=str(96/ctypes.windll.user32.GetDpiForSystem()),SENTRIX_TEST_IMPORT=str(work/'session.pcap'))
p=subprocess.run([str(root/'target/debug/sentrix-app.exe')],cwd=work,env=env,timeout=55,capture_output=True)
log=p.stderr.decode('utf8','replace')
print(log)
assert p.returncode==0 and 'FAILED' not in log and 'check trace OK' in log and 'check field OK' in log and 'Error:' not in log
assert 'check review history OK' in log and 'check combined filters OK' in log
