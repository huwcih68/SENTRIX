"""Launch the native Qt executable in isolated data directories. No external network."""
import os,sys,subprocess,json,ctypes,concurrent.futures
from pathlib import Path
from uuid import uuid4
from PIL import Image,ImageDraw
root=Path(__file__).resolve().parents[1]
os.chdir(root)
exe=root/'target/debug/sentrix-app.exe'
case=root/'.local/qt-input'
subprocess.run([sys.executable,'scripts/qt-fixtures.py',str(case)],check=True)
out=root/'.local/qt-matrix'
out.mkdir(parents=True,exist_ok=True)
if sys.platform=="win32":ctypes.windll.user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
dpi=ctypes.windll.user32.GetDpiForSystem()/96 if sys.platform=='win32' else 1
def capture(entry):
    w,h,scale=entry
    folder=out/f'{w}x{h}-{scale}'
    env=dict(os.environ,SENTRIX_DATA_DIR=str(out/('db-'+uuid4().hex)),SENTRIX_SCREENSHOTS=str(folder),
        SENTRIX_QA_SIZE=f'{round(w*100/scale)}x{round(h*100/scale)}',QT_SCALE_FACTOR=str(scale/100/dpi),
        QT_QUICK_BACKEND='software',QT_FORCE_STDERR_LOGGING='1',
        SENTRIX_TEST_IMPORT=os.pathsep.join(str(p) for p in [case/'sshd_config',case/'test.eve',case/'session.pcap',root/'docs/RESEARCH.md']))
    p=subprocess.run([str(exe)],env=env,timeout=90,capture_output=True)
    log=p.stderr.decode('utf8',errors='replace')
    (out/(folder.name+'.log')).write_text(log,encoding='utf8')
    images=[]
    for i in range(5):
        with Image.open(folder/f'page-{i:02d}.png') as im:
            assert abs(im.width-w)<=2 and abs(im.height-h)<=2,(folder,im.size,dpi)
            images.append(im.size)
    assert p.returncode==0 and log.count('frame 1 true')==5,(folder,log[-700:])
    print(folder.name,images[0],flush=True)
    return dict(case=folder.name,images=images,warnings=[line for line in log.splitlines() if line.strip() and 'capture ' not in line])
if __name__=='__main__':
    sizes=[(1280,720),(1366,768),(1600,900),(1920,1080),(2560,1440)]
    items=[(w,h,s) for w,h in sizes for s in [100,125,150,200]]
    if '--small' in sys.argv:items=[(1280,720,200)]
    print('Device scale',dpi,flush=True)
    with concurrent.futures.ThreadPoolExecutor(2) as pool: report=list(pool.map(capture,items))
    (out/'matrix.json').write_text(json.dumps(report,indent=2),encoding='utf8')
    for i in range(5):
        sheet=Image.new('RGB',(4*384,5*235),'#25272c')
        for j,info in enumerate(report):
            x,y=j%4*384,j//4*235
            image=Image.open(out/info['case']/f'page-{i:02d}.png');image.thumbnail((383,216))
            sheet.paste(image,(x,y+17));ImageDraw.Draw(sheet).text((x+5,y),info['case'],fill='white')
        sheet.save(out/f'sheet-{i}.jpg',quality=90)
