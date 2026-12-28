"""Generate deterministic, offline-only UI inputs with documentation addresses."""
import struct,sys,ipaddress
from pathlib import Path
out=Path(sys.argv[1])
out.mkdir(exist_ok=True,parents=True)
(out/'sshd_config').write_text('PermitRootLogin yes\nPasswordAuthentication yes\n')
(out/'test.eve').write_text('{"event_type":"alert","timestamp":"2026-01-01T00:00:00Z","src_ip":"192.0.2.4","alert":{"signature":"SENTRIX test fixture","severity":2}}\n')
def frame(i):
    src=ipaddress.ip_address("192.0.2."+str(1+i%7)).packed
    dst=ipaddress.ip_address("198.51.100."+str(10+i%3)).packed
    proto=17 if i%5 in [0,3] else 6
    if proto==17:
        body=struct.pack('!HHHHHH',i%65536,256,1,0,0,0)+b'\x07example\x03org\x00\x00\x01\x00\x01' if i%5==0 else b''
        payload=struct.pack('!HHHH',49500+i%1000,53 if body else 123,len(body)+8,0)+body
    else:
        body=[b'',b'\x16\x03\x03\x00\x03abc',b'GET / HTTP/1.1\r\nHost: example.org\r\n\r\n'][i%3]
        payload=struct.pack('!HHIIBBHHH',50000+i%1200,80 if i%3==2 else 443,i,0,80,24 if body else 2,8192,0,0)+body
    return bytes.fromhex('00112233445566778899aabb0800')+struct.pack('!BBHHHBBH4s4s',69,0,len(payload)+20,i%65536,0,64,proto,0,src,dst)+payload
with (out/'session.pcap').open('wb') as file:
    file.write(struct.pack('<IHHIIII',0xa1b2c3d4,2,4,0,0,65535,1))
    for i in range(int(sys.argv[2]) if len(sys.argv)>2 else 640):
        data=frame(i)
        file.write(struct.pack('<IIII',1767225600+i//30,(i%30)*32600,len(data),len(data))+data)
