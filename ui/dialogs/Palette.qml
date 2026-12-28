import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../controls"
import "../glass"

GlassDialog {
    id: box
    width: Math.min(680, desk.width - 40)
    height: Math.min(480, desk.height - 60)
    padding: 14
    onOpened: {
        input.clear();
        input.forceActiveFocus();
        results.currentIndex = 0;
    }
    function items(q) {
        let data = [];
        function add(title, icon, hint, run) {
            data.push({
                title: title,
                icon: icon,
                hint: hint,
                run: run
            });
        }
        for (let i of desk.recent)
            add(desk.names[i], desk.icons[i], "Recent", () => desk.go(i));
        add(desk.trv("Nhập tệp", "Import files"), "file-up", "Ctrl O", () => desk.act("import"));
        add(desk.trv("Tạo workspace", "New workspace"), "folder-plus", "Ctrl Shift N", () => {
            s.draft = "";
            s.dialog = 2;
        });
        desk.names.forEach((label, i) => add(label, desk.icons[i], ({
                    1: "Ctrl L",
                    8: "Ctrl F",
                    12: "Ctrl ,"
                })[i] || "Page", () => desk.go(i)));
        for (let item of s.spaces)
            add(item.title, "folder-lock", "Workspace", () => desk.act("switch", item.key));
        for (let item of s.roles)
            add(item, "workflow", "Agent", () => {
                s.role = item;
                desk.go(1);
            });
        for (let item of s.rows)
            if (item.key.startsWith("r:") || item.key.startsWith("f:"))
                add(item.title, "file-search", item.tag, () => desk.act("open", item.key));
        for (let f of desk.saved)
            add(f, "list-filter", "Filter", () => {
                desk.go(3);
                desk.filterPackets(f);
            });
        for (let item of desk.layouts)
            add(item, "panels-top-left", "Layout", () => desk.restoreLayout(item, false));
        let num = q.match(/^(?:#|packet\s*)?(\d+)$/i);
        if (num && Number(num[1]) > 0 && Number(num[1]) <= desk.frames)
            return [
                {
                    title: "Packet #" + num[1],
                    icon: "activity",
                    hint: "Enter",
                    run: () => {
                        desk.go(3);
                        desk.filterPackets("frame.number == " + num[1]);
                    }
                }
            ];
        q = q.toLowerCase().trim();
        if (!q)
            return data;
        return data.filter(item => {
            let text = (item.title + " " + item.hint).toLowerCase(), pos = 0, score = 0;
            for (let c of q) {
                let i = text.indexOf(c, pos);
                if (i < 0)
                    return false;
                score += i - pos;
                pos = i + 1;
            }
            item.score = score;
            return true;
        }).sort((a, b) => a.score - b.score);
    }
    function run(i) {
        if (i >= 0 && i < results.count) {
            let cmd = results.model[i];
            close();
            cmd.run();
        }
    }
    ColumnLayout {
        anchors.fill: parent
        spacing: 10
        SearchField {
            id: input
            Layout.fillWidth: true
            implicitHeight: 44
            placeholderText: desk.trv("Tìm lệnh, agent, tệp hoặc #gói tin…", "Search commands, agents, files or #packet…")
            onTextChanged: results.currentIndex = 0
            Keys.onDownPressed: results.incrementCurrentIndex()
            Keys.onUpPressed: results.decrementCurrentIndex()
            onAccepted: box.run(results.currentIndex)
        }
        ListView {
            id: results
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            model: box.opened ? box.items(input.text) : []
            keyNavigationWraps: true
            delegate: Rectangle {
                width: results.width
                height: 40
                radius: 9
                color: ListView.isCurrentItem ? th.selected : mouse.containsMouse ? th.surface : "transparent"
                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 12
                    anchors.rightMargin: 12
                    spacing: 12
                    Glyph {
                        name: modelData.icon
                        color: th.active
                    }
                    Txt {
                        text: modelData.title
                        Layout.fillWidth: true
                    }
                    Txt {
                        text: modelData.hint
                        size: 11
                        mono: true
                        secondary: true
                    }
                }
                MouseArea {
                    id: mouse
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: box.run(index)
                }
            }
        }
        Txt {
            text: "↑ ↓    " + desk.trv("Di chuyển", "Navigate") + "       Enter    " + desk.trv("Mở", "Open") + "       Esc    " + desk.trv("Đóng", "Close")
            size: 11
            secondary: true
        }
    }
}
