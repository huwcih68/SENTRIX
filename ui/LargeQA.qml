import QtQuick

Item {
    property int phase: 0
    property double start: Date.now()
    property double tick: Date.now()
    property double worst: 0
    property int pulses: 0
    property var samples: []
    function finishStage(label) {
        console.log("stage", label, "rows", desk.count, "ms", Date.now() - start, "heartbeat20ms max", worst, "ticks", pulses);
        worst = 0;
        pulses = 0;
        start = Date.now();
    }
    Timer {
        interval: 20
        repeat: true
        running: true
        onTriggered: {
            let now = Date.now();
            worst = Math.max(worst, now - tick);
            tick = now;
            pulses++;
            if (phase === 0 && desk.ready) {
                // Exclude engine creation and the first rendered frame from interaction latency.
                worst = 0;
                tick = now;
                desk.go(3);
                phase++;
            } else if (phase === 1 && desk.packet.no && desk.count > 0) {
                finishStage("loaded");
                desk.filterPackets("tcp && tcp.port == 443");
                phase++;
            } else if (phase === 2 && desk.count < desk.frames && desk.packet.no && !s.busy) {
                finishStage("filtered");
                desk.sorting = [[5, true], [2, false]];
                desk.filterPackets("");
                phase++;
            } else if (phase === 3 && desk.count === desk.frames && desk.packet.no && !s.busy) {
                finishStage("sorted");
                phase++;
            }
        }
    }
    FrameAnimation {
        running: phase === 4
        onTriggered: {
            samples.push(frameTime * 1000);
            workspace.scrollToRow(Math.min(desk.count - 1, Math.floor(desk.count * samples.length / 132)));
            if (samples.length === 130) {
                phase++;
                let sorted = samples.slice(10).sort((a, b) => a - b);
                console.log("viewport", desk.count, "p50", sorted[60], "p95", sorted[114], "max", sorted[119]);
                console.log("snapshot", packetModel.snapshot(desk, 0));
                Qt.quit();
            }
        }
    }
}
