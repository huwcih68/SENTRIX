import QtQuick

Item {
    id:qa
    property int step:0
    property int waits:0
    property var page:workspace.exposure
    property bool restart:qaDir.endsWith("restart")
    property bool light:qaDir.includes("-light")
    property real started:0
    property real firstGraphFrame:0
    property var times:[]
    function check(ok,msg){
        if(!ok) {console.error("FAIL",step,msg,s.notice);Qt.exit(1);return false}
        console.log("PASS",step,msg);return true
    }
    function shot(n){return check(packetModel.snapshot(desk,n),"grabWindow "+n)}
    function source(name){return page.choices.find(v=>v.name===name)?.id||""}
    function show(n,name=""){
        page.switchTab(n);if(name){page.b=source(name);page.refresh()}
        started=Date.now()
    }
    FrameAnimation {
        running:qa.step===9
        onTriggered:{
            if(qa.page.rows.length>0 && !qa.firstGraphFrame) qa.firstGraphFrame=Date.now()-qa.started
            qa.times.push(frameTime*1000)
        }
    }
    Timer {
        running:desk.ready;repeat:true;interval:800
        onTriggered:{
            if(s.busy||qa.waits>0){if(!s.busy)qa.waits--;return}
            let p=qa.page
            console.log("STEP",qa.step,s.page,s.workspace,p.tab,p.rows.length,desk.count,s.notice)
            switch(qa.step){
            case 0:
                s.light=qa.light;s.panel=true;s.slim=false;s.motion=false;s.bottom=false
                if(qa.restart){desk.go(15);qa.step=19;return}
                desk.act("example");qa.waits=2;break
            case 1:
                if(!qa.check(s.synthetic&&s.page===15&&p.choices.length===8,"isolated TEST DATA "+p.choices.length))return
                qa.shot(0);qa.show(5,"normal_traffic.pcap");break
            case 2:{
                const row=p.rows.find(v=>v.Application==="TLS")
                if(!qa.check(p.rows.length===100&&!!row,"100 directional flows"))return
                p.pick(row,false);p.inspectPacket(row);qa.waits=1;break
            }
            case 3:
                if(!qa.check(s.page===3&&desk.filename==="normal_traffic.pcap"&&desk.packet.protocol==="TLS"&&desk.packet.hex.length>0&&desk.packet.traceField==="Record type"&&desk.packet.layers.length>=4,"TLS packet, layers and HEX"))return
                qa.shot(1);desk.filterPackets("tcp && tcp.port == 443");break
            case 4:
                if(!qa.check(desk.count===200&&desk.frames===1000&&!!desk.stats.protocols,"packet filter and protocol statistics"))return
                qa.shot(2);desk.go(15);qa.show(5,"multiple_interfaces.pcapng");qa.waits=1;break
            case 5:
                if(!qa.check(p.rows.length===100&&p.rows[0].Source==="multiple_interfaces.pcapng","PCAPNG"))return
                p.inspectPacket(p.rows.find(v=>v.Application==="DNS"));qa.waits=1;break
            case 6:
                if(!qa.check(desk.filename==="multiple_interfaces.pcapng"&&desk.packet.protocol==="DNS","DNS capture switch"))return
                qa.shot(3);desk.go(15);qa.show(1);qa.waits=1;break
            case 7:
                if(!qa.check(p.rows.length===10,"asset inventory"))return
                qa.shot(4);qa.show(2,"multiple_hosts.xml");break
            case 8:
                if(!qa.check(p.rows.length===3&&p.rows[0].State==="Open"&&!p.rows[0].Service,"RustScan ports"))return
                qa.shot(5);qa.show(4,"normal_traffic.pcap");qa.waits=1;break
            case 9:
                if(!qa.check(p.rows.length>0&&p.buildGraph().edges.length>0,"graph nodes and edges"))return
                console.log("GRAPH_MS",qa.firstGraphFrame,"FRAME_MS",JSON.stringify(qa.times.slice(3)))
                qa.shot(6);qa.show(3,"services.xml");break
            case 10:
                if(!qa.check(p.rows[0]?.Version==="1.0","Nmap services"))return
                qa.shot(7);desk.act("open","r:"+p.rows[0].id);break
            case 11:
                if(!qa.check(s.dialog!==0,"evidence opened"))return
                qa.shot(8);s.dialog=0;qa.show(6);p.a=qa.source("baseline.xml");p.b=qa.source("snapshot_01.xml");p.refresh();break
            case 12:
                if(!qa.check(p.rows.some(r=>r.Field==="Version"&&r.After==="2.0"&&r.Change==="Modified"),"version diff"))return
                qa.shot(9);desk.act("exposure-export",p.query());break
            case 13:
                if(!qa.check(s.notice==="Report saved","report export"))return
                p.a=qa.source("snapshot_01.xml");p.b=qa.source("snapshot_02.xml");p.refresh();break
            case 14:
                if(!qa.check(p.rows.some(r=>r.Change==="Insufficient Data"),"insufficient data"))return
                qa.shot(10);qa.show(7);break
            case 15:
                if(!qa.check(p.rows.length>0,"findings"))return
                qa.shot(11);qa.show(10);break
            case 16:
                qa.shot(12);desk.act("preview",JSON.stringify(["empty.pcap","invalid.pcapng","malformed.xml","malformed.json","malformed.csv","truncated.pcap","unsupported.bin"].map(n=>qaDir+"/../../invalid/"+n)));break
            case 17:
                if(!qa.check(s.preview.length===7&&s.preview.every(v=>v.status.startsWith("Error")),"7 invalid files rejected"))return
                qa.shot(13);s.preview=[]
                desk.act("preview",JSON.stringify(["csv/assets.csv","csv/assets.csv","pcap/normal_traffic.pcap"].map(n=>qaDir+"/../../"+n)))
                qa.step=20;return
            case 20:
                if(!qa.check(s.preview.length===3&&s.preview.filter(v=>v.status==="Duplicate").length===2,"preview file and batch duplicates"))return
                p.switchTab(0);desk.act("commit-preview");break
            case 21:
                if(!qa.check(p.choices.length===9,"commit validated CSV only"))return
                desk.act("exposure-prefs",JSON.stringify({ip:"10.42.0.1",allowed:"dns",workspace:"http",tags:"QA",notes:"Lab"}))
                qa.show(3,"services.xml");break
            case 22:
                if(!qa.check(p.rows.some(r=>r.Review==="Review policy")&&p.rows.some(r=>r.Review==="Allowed"),"per-asset service policy"))return
                p.pick(p.rows[0],false);p.pick(p.rows[1],true);p.analyze("Explain Service");break
            case 23:
                if(!qa.check(s.page===1&&s.role==="Network Exposure Analyst"&&s.question.includes("10.42.0.2")&&s.offline,"offline AI context, no transmission"))return
                qa.shot(15);desk.go(15);qa.show(6);qa.waits=1;break
            case 24:{
                const groups=Object.keys(s.exposure.groups||{})
                if(!qa.check(groups.some(k=>k.startsWith("UTC"))&&groups.filter(k=>k.startsWith("Session")).length===2,"two sessions and UTC date")) return
                p.a=groups.find(k=>k.startsWith("Session")&&s.exposure.groups[k].length===8)
                p.b=groups.find(k=>k.startsWith("Session")&&s.exposure.groups[k].length===1)
                p.refresh();break
            }
            case 25:
                if(!qa.check(p.rows.length>0&&p.rows[0].BeforeSources.length===8&&p.rows[0].AfterSources.length===1,"comparison across batches"))return
                qa.shot(16);desk.act("save");qa.step=18;return
            case 18:
                console.log("EXPOSURE_QA_DONE");Qt.quit();break
            case 19:
                if(!qa.check(s.synthetic&&p.choices.length===9,"restart persistence"))return
                qa.shot(14);qa.step=18;return
            }
            qa.step++
        }
    }
}
