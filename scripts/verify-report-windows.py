"""Windows-only release smoke test. Run after verify-ui.ps1 with its QA profile."""
import ctypes
import os
from pathlib import Path
import sys
import subprocess
import time
import pymupdf as fitz
import win32con as w
import win32gui as g
import win32process as wp

root = Path(__file__).resolve().parents[1]
os.chdir(root)
if len(sys.argv) != 2:
    raise SystemExit('Expected the isolated uitest directory from verify-ui.ps1')
d = Path(sys.argv[1]).resolve(strict=True)
if d.parent != (root / '.local').resolve() or not d.name.startswith('uitest-') or (not (d / 'input/test.pcap').is_file()):
    raise SystemExit('Not a SENTRIX UI test profile')
ctypes.windll.user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
out = d / 'ui-report.pdf'
if out.exists():
    raise SystemExit('Use a fresh QA profile. Report already exists.')
p = subprocess.Popen(['dist/SENTRIX-0.1.0-windows-x64.exe'], env=dict(os.environ, SENTRIX_DATA_DIR=str(d), SLINT_BACKEND='winit-software'))

def wins():
    """Only interact with visible windows belonging to our child process."""
    r = []

    def cb(h, _):
        if wp.GetWindowThreadProcessId(h)[1] == p.pid and g.IsWindowVisible(h):
            r.append(h)
        return True
    g.EnumWindows(cb, 0)
    return r

def click(x, y):
    lp = int(x * scale) + (int(y * scale) << 16)
    for msg, mod in [(w.WM_MOUSEMOVE, 0), (w.WM_LBUTTONDOWN, 1), (w.WM_LBUTTONUP, 0)]:
        g.PostMessage(h, msg, mod, lp)
        time.sleep(0.1)
try:
    time.sleep(5)
    h = next((h for h in wins() if g.GetWindowText(h) == 'SENTRIX'))
    scale = ctypes.windll.user32.GetDpiForWindow(h) / 96
    print('client', g.GetClientRect(h), 'scale', scale)
    # Logical positions of Reports and Export PDF in the default Vietnamese layout.
    click(85, 602)
    time.sleep(1.5)
    click(982, 104)
    for _ in range(80):
        if any(g.GetClassName(k) == '#32770' for k in wins()):
            break
        time.sleep(0.1)
    time.sleep(0.4)
    print('windows', [(g.GetClassName(k), g.GetWindowText(k)) for k in wins()])
    dialog = next((k for k in wins() if g.GetClassName(k) == '#32770'))
    edits = []

    def collect(k, _):
        if g.GetClassName(k) == 'Edit' and g.IsWindowVisible(k):
            edits.append(k)
        return True
    g.EnumChildWindows(dialog, collect, 0)
    print('edits', [(g.GetDlgCtrlID(e), g.GetWindowText(e)) for e in edits])
    entry = next((e for e in edits if g.GetDlgCtrlID(e) == 1001))
    g.SendMessage(entry, w.WM_SETTEXT, 0, str(out))
    g.PostMessage(dialog, w.WM_COMMAND, 1, 0)
    for _ in range(100):
        if out.is_file() and out.stat().st_size > 0:
            break
        time.sleep(0.1)
    time.sleep(0.5)
    if not out.is_file():
        raise RuntimeError('Report was not created')
    doc = fitz.open(out)
    text = ''.join((page.get_text() for page in doc))
    print(len(doc), len(text), [f in text for f in ('sshd_config', 'test.pcap', 'test.eve', 'RESEARCH.md')])
    if not all((f in text for f in ('sshd_config', 'test.pcap', 'test.eve', 'RESEARCH.md'))):
        raise RuntimeError('Report is missing evidence')
    doc.close()
finally:
    for k in wins():
        if g.GetClassName(k) == '#32770':
            g.PostMessage(k, w.WM_CLOSE, 0, 0)
    time.sleep(0.3)
    for k in wins():
        if g.GetWindowText(k) == 'SENTRIX':
            g.PostMessage(k, w.WM_CLOSE, 0, 0)
    status = p.wait(timeout=8)
    print('closed', status)
    if status:
        raise RuntimeError('Unexpected application exit')
