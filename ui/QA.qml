import QtQuick

Item {
    property int step: -1
    property int waiting: 0
    property var order: qaSize ? [0, 3, 13, 1, 12] : [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0, 3, 1, 12, 0, 3, 3, 3, 14, 2, 0, 0, 0, 5, 5, 5, 3, 3, 3, 13, 13, 3]
    property var samples: []
    property int settled: -1
    FrameAnimation {
        running: step === 20 && desk.packet.protocol === "TLS" && desk.count === 257 && samples.length < 130
        onTriggered: {
            samples.push(frameTime * 1000);
            workspace.scrollToRow(samples.length);
            if (samples.length === 130) {
                stop();
                let v = samples.slice(10).sort((a, b) => a - b);
                console.log("scroll rows", desk.count, "ms", v.reduce((a, b) => a + b, 0) / v.length, "p50", v[60], "p95", v[114], "max", v[119]);
            }
        }
    }
    Timer {
        running: desk.ready && !qaDir.endsWith("/report-qa")
        repeat: true
        interval: qaSize ? 650 : 900
        onTriggered: {
            if (s.busy)
                return;
            // Allow the native render loop and async view patch to settle before grabbing.
            if (!qaSize && step >= 0 && settled !== step) {
                settled = step;
                return;
            }
            if (!qaSize && [0, 2, 5, 6, 7, 8, 9, 10, 11, 15].includes(step) && !s.rows.length && waiting++ < 6)
                return;
            if (!qaSize && step === 20 && samples.length < 130 && waiting++ < 20)
                return;
            if (!qaSize && step === 25 && s.workspace !== "QA isolated")
                return;
            if (!qaSize && step === 26 && s.workspace === "QA isolated")
                return;
            if (!qaSize && step === 27 && s.page !== 5) {
                desk.go(5);
                return;
            }
            if (!qaSize && waiting++ < 8 && ((step === 19 && !paletteBox.opened) || ([19, 22, 24, 28, 29, 30, 31, 32, 34, 35].includes(step) && waiting <= 2) || (step >= 31 && !desk.packet.no) || ((step === 20 && desk.packet.protocol !== "TLS") || (step === 21 && desk.packet.protocol !== "HTTP") || (step === 22 && (!desk.packet.no || desk.count !== 640)) || (step === 27 && !s.rows.some(r => r.hint.includes("test.eve"))) || (step === 28 && s.dialog !== 5) || (step === 29 && s.dialog !== 18))))
                return;
            waiting = 0;
            if (step >= 0) {
                let i = step;
                if (i === 35)
                    console.log("evidence graph", workspace.checkEvidenceGraph());
                if (i === 22 || i === 23)
                    console.log("float", i, workspace.floatSnapshot(i === 22));
                let ok = packetModel.snapshot(desk, i);
                console.log("capture", i, "rows", desk.count, "frame", desk.packet.no || 0, ok);
                if (i === order.length - 1) {
                    stop();
                    Qt.quit();
                    return;
                }
            }
            advance();
        }
        function advance() {
            step++;
            if (step >= order.length) {
                stop();
                return;
            }
            if (step === 15 || qaSize && step === 3)
                s.light = true;
            if (step === 19) {
                s.light = false;
                desk.go(0);
                paletteBox.open();
                return;
            }
            if (step === 20)
                paletteBox.close();
            if (![28, 29, 30].includes(step))
                desk.go(order[step]);
            s.notice = "";
            if (step === 20) {
                prefs.quality = 0;
                desk.filterPackets("tcp && tcp.port == 443");
            }
            if (step === 21) {
                desk.sorting = [[5, true], [1, false]];
                desk.filterPackets("http");
                workspace.trafficMode(true);
            }
            if (step === 22) {
                workspace.trafficMode(false);
                desk.filterPackets("");
                desk.floating = true;
            }
            if (step === 23) {
                desk.floating = false;
                desk.floatingLog = true;
            }
            if (step === 24) {
                desk.floatingLog = false;
                s.base_role = "Log Analyst";
                s.agent_config = {};
                s.draft = "QA Reviewer";
                s.dialog = 12;
            }
            if (step === 25)
                desk.act("create", "QA isolated");
            if (step === 26) {
                console.log("isolation", s.workspace, s.counts[0], desk.frames, s.tasks.length);
                desk.act("switch", s.spaces.find(v => v.title === "Personal").key);
            }
            if (step === 27) {
                s.query = "";
                desk.go(5);
                desk.act("view");
            }
            if (step === 28)
                desk.act("open", s.rows.find(r => r.hint.includes("test.eve"))?.key || "");
            if (step === 29 && s.dialog === 5)
                desk.act("trace-source");
            if (step === 30)
                console.log("trace", s.dialog, s.source_start, s.source_end, "selected", dialogs.highlighted);
            if (step === 31) {
                s.dialog = 0;
                desk.act("drop", JSON.stringify([qaFixture]));
            }
            if (step === 32)
                desk.restoreLayout("Network Analyst", true);
            if (step === 36 && !qaSize) {
                let field = workspace.selectByte(36);
                console.log("byte36", field.name, field.start, field.len);
            }
            if (step === 34)
                workspace.graphMode(10);
            if (step === 35)
                workspace.graphMode(12);
            if (step === 33)
                desk.restoreLayout("Default", true);
            if (step === 0 && !qaSize)
                desk.act("review", JSON.stringify({
                    action: "create",
                    name: "Rà soát nhật ký và lưu lượng",
                    scope: "All",
                    agents: ["Network Analyst", "Log Analyst"],
                    terms: "SENTRIX"
                }));
            if (step === 14 && !qaSize && s.tasks.length)
                desk.act("review", JSON.stringify({
                    action: "list",
                    id: s.tasks[0].id
                }));
            if (step === 1 && !qaSize)
                s.bottom = true;
            if (step === 2)
                s.bottom = false;
        }
    }
}
