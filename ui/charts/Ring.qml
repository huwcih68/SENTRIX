import QtQuick
import "../controls"

Item {
    Canvas {
        id: ring
        anchors.fill: parent
        property var counts: s.counts
        property color base: th.line
        onCountsChanged: requestPaint()
        onBaseChanged: requestPaint()
        onPaint: {
            let ctx = getContext("2d");
            ctx.reset();
            let rad = Math.min(width, height) / 2 - 12;
            if (rad <= 0)
                return;
            ctx.lineWidth = 13;
            ctx.strokeStyle = base;
            ctx.beginPath();
            ctx.arc(width / 2, height / 2, rad, 0, Math.PI * 2);
            ctx.stroke();
            let start = -Math.PI / 2;
            for (let i = 0; i < 5 && Number(counts[1]); i++) {
                let sweep = Number(counts[i + 4]) / Number(counts[1]) * Math.PI * 2;
                if (sweep > 0) {
                    ctx.beginPath();
                    ctx.strokeStyle = th.severities[i];
                    ctx.arc(width / 2, height / 2, rad, start + 0.015, start + Math.max(0.015, sweep - 0.015));
                    ctx.stroke();
                }
                start += sweep;
            }
        }
    }
    Column {
        anchors.centerIn: parent
        Txt {
            text: s.counts[1]
            mono: true
            strong: true
            size: Math.min(29, ring.height / 4)
            anchors.horizontalCenter: parent.horizontalCenter
        }
        Txt {
            text: desk.trv("Phát hiện", "Findings")
            secondary: true
            size: 11
            anchors.horizontalCenter: parent.horizontalCenter
        }
    }
}
