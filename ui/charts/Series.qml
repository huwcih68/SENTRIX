import QtQuick
import "../controls"

Item {
    id: plot
    property var values: []
    property real ceiling: 0
    property string unit: ""
    property color stroke: th.accent
    property real zoom: 1
    property real pan: 0
    readonly property int n: Math.min(values.length, Math.max(2, Math.floor(values.length / zoom)))
    readonly property int first: Math.round(pan * (values.length - n))
    readonly property real high: ceiling || Math.max(1, ...values.slice(first, first + n))
    property real reveal: 1
    onVisibleChanged: if (visible && th.motion.page)
        appear.restart()
    NumberAnimation {
        id: appear
        target: plot
        property: "reveal"
        from: 0
        to: 1
        duration: 420
        easing.type: Easing.OutCubic
    }
    onRevealChanged: chart.requestPaint()
    onValuesChanged: chart.requestPaint()
    onStrokeChanged: chart.requestPaint()
    onFirstChanged: chart.requestPaint()
    onNChanged: chart.requestPaint()
    Repeater {
        model: 4
        Item {
            y: 8 + index * (plot.height - 20) / 3
            width: plot.width
            Rectangle {
                height: 1
                color: th.line
                width: parent.width - 52
                x: 50
            }
            Txt {
                width: 44
                horizontalAlignment: Text.AlignRight
                anchors.verticalCenter: parent.verticalCenter
                size: 10
                mono: true
                secondary: true
                text: {
                    let v = plot.high * (3 - index) / 3;
                    return (v >= 1000000 ? (v / 1e6).toFixed(1) + "M" : v >= 10000 ? Math.round(v / 1000) + "k" : Math.round(v)) + plot.unit;
                }
            }
        }
    }
    Canvas {
        id: chart
        x: 50
        y: 8
        width: Math.max(1, parent.width - 52)
        height: Math.max(1, parent.height - 20)
        onPaint: {
            let c = getContext("2d");
            c.reset();
            if (plot.n < 1)
                return;
            c.save();
            c.beginPath();
            c.rect(0, 0, width * plot.reveal, height);
            c.clip();
            let dx = width / Math.max(1, plot.n - 1), v = i => height * (1 - plot.values[plot.first + i] / plot.high);
            c.beginPath();
            c.moveTo(0, v(0));
            for (let i = 1; i < plot.n; i++) {
                let mid = (i - 0.5) * dx;
                c.bezierCurveTo(mid, v(i - 1), mid, v(i), dx * i, v(i));
            }
            c.lineWidth = 2;
            c.strokeStyle = plot.stroke;
            c.stroke();
            c.lineTo(width, height);
            c.lineTo(0, height);
            c.closePath();
            let fill = c.createLinearGradient(0, 0, 0, height);
            fill.addColorStop(0, Qt.alpha(plot.stroke, 0.42));
            fill.addColorStop(1, Qt.alpha(plot.stroke, 0.015));
            c.fillStyle = fill;
            c.fill();
            c.restore();
        }
        MouseArea {
            id: mouse
            anchors.fill: parent
            hoverEnabled: true
            property real initial
            property real start
            onWheel: function (event) {
                plot.zoom = Math.max(1, Math.min(12, plot.zoom * (event.angleDelta.y > 0 ? 1.2 : 0.83)));
            }
            onPressed: function (event) {
                initial = plot.pan;
                start = event.x;
            }
            onPositionChanged: function (event) {
                if (pressed)
                    plot.pan = Math.min(1, Math.max(0, initial + (start - event.x) / width));
            }
            onDoubleClicked: {
                plot.zoom = 1;
                plot.pan = 0;
            }
        }
        Rectangle {
            width: 1
            height: parent.height
            visible: mouse.containsMouse && plot.n > 0
            x: mouse.mouseX
            color: th.muted
            Rectangle {
                width: 88
                height: 22
                radius: 6
                color: th.raised
                border.color: th.line
                x: mouse.mouseX > chart.width - 92 ? -90 : 4
                Txt {
                    anchors.centerIn: parent
                    mono: true
                    size: 11
                    text: Number(plot.values[plot.first + Math.round(mouse.mouseX / chart.width * (plot.n - 1))] || 0).toFixed(1) + plot.unit
                }
            }
        }
    }
}
