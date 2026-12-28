import QtQuick
import QtQuick.Controls
import "../controls"

ListView {
    id: tree
    property string source
    property var folded: ({})
    onSourceChanged: folded = ({})
    clip: true
    ScrollBar.vertical: ScrollBar {}
    model: {
        if (!source)
            return [];
        let rows = [];
        function add(key, value, path, depth) {
            if (rows.length >= 1000)
                return;
            let branch = value !== null && typeof value === "object";
            let keys = branch ? Object.keys(value) : [];
            let closed = folded[path] === true;
            let preview = branch ? (Array.isArray(value) ? "[" + keys.length + "]" : "{" + keys.length + "}") : JSON.stringify(value);
            rows.push({
                key: key,
                path: path,
                depth: depth,
                branch: branch,
                closed: closed,
                preview: preview
            });
            if (!closed && depth < 32)
                for (let k of keys) {
                    if (rows.length >= 1000)
                        break;
                    add(k, value[k], path + "/" + JSON.stringify(k), depth + 1);
                }
        }
        try {
            add("$", JSON.parse(source), "$", 0);
        } catch (e) {
            return [];
        }
        return rows;
    }
    delegate: Rectangle {
        required property var modelData
        required property int index
        width: tree.width
        height: 26
        color: index % 2 ? th.base : th.raised
        Txt {
            x: 8 + Math.min(modelData.depth * 14, parent.width * 0.4)
            width: parent.width - x - 12
            height: parent.height
            mono: true
            size: 12
            text: (modelData.branch ? modelData.closed ? "▸ " : "▾ " : "  ") + modelData.key + "    " + modelData.preview
            color: modelData.branch ? th.active : th.ink
        }
        TapHandler {
            onTapped: {
                if (!modelData.branch) {
                    packetModel.copy(modelData.preview);
                    return;
                }
                let v = Object.assign({}, tree.folded);
                v[modelData.path] = !modelData.closed;
                tree.folded = v;
            }
        }
    }
    footer: Txt {
        visible: tree.count >= 1000
        text: "1,000 rows · use Raw for full preview"
        secondary: true
    }
    Txt {
        anchors.centerIn: parent
        visible: !tree.count
        text: desk.trv("Không có nội dung JSON hoàn chỉnh", "No complete JSON body")
        secondary: true
    }
}
