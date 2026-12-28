import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"

ColumnLayout {
    id: logs
    property bool paused: false
    property bool follow: true
    property var frozen: []
    property var cleared: []
    property var events: (s.busy && s.activity ? [s.activity] : []).concat(s.activity_log, s.task_info.log || [])
    Timer {
        interval: 1500
        running: logs.visible && !desk.minimized && desk.ready && !s.busy && !logs.paused && !s.dialog
        repeat: true
        onTriggered: desk.act("live-log")
    }
    property var lines: (paused ? frozen : events).filter(line => !cleared.includes(line) && line.toLowerCase().includes(find.text.toLowerCase()) && (level.currentIndex === 0 || level.currentIndex === 1 && /Failed|Error/i.test(line) || level.currentIndex === 2 && /tokens|Planning|Running|Review|Agent/i.test(line) || level.currentIndex === 3 && /findings|Document|Report/i.test(line)))
    Connections {
        target: desk
        function onWorkspaceChangedByUser() {
            logs.paused = false;
            logs.frozen = [];
            logs.cleared = [];
            find.clear();
        }
    }
    RowLayout {
        Layout.fillWidth: true
        Layout.leftMargin: 8
        Layout.rightMargin: 8
        spacing: 4
        SearchField {
            id: find
            Layout.fillWidth: true
            Layout.minimumWidth: 42
            implicitHeight: 30
            placeholderText: "Search log"
        }
        ComboBoxControl {
            id: level
            model: ["All", "Error", "AI / Tasks", "Database"]
            Layout.preferredWidth: 112
            implicitHeight: 30
        }
        IconButton {
            glyph: "arrow-up-right"
            active: logs.follow
            tip: "Auto scroll"
            onClicked: logs.follow = !logs.follow
        }
        GlassButton {
            text: logs.paused ? "Resume" : "Pause"
            active: logs.paused
            onClicked: {
                logs.frozen = logs.events.slice();
                logs.paused = !logs.paused;
            }
        }
        IconButton {
            glyph: "files"
            tip: "Copy"
            onClicked: packetModel.copy(logs.lines.join("\n"))
        }
        IconButton {
            glyph: "trash-2"
            tip: "Clear display"
            onClicked: logs.cleared = logs.events.slice()
        }
        IconButton {
            glyph: "download"
            tip: "Export"
            onClicked: desk.act("log-export", logs.lines.join("\n"))
        }
    }
    ListView {
        Layout.fillWidth: true
        Layout.fillHeight: true
        clip: true
        model: logs.lines
        ScrollBar.vertical: ScrollBar {}
        onCountChanged: if (logs.follow)
            positionViewAtBeginning()
        delegate: Txt {
            width: ListView.view.width
            leftPadding: 10
            rightPadding: 8
            topPadding: 4
            bottomPadding: 4
            property bool expanded: false
            text: (/Failed|Error/i.test(modelData) ? "ERROR  " : "INFO   ") + modelData
            color: /Failed|Error/i.test(modelData) ? th.critical : th.muted
            mono: true
            size: 12
            wrapMode: expanded ? Text.Wrap : Text.NoWrap
            TapHandler {
                onTapped: parent.expanded = !parent.expanded
            }
        }
    }
}
